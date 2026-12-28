import { type Context, Hono } from 'hono'
import { z } from 'zod'
import type { AppDeps } from '../context.js'
import { ApiError } from '../http/errors.js'
import { readJson } from '../http/validate.js'
import type { ProviderTrack } from '../links/schemas.js'
import { withoutOwn } from '../links/songNames.js'
import { libraryArea } from '../media/libraryFile.js'
import { type TrackRow, lyricsOf, randomTracks, searchTracks, trackById, tracksOfAlbum, tracksOfArtist } from '../music/catalog.js'
import { serverId } from '../surfaces/common.js'
import { isForeignUrl, lyricsShape, parseSourceUrl } from '../surfaces/provider.js'
import { accountAuth, accountShapes, countryFrom } from './common.js'
import { linkedStationJson, linkedTrackJson } from './linkedShapes.js'

/**
 * The parts of Last Music Player's account API it finds under `features` in GET /v1/server:
 * searching for songs, lyrics, songs to play next and reading a playlist from its address.
 * What this server's own library has comes first; linked services add the rest.
 */

const OWN_RESULTS = 50
const RELATED_SONGS = 25
const RELATED_BY_ARTIST = 10

const ImportBody = z.object({ url: z.string().trim().min(1).max(2048) })

export function listeningRoutes(deps: AppDeps) {
  const { db, linkedMusic } = deps
  const sid = serverId(deps.secret)
  const { trackJson } = accountShapes(sid)
  const app = new Hono()

  const auth = (c: Context) => accountAuth(deps, c)
  const notFound = () => new ApiError(404, 'not_found', 'No songs were found at that link.')

  app.get('/music/search', async (c) => {
    const { libIds } = auth(c)
    const query = (c.req.query('q') ?? '').trim().slice(0, 500)
    if (!query) return c.json({ results: [] })

    const linked = await linkedMusic.forCountry(countryFrom(c)).search(query)
    const own = searchTracks(db, libIds, query, OWN_RESULTS)
    return c.json({ results: [...own.map(trackJson), ...linkedSongs(withoutOwn([...linked.songs, ...linked.videos], own))] })
  })

  // ---- Lyrics -----------------------------------------------------------------

  app.get('/music/lyrics', async (c) => {
    const { libIds } = auth(c)
    const about = new URL(c.req.url).searchParams
    const address = c.req.query('sourceUrl')

    const own = isForeignUrl(sid, address) ? null : await ownLyrics(libIds, about, address)
    if (own) return c.json(own)
    const service = isForeignUrl(sid, address) ? deps.links.owner(address) : null
    const fromItsService = service && address ? await deps.links.providerLyrics(address, about.toString()) : null
    const found = lyricsShape((fromItsService ?? {}) as Record<string, unknown>)
    if (found.found) return c.json(found)
    return c.json(lyricsShape(((await linkedMusic.lyrics(about, service)) ?? {}) as Record<string, unknown>))
  })

  const ownLyrics = async (libIds: number[], about: URLSearchParams, address: string | undefined) => {
    const ref = parseSourceUrl(sid, address)
    const track = (ref?.kind === 'track' ? trackById(db, libIds, ref.id) : undefined) ?? trackNamed(libIds, about)
    const lyrics = track ? await lyricsOf(track, libraryArea(db, deps.env.mediaRoot, track.libraryId)) : null
    if (!track || !lyrics || (!lyrics.plain && !lyrics.synced.length)) return null
    return {
      found: true,
      instrumental: false,
      source: 'library',
      trackName: track.title,
      artistName: track.artistName,
      plain: lyrics.plain,
      ...(lyrics.synced.length ? { synced: lyrics.synced } : {}),
    }
  }

  const trackNamed = (libIds: number[], about: URLSearchParams): TrackRow | undefined => {
    const title = (about.get('title') ?? '').trim().toLowerCase()
    const artist = (about.get('artist') ?? '').trim().toLowerCase()
    if (!title) return undefined
    return searchTracks(db, libIds, title, OWN_RESULTS).find((t) => t.title.toLowerCase() === title && (!artist || t.artistName.toLowerCase() === artist))
  }

  // ---- What to play next ------------------------------------------------------

  /**
   * Songs to play after one. For our own: the same artist first, then the same genre, then
   * whatever a linked service says goes with it, and only then just any song.
   */
  app.get('/music/related', async (c) => {
    const { libIds } = auth(c)
    const address = c.req.query('sourceUrl')
    if (isForeignUrl(sid, address)) return c.json({ results: linkedSongs(await linkedMusic.related(address)) })

    const ref = parseSourceUrl(sid, address)
    const seed = ref?.kind === 'track' ? trackById(db, libIds, ref.id) : undefined
    if (!seed) return c.json({ results: [] })

    const songs = similarOwnSongs(libIds, seed).map(trackJson)
    const missing = RELATED_SONGS - songs.length
    if (missing <= 0) return c.json({ results: shuffle(songs) })

    const linked = linkedSongs(await linkedMusic.radio(seed.title, seed.artistName)).slice(0, missing)
    if (linked.length) return c.json({ results: shuffle([...songs, ...linked]) })

    const known = new Set([seed.id, ...songs.map((song) => song.id)])
    const others = randomTracks(db, libIds, RELATED_SONGS * 2, { excludeId: seed.id }).filter((t) => !known.has(t.id))
    return c.json({ results: shuffle([...songs, ...others.slice(0, missing).map(trackJson)]) })
  })

  const similarOwnSongs = (libIds: number[], seed: TrackRow): TrackRow[] => {
    const byArtist = shuffle(tracksOfArtist(db, libIds, seed.artistId, 200).filter((t) => t.id !== seed.id)).slice(0, RELATED_BY_ARTIST)
    const ofGenre = seed.genre ? randomTracks(db, libIds, RELATED_SONGS * 2, { genre: seed.genre, excludeId: seed.id }) : []
    const songs = new Map([...byArtist, ...ofGenre].map((t) => [t.id, t]))
    return [...songs.values()].slice(0, RELATED_SONGS)
  }

  // ---- Reading a playlist from its address ------------------------------------

  app.post('/music/import', async (c) => {
    const { libIds } = auth(c)
    const { url } = await readJson(c, ImportBody)
    if (!isForeignUrl(sid, url)) {
      const ref = parseSourceUrl(sid, url)
      const songs = ref?.kind === 'album' ? tracksOfAlbum(db, libIds, ref.id) : []
      if (!songs.length) throw notFound()
      return c.json({ title: songs[0]!.albumName, results: songs.map(trackJson) })
    }

    const found = await linkedMusic.importFrom(url)
    if (!found) throw notFound()
    return c.json({ title: found.title, results: linkedSongs(found.songs) })
  })

  return app
}

/** Each song once, however many linked services or lists have it. */
export function linkedSongs(songs: ProviderTrack[]) {
  return eachOnce(songs).map(linkedTrackJson)
}

export function linkedStations(stations: ProviderTrack[]) {
  return eachOnce(stations).map(linkedStationJson)
}

function eachOnce(songs: ProviderTrack[]): ProviderTrack[] {
  return [...new Map(songs.map((song) => [song.sourceUrl, song])).values()]
}

function shuffle<T>(items: T[]): T[] {
  const mixed = [...items]
  for (let i = mixed.length - 1; i > 0; i--) {
    const j = Math.floor(Math.random() * (i + 1))
    ;[mixed[i], mixed[j]] = [mixed[j]!, mixed[i]!]
  }
  return mixed
}
