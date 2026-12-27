import { createHash } from 'node:crypto'
import { type Context, Hono } from 'hono'
import { getSetting } from '../config/settings.js'
import type { AppDeps } from '../context.js'
import { ApiError } from '../http/errors.js'
import {
  type AlbumRow,
  type ArtistRow,
  albumById,
  albumByName,
  albumList,
  albumsOfArtist,
  artistById,
  artistByName,
  genres,
  listArtists,
  randomTracks,
  searchAlbums,
  searchArtists,
  searchTracks,
  trackById,
  tracksByGenre,
  tracksOfAlbum,
  tracksOfArtist,
} from '../music/catalog.js'
import { VARIOUS_ARTISTS } from '../library/music.js'
import { releaseType } from '../music/releaseType.js'
import { parseSourceUrl } from '../surfaces/provider.js'
import { serverId } from '../surfaces/common.js'
import { parsePageId } from '../links/musicAddress.js'
import type { LinkedAlbumPage, LinkedArtistPage, LinkedRow, LinkedSearch } from '../links/musicAddonCatalog.js'
import type { LinkedMusic } from '../links/linkedMusic.js'
import { PROVIDER, accountAuth, accountShapes, countryFrom } from './common.js'
import {
  asAlbumPage,
  linkedAlbumItem,
  linkedAlbumPageJson,
  linkedArtistDetailJson,
  linkedArtistItem,
  linkedArtistJson,
  linkedArtistPageJson,
  linkedPlaylistItem,
  linkedPlaylistPageJson,
  linkedReleaseDetailJson,
  linkedReleaseJson,
  linkedRowItems,
  linkedSongItem,
  linkedTrackJson,
} from './linkedShapes.js'
import { readTaste } from './listenerTaste.js'
import { linkedSongs } from './listening.js'
import { type Listener, PersonalRows, isMixId } from './personalRows.js'

/**
 * The catalogue part of Last Music Player's account API, built from the
 * person's own library. Listing "catalog" in GET /v1/server makes the Player
 * show its catalogue Home, album and artist pages and full search; this
 * answers them with the music on this server, then that of linked services.
 *
 * A linked page has an id of its own kind (links/musicAddress.ts), so each
 * route knows from the id alone which of the two it is asked for.
 *
 * Home is the discovery answer: rows the Player shows under their own
 * titles. Album and artist pages come in two forms the Player asks for:
 * by id (`/catalog/albums/<id>`, from Home rows) and by identity
 * (`/catalog/albums/detail?catalogId=`, from search and the library).
 *
 * The Player sends a region with most calls; this server has one library,
 * so the region is ignored. The listener's own country comes apart from it
 * (countryFrom) and is for linked services.
 */

const ID = /^[0-9A-Za-z]{16}$/
const SHELF_SIZE = 20
/**
 * What the Player has a section of its own for on Home. It names, draws and
 * places these itself, so a linked add-on can't change how Home looks.
 */
const TILE_CATEGORIES = ['countries', 'moods', 'genres', 'decades']
const PLAYER_CATEGORIES = [...TILE_CATEGORIES, 'top-songs', 'new-releases', 'popular-artists', 'popular-albums', 'podcasts', 'stations']
/** Rows chosen for this person. */
const FOR_YOU = 'for-you'
/** Any other row of a linked add-on: the Player shows a few, after its own sections. */
const OTHER_ROWS = 'other'
const GENRE_ROWS = 3
const GENRE_MIN_SONGS = 4
/** The most albums or artists a row lists in full. */
const MAX_LIST = 5000

/** The one region offered. It is the Player's own default, so its region choice stays as it is. */
const REGION = 'in'

export function catalogRoutes(deps: AppDeps) {
  const { db, linkedMusic } = deps
  const sid = serverId(deps.secret)
  const shapes = accountShapes(sid)
  const personal = new PersonalRows(linkedMusic, deps.now)
  const app = new Hono()
  const auth = (c: Context) => accountAuth(deps, c)
  const musicFor = (c: Context) => linkedMusic.forCountry(countryFrom(c))
  const notFound = () => new ApiError(404, 'not_found', "That isn't on this server.")

  /** An artist's picture: the cover of their newest album that has one. */
  const artistArt = (libIds: number[], artistId: string) => {
    const covered = albumsOfArtist(db, libIds, artistId).find((a) => a.hasCover)
    return covered ? shapes.cover(covered.id, 1) : undefined
  }

  /** Which album or artist a provider-style page means: an id, a link, or a name. */
  const albumFrom = (c: Context, libIds: number[]): AlbumRow | undefined => {
    const catalogId = c.req.query('catalogId')
    if (catalogId) return ID.test(catalogId) ? albumById(db, libIds, catalogId) : undefined
    const ref = parseSourceUrl(sid, c.req.query('sourceUrl'))
    if (c.req.query('sourceUrl')) return ref?.kind === 'album' ? albumById(db, libIds, ref.id) : undefined
    const name = c.req.query('name')?.trim()
    if (!name) throw new ApiError(400, 'invalid_request', 'Send one of catalogId, sourceUrl or name.')
    return albumByName(db, libIds, name)
  }

  const artistFrom = (c: Context, libIds: number[]): ArtistRow | undefined => {
    const catalogId = c.req.query('catalogId')
    if (catalogId) return ID.test(catalogId) ? artistById(db, libIds, catalogId) : undefined
    const ref = parseSourceUrl(sid, c.req.query('sourceUrl'))
    if (c.req.query('sourceUrl')) return ref?.kind === 'artist' ? artistById(db, libIds, ref.id) : undefined
    const name = c.req.query('name')?.trim()
    if (!name) throw new ApiError(400, 'invalid_request', 'Send one of catalogId, sourceUrl or name.')
    return artistByName(db, libIds, name)
  }

  app.get('/music/catalog/storefronts', (c) => {
    auth(c)
    return c.json({ storefronts: [{ code: REGION, name: getSetting(db, 'serverName') }] })
  })

  /**
   * Home's rows, each with its whole list; albums and singles newest first. A row on Home shows the first
   * SHELF_SIZE items; "See all" (every row offers it) pages the whole list
   * from /catalog/shelves/<id>. `items(offset, limit)` writes only the asked part,
   * so artist pictures are looked up for one page at a time.
   */
  type Row = {
    id: string
    title: string
    resourceType: 'album' | 'artist' | 'song' | 'playlist'
    total: number
    items: (offset: number, limit: number) => object[]
    /** What the row is about; none for this server's own music. */
    category?: string
    /** What Home shows of the row, when that isn't simply how it starts. */
    sample?: () => object[]
  }

  const genreRowId = (name: string) => `genre-${createHash('sha256').update(name).digest('hex').slice(0, 12)}`

  const homeRows = (libIds: number[]): Row[] => {
    const newest = albumList(db, libIds, 'newest', MAX_LIST, 0)
    const albums = newest.filter((a) => releaseType(a) === 'album')
    const singles = newest.filter((a) => releaseType(a) !== 'album')
    const singlesTitle = singles.some((a) => releaseType(a) === 'ep') ? 'Singles & EPs' : 'Singles'
    const artists = listArtists(db, libIds).filter((a) => a.name !== VARIOUS_ARTISTS).sort((a, b) => b.albumCount - a.albumCount || a.name.localeCompare(b.name))
    const rows: Row[] = [
      { id: 'albums', title: 'Albums', resourceType: 'album', total: albums.length, items: (o, l) => albums.slice(o, o + l).map(shapes.albumItem) },
      { id: 'singles', title: singlesTitle, resourceType: 'album', total: singles.length, items: (o, l) => singles.slice(o, o + l).map(shapes.albumItem) },
      {
        id: 'artists',
        title: 'Artists',
        resourceType: 'artist',
        total: artists.length,
        items: (o, l) => artists.slice(o, o + l).map((a) => shapes.artistItem(a, artistArt(libIds, a.id))),
      },
    ]
    const biggest = genres(db, libIds)
      .filter((g) => g.songCount >= GENRE_MIN_SONGS)
      .sort((a, b) => b.songCount - a.songCount)
      .slice(0, GENRE_ROWS)
    for (const g of biggest) {
      rows.push({
        id: genreRowId(g.name),
        title: g.name,
        resourceType: 'song',
        total: g.songCount,
        items: (o, l) => tracksByGenre(db, libIds, g.name, l, o).map(shapes.songItem),
        ...(g.songCount > SHELF_SIZE && { sample: () => randomTracks(db, libIds, SHELF_SIZE, { genre: g.name }).map(shapes.songItem) }),
      })
    }
    return rows.filter((r) => r.total > 0)
  }

  const linkedRow = (row: LinkedRow, category: string): Row => {
    const items = linkedRowItems(row)
    return {
      id: row.id,
      title: row.title,
      resourceType: row.kind,
      category,
      total: items.length,
      items: (o, l) => items.slice(o, o + l),
      // The Player's page with all tiles shows what Home was sent.
      ...(TILE_CATEGORIES.includes(category) && { sample: () => items }),
    }
  }

  const categoryOf = ({ category }: LinkedRow) => (category && PLAYER_CATEGORIES.includes(category) ? category : OTHER_ROWS)

  const listenerOf = (c: Context, { user, libIds }: ReturnType<typeof auth>): Listener => ({
    userId: user.id,
    taste: readTaste(db, user.id, libIds),
    country: countryFrom(c),
  })

  /** What linked services have for one person's Home: the rows chosen for them, then those everybody gets. */
  const linkedRows = async (listener: Listener): Promise<Row[]> => {
    const [chosen, others] = await Promise.all([personal.rows(listener), linkedMusic.forCountry(listener.country).rows()])
    return [...chosen.map((row) => linkedRow(row, FOR_YOU)), ...others.map((row) => linkedRow(row, categoryOf(row)))]
  }

  app.get('/music/catalog/discovery', async (c) => {
    const person = auth(c)
    const linked = await linkedRows(listenerOf(c, person))
    const shelves = [...homeRows(person.libIds), ...linked].map((r) => ({
      id: r.id,
      title: r.title,
      resourceType: r.resourceType,
      category: r.category,
      items: r.sample?.() ?? r.items(0, SHELF_SIZE),
      seeAll: true,
    }))
    c.header('cache-control', 'no-store')
    return c.json({ shelves })
  })

  /** A Home row in full, a page at a time: "See all". */
  app.get('/music/catalog/shelves/:id', async (c) => {
    const person = auth(c)
    const isWanted = (r: Row) => r.id === c.req.param('id')
    const row = homeRows(person.libIds).find(isWanted) ?? (await linkedRows(listenerOf(c, person))).find(isWanted)
    if (!row) throw notFound()
    const offset = Math.max(0, Number.parseInt(c.req.query('offset') ?? '0', 10) || 0)
    const limit = Math.min(100, Math.max(1, Number.parseInt(c.req.query('limit') ?? '50', 10) || 50))
    const next = offset + limit
    return c.json({ id: row.id, resourceType: row.resourceType, items: row.items(offset, limit), ...(next < row.total ? { nextOffset: next } : {}) })
  })

  // ---- Pages by identity (search and the library open these) -----------------------
  // Registered before the pages by id, which would otherwise take "detail" as an id.

  app.get('/music/catalog/albums/detail', async (c) => {
    const { libIds } = auth(c)
    const album = albumFrom(c, libIds)
    if (!album) {
      const page = await linkedAlbum(musicFor(c), c.req.query('catalogId'))
      if (!page) throw notFound()
      return c.json({ ...linkedReleaseDetailJson(page), stale: false, fetchedAt: deps.now().toISOString() })
    }
    return c.json({
      release: shapes.releaseJson(album),
      tracks: tracksOfAlbum(db, libIds, album.id).map(shapes.trackJson),
      stale: false,
      fetchedAt: deps.now().toISOString(),
    })
  })

  app.get('/music/catalog/artists/detail', async (c) => {
    const { libIds } = auth(c)
    const artist = artistFrom(c, libIds)
    if (!artist) {
      const page = await linkedArtistFrom(c)
      if (!page) throw notFound()
      return c.json({ ...linkedArtistDetailJson(page), stale: false, fetchedAt: deps.now().toISOString() })
    }
    const releases = albumsOfArtist(db, libIds, artist.id)
    return c.json({
      artist: {
        ...shapes.providerArtistJson(artist, artistArt(libIds, artist.id)),
        genreNames: [...new Set(releases.map((r) => r.genre).filter((g): g is string => !!g))].slice(0, 32),
      },
      topSongs: tracksOfArtist(db, libIds, artist.id, 10).map(shapes.trackJson),
      releases: releases.map(shapes.releaseJson),
      relatedArtists: [],
      stale: false,
      fetchedAt: deps.now().toISOString(),
    })
  })

  /** "See all" on an artist page. */
  app.get('/music/catalog/artists/detail/view/:section', async (c) => {
    const { libIds } = auth(c)
    const artist = artistFrom(c, libIds)
    const limit = Math.min(200, Math.max(1, Number.parseInt(c.req.query('limit') ?? '100', 10) || 100))
    const section = sectionNamed(c.req.param('section'))
    if (!artist) {
      const list = linkedSection(await linkedArtistFrom(c), section)
      if (!list) throw notFound()
      return c.json({ resourceType: list.resourceType, items: list.asOnIdentityPages().slice(0, limit) })
    }
    if (section === 'top-songs') return c.json({ resourceType: 'song', items: tracksOfArtist(db, libIds, artist.id, limit).map(shapes.trackJson) })
    if (section === 'similar-artists') return c.json({ resourceType: 'artist', items: [] })
    if (section !== 'full-albums' && section !== 'singles') throw notFound()
    const releases = albumsOfArtist(db, libIds, artist.id).filter((a) => (section === 'singles') === (releaseType(a) !== 'album'))
    return c.json({ resourceType: 'album', items: releases.slice(0, limit).map(shapes.releaseJson) })
  })

  /** An artist by name, for a song's artist link. Only our own: the Player goes on to ask for the page by name or id. */
  app.get('/music/catalog/artists/resolve', (c) => {
    const { libIds } = auth(c)
    const name = c.req.query('name')?.trim()
    const artist = name ? artistByName(db, libIds, name) : undefined
    if (!artist) throw notFound()
    return c.json({ artist: shapes.artistItem(artist, artistArt(libIds, artist.id)) })
  })

  /** A song's album, for "Go to album". */
  app.get('/music/catalog/songs/album', async (c) => {
    const { libIds } = auth(c)
    const catalogId = c.req.query('catalogId')
    const ref = parseSourceUrl(sid, c.req.query('sourceUrl'))
    const id = catalogId && ID.test(catalogId) ? catalogId : ref?.kind === 'track' ? ref.id : undefined
    let track = id ? trackById(db, libIds, id) : undefined
    if (!track) {
      const title = (c.req.query('title') ?? '').trim().toLowerCase()
      const artist = (c.req.query('artist') ?? '').trim().toLowerCase()
      if (title) track = searchTracks(db, libIds, title, 50).find((t) => t.title.toLowerCase() === title && (!artist || t.artistName.toLowerCase() === artist))
    }
    if (track) return c.json({ album: { provider: PROVIDER, catalogId: track.albumId, name: track.albumName, artistName: track.albumArtistName } })

    const title = c.req.query('title')?.trim()
    const linked = title ? await musicFor(c).songNamed(title, c.req.query('artist')?.trim() ?? '') : null
    if (!linked) throw notFound()
    return c.json({ album: { provider: PROVIDER, catalogId: linked.albumCatalogId, name: linked.album ?? linked.title, artistName: linked.artist } })
  })

  // ---- Pages by id (Home rows open these) ---------------------------------------------

  app.get('/music/catalog/albums/:id', async (c) => {
    const { libIds } = auth(c)
    const id = c.req.param('id')
    const linked = await linkedAlbum(musicFor(c), id)
    if (linked) return c.json(linkedAlbumPageJson(linked))

    const album = ID.test(id) ? albumById(db, libIds, id) : undefined
    if (!album) throw notFound()
    return c.json({ album: shapes.albumItem(album), tracks: tracksOfAlbum(db, libIds, album.id).map(shapes.songItem) })
  })

  /** Only linked services have playlists to browse, and mixes made of their songs; a person's own are part of their library. */
  app.get('/music/catalog/playlists/:id', async (c) => {
    const person = auth(c)
    const id = c.req.param('id')
    const page = isMixId(id) ? await personal.mix(listenerOf(c, person), id) : await musicFor(c).playlist(id)
    if (!page) throw notFound()
    return c.json(linkedPlaylistPageJson(page))
  })

  app.get('/music/catalog/artists/:id', async (c) => {
    const { libIds } = auth(c)
    const id = c.req.param('id')
    const linked = await musicFor(c).artist(id)
    if (linked) return c.json(linkedArtistPageJson(linked))

    const artist = ID.test(id) ? artistById(db, libIds, id) : undefined
    if (!artist) throw notFound()
    const releases = albumsOfArtist(db, libIds, artist.id)
    return c.json({
      artist: shapes.artistItem(artist, artistArt(libIds, artist.id)),
      topSongs: tracksOfArtist(db, libIds, artist.id, 10).map(shapes.songItem),
      albums: releases.filter((a) => releaseType(a) === 'album').map(shapes.albumItem),
      singles: releases.filter((a) => releaseType(a) !== 'album').map(shapes.albumItem),
      similarArtists: [],
    })
  })

  /** "See all" on an artist page opened from Home, a page at a time. */
  app.get('/music/catalog/artists/:id/view/:section', async (c) => {
    const { libIds } = auth(c)
    const id = c.req.param('id')
    const offset = Math.max(0, Number.parseInt(c.req.query('offset') ?? '0', 10) || 0)
    const limit = Math.min(100, Math.max(1, Number.parseInt(c.req.query('limit') ?? '50', 10) || 50))
    const page = (resourceType: string, all: object[]) =>
      c.json({ resourceType, items: all.slice(offset, offset + limit), ...(offset + limit < all.length ? { nextOffset: offset + limit } : {}) })
    const section = sectionNamed(c.req.param('section'))
    const linked = linkedSection(await musicFor(c).artist(id), section)
    if (linked) return page(linked.resourceType, linked.asOnIdPages())

    const artist = ID.test(id) ? artistById(db, libIds, id) : undefined
    if (!artist) throw notFound()
    if (section === 'top-songs') return page('song', tracksOfArtist(db, libIds, artist.id, MAX_LIST).map(shapes.songItem))
    if (section === 'similar-artists') return page('artist', [])
    if (section !== 'full-albums' && section !== 'singles') throw notFound()
    const releases = albumsOfArtist(db, libIds, artist.id).filter((a) => (section === 'singles') === (releaseType(a) !== 'album'))
    return page('album', releases.map(shapes.albumItem))
  })

  // ---- Search ------------------------------------------------------------------------

  /** `apart` names the kinds the Player lists by themselves: videos, podcasts and stations. Without it they stay among the rest. */
  app.get('/music/search/all', async (c) => {
    const { libIds } = auth(c)
    const q = (c.req.query('q') ?? '').trim().slice(0, 500)
    if (!q) return c.json({ songs: [], artists: [], albums: [], playlists: [] })

    const music = musicFor(c)
    const apart = new Set((c.req.query('apart') ?? '').split(','))
    const [linked, stations] = await Promise.all([music.search(q), apart.has('stations') ? music.stationsNamed(q) : []])
    const songs = searchTracks(db, libIds, q, 25).map(shapes.trackJson)
    const artists = searchArtists(db, libIds, q, 10).map((a) => shapes.providerArtistJson(a, artistArt(libIds, a.id)))
    const albums = searchAlbums(db, libIds, q, 10).map(shapes.releaseJson)
    const hasOwn = songs.length + artists.length + albums.length > 0
    return c.json({
      songs: [...songs, ...linkedSongs(apart.has('videos') ? linked.songs : [...linked.songs, ...linked.videos])],
      artists: [...artists, ...linked.artists.map(linkedArtistJson)],
      albums: [...albums, ...linked.albums.map(linkedReleaseJson)],
      playlists: (apart.has('podcasts') ? linked.playlists : [...linked.playlists, ...linked.podcasts]).map(linkedPlaylistItem),
      ...(apart.has('videos') && { videos: linkedSongs(linked.videos) }),
      ...(apart.has('podcasts') && { podcasts: linked.podcasts.map(linkedPlaylistItem) }),
      ...(apart.has('stations') && { stations: linkedSongs(stations) }),
      // What the person has here comes first, so the best match of all is only named when that is nothing.
      top: hasOwn ? undefined : topOf(linked),
    })
  })

  // ---- Pages of linked services --------------------------------------------------------

  /** An album, or what a song's "Go to album" leads to instead: the show of an episode. */
  const linkedAlbum = async (music: LinkedMusic, id: string | undefined): Promise<LinkedAlbumPage | null> => {
    if (parsePageId(id)?.kind === 'album') return music.album(id)
    const page = await music.playlist(id)
    return page && asAlbumPage(page)
  }

  const linkedArtistFrom = async (c: Context): Promise<LinkedArtistPage | null> => {
    const name = c.req.query('name')?.trim()
    const id = c.req.query('catalogId') ?? (name && (await musicFor(c).artistNamed(name))?.pageId)
    return id ? musicFor(c).artist(id) : null
  }

  return app
}

/** The Player names the albums differently on its two kinds of artist page. */
const sectionNamed = (name: string) => (name === 'albums' ? 'full-albums' : name)

/** One section of a linked artist's page, written as either kind of page needs it; null when there is no such section. */
function linkedSection(page: LinkedArtistPage | null, section: string) {
  if (!page) return null
  const listOf = <T>(resourceType: string, items: T[], asItem: (item: T) => object, asDetail: (item: T) => object) => ({
    resourceType,
    asOnIdPages: () => items.map(asItem),
    asOnIdentityPages: () => items.map(asDetail),
  })
  if (section === 'top-songs') return listOf('song', page.songs, linkedSongItem, linkedTrackJson)
  if (section === 'full-albums') return listOf('album', page.albums, linkedAlbumItem, linkedReleaseJson)
  if (section === 'singles') return listOf('album', page.singles, linkedAlbumItem, linkedReleaseJson)
  if (section === 'similar-artists') return listOf('artist', page.similarArtists, linkedArtistItem, linkedArtistJson)
  return null
}

/** The best match of a search, as the Player's result card takes it. */
function topOf({ top, songs, artists, albums, playlists }: LinkedSearch) {
  if (top === 'songs' && songs[0]) return { kind: 'song', item: linkedTrackJson(songs[0]) }
  if (top === 'artists' && artists[0]) return { kind: 'artist', item: linkedArtistJson(artists[0]) }
  if (top === 'albums' && albums[0]) return { kind: 'album', item: linkedReleaseJson(albums[0]) }
  if (top === 'playlists' && playlists[0]) return { kind: 'playlist', item: linkedPlaylistItem(playlists[0]) }
  return undefined
}
