import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { lmpLinkedSongs } from '../src/db/schema.js'
import type { TagReader } from '../src/library/music.js'
import { broadcastAddress, linkedSongId, pageId, parsePageId, parseSongAddress, songAddress } from '../src/links/musicAddress.js'
import { RefreshingCache } from '../src/links/refreshingCache.js'
import type { FetchLike } from '../src/links/http.js'
import { writeFile } from './fixtures.js'
import { makeServer } from './helpers.js'

/** The music of a linked music add-on for people signed in to this server with Last Music Player: links/linkedMusic.ts. */

const ADDRESS = 'https://songs.test'
const KEY = 'a-key-of-the-addon'
const SONG = songAddress('songbird', 'yt-abc')
const STATION = broadcastAddress('songbird', 'stations', 'st-1')!

const MANIFEST = {
  id: 'songbird',
  name: 'Songbird',
  version: '1.2.0',
  contract: 1,
  capabilities: ['match', 'prepare', 'stream', 'search', 'pages', 'home', 'moods', 'radio', 'import', 'lyrics', 'podcasts', 'stations'],
}

const song = (id: string, title = id) => ({ id, title, artists: ['Remote Band'], durationMs: 214000 })
const FAR_SONG = { ...song('yt-abc', 'Far Song'), artistId: 'UC1', album: 'Far Album', albumId: 'al-1', artworkUrl: 'https://covers.test/far.jpg' }
const FAR_ALBUM = { id: 'al-1', title: 'Far Album', artists: ['Remote Band'], kind: 'album', year: 2021, artworkUrl: 'https://covers.test/far.jpg' }
const REMOTE_BAND = { id: 'UC1', name: 'Remote Band', artworkUrl: 'https://covers.test/band.jpg' }
const LISTS = [{ id: 'pl-1', title: 'Quiet', owner: 'Songbird', songCount: 2, artworkUrl: 'https://covers.test/quiet.jpg' }, { id: 'pl-2', title: 'Slow' }]

const PICTURE = new Uint8Array([0xff, 0xd8, 0xff, 0xe0])

const page = (kind: 'album' | 'artist' | 'playlist' | 'podcast' | 'mood', id: string) => pageId({ addonId: 'songbird', kind, id })

interface Asked {
  url: URL
  body: unknown
}
type Answer = (asked: Asked) => Response

const addonAnswers = (): Record<string, Answer> => ({
  [`/${KEY}/manifest.json`]: () => Response.json(MANIFEST),
  '/v1/search': () =>
    Response.json({
      top: 'artists',
      songs: [FAR_SONG],
      videos: [song('yt-live', 'Far Song (Live)')],
      albums: [FAR_ALBUM],
      artists: [REMOTE_BAND],
      playlists: LISTS,
      podcasts: [{ id: 'pod-1', title: 'Far Talk', author: 'A Host' }],
    }),
  '/v1/albums/al-1': () => Response.json({ ...FAR_ALBUM, description: 'Their second.', songs: [song('yt-1', 'One'), FAR_SONG] }),
  '/v1/artists/UC1': () =>
    Response.json({ ...REMOTE_BAND, description: 'A band.', songs: [FAR_SONG], albums: [FAR_ALBUM], singles: [], similarArtists: [{ id: 'UC2', name: 'Other Band' }] }),
  '/v1/playlists/pl-1': () => Response.json({ ...LISTS[0], songs: [song('a1'), song('a2')] }),
  '/v1/playlists/pl-2': () => Response.json({ ...LISTS[1], songs: [song('b1'), song('a2'), song('b3')] }),
  '/v1/home': () =>
    Response.json({
      rows: [
        { id: 'top-songs', category: 'top-songs', title: 'Top songs', songs: [FAR_SONG] },
        { id: 'countries', category: 'countries', title: 'Countries', countries: ['IN'] },
        { id: 'new', category: 'new-releases', title: 'New releases', albums: [FAR_ALBUM] },
      ],
    }),
  '/v1/moods': () => Response.json({ moods: [{ id: 'chill', title: 'Chill' }], genres: [], decades: [] }),
  '/v1/moods/chill': () => Response.json({ title: 'Chill', rows: [{ title: 'Featured', playlists: LISTS }] }),
  '/v1/podcasts': () => Response.json({ podcasts: [{ id: 'pod-1', title: 'Far Talk', author: 'A Host' }] }),
  '/v1/podcasts/pod-1': () => Response.json({ id: 'pod-1', title: 'Far Talk', episodes: [{ id: 'ep-1', title: 'First talk', podcast: 'Far Talk', podcastId: 'pod-1' }] }),
  '/v1/stations': () => Response.json({ stations: [{ id: 'st-1', name: 'Far FM', tags: ['jazz'] }] }),
  '/v1/radio': () => Response.json({ songs: [song('yt-next', 'Next Song')] }),
  '/v1/import': () => Response.json({ title: 'Mine', songs: [FAR_SONG] }),
  '/v1/lyrics': () => Response.json({ text: 'One\nTwo' }),
  '/v1/prepare/yt-abc': () => new Response(null, { status: 202 }),
  '/v1/stream/yt-abc': () => new Response('song', { headers: { 'content-type': 'audio/flac' } }),
  '/far.jpg': () => new Response(PICTURE),
  '/page.html': () => new Response('<p>', { headers: { 'content-type': 'text/html' } }),
})

const OWN_TAGS: Record<string, { title: string; artist: string; album: string; genres: string[] }> = {
  '01.flac': { title: 'Opening', artist: 'Harbour Lights', album: 'Tidal', genres: ['Ambient'] },
  '02.flac': { title: 'Undertow', artist: 'Harbour Lights', album: 'Tidal', genres: ['Ambient'] },
}

const tagReader: TagReader = async (file) => {
  const tags = OWN_TAGS[path.basename(file)]
  return tags ? ({ common: { ...tags }, format: { duration: 200, codec: 'FLAC' } } as never) : null
}

/** This server with two songs of its own and the add-on linked; `call` asks as the signed-in Player does. */
async function setup(changes: Record<string, Answer> = {}) {
  const answers = { ...addonAnswers(), ...changes }
  const asked: Asked[] = []
  const fetch = (async (input: URL | string, init?: RequestInit) => {
    const request = { url: new URL(String(input)), body: init?.body ? JSON.parse(String(init.body)) : undefined }
    asked.push(request)
    return answers[request.url.pathname]?.(request) ?? new Response('nothing here', { status: 404 })
  }) as FetchLike

  const s = makeServer({ fetch, tagReader })
  writeFile(s.deps.env.mediaRoot, 'music/Tidal/01.flac', 4000)
  writeFile(s.deps.env.mediaRoot, 'music/Tidal/02.flac', 4000)
  const cookie = await s.claim()
  await s.request('/api/libraries', { body: { name: 'Music', kind: 'music', folders: ['music'] }, cookie })
  await s.deps.scanner.whenIdle()
  const link = await (await s.request('/api/links', { body: { url: `${ADDRESS}/${KEY}/manifest.json` }, cookie })).json()

  const { access_token: key } = await (await s.request('/v1/auth/password', { body: { name: 'Dev', password: 'correct horse' } })).json()
  const call = (p: string, body?: object, method?: string) => s.request(`/v1${p}`, { body, method, headers: { authorization: `Bearer ${key}` } })
  const read = async (p: string, body?: object) => (await call(p, body)).json()
  const change = (body: object) => s.request(`/api/links/${link.id}`, { method: 'PATCH', body, cookie })
  const askedPaths = () => asked.map((request) => request.url.pathname + request.url.search)
  return { s, cookie, call, read, change, asked, askedPaths, answers }
}

type Shelf = { id: string; title: string; resourceType: string; items: Array<Record<string, unknown>> }

describe("a linked add-on's Home rows", () => {
  it('come after the rows of the own library, and open in full', async () => {
    const { read } = await setup()
    const { shelves } = (await read('/music/catalog/discovery')) as { shelves: Shelf[] }
    expect(shelves.map((shelf) => [shelf.title, shelf.resourceType])).toEqual([
      ['Albums', 'album'],
      ['Artists', 'artist'],
      ['Top songs', 'song'],
      ['New releases', 'album'],
      ['Moods', 'playlist'],
      ['Podcasts', 'playlist'],
      ['Live radio', 'song'],
    ])

    const topSongs = shelves[2]!
    expect(topSongs.id).toMatch(/^x-[0-9a-f]{24}$/)
    expect(topSongs.items[0]).toEqual({
      resourceType: 'song',
      id: linkedSongId(SONG),
      catalogId: linkedSongId(SONG),
      provider: 'library',
      title: 'Far Song',
      artistName: 'Remote Band',
      albumName: 'Far Album',
      artworkUrl: 'https://covers.test/far.jpg',
      sourceUrl: SONG,
      durationMs: 214000,
      albumCatalogId: page('album', 'al-1'),
      artistCatalogId: page('artist', 'UC1'),
    })
    expect(await read(`/music/catalog/shelves/${topSongs.id}`)).toEqual({ id: topSongs.id, resourceType: 'song', items: topSongs.items })
  })

  it('are asked for once, and stay away when the owner keeps the add-on off Home or turns it off', async () => {
    const { read, change, askedPaths } = await setup()
    const titles = async () => ((await read('/music/catalog/discovery')) as { shelves: Shelf[] }).shelves.map((shelf) => shelf.title)
    await titles()
    await titles()
    expect(askedPaths().filter((p) => p === '/v1/home')).toHaveLength(1)

    expect((await change({ hideCatalogs: true })).status).toBe(200)
    expect(await titles()).toEqual(['Albums', 'Artists'])
    await change({ hideCatalogs: false, enabled: false })
    expect(await titles()).toEqual(['Albums', 'Artists'])
  })

  it("show the owner's country", async () => {
    const { s, cookie, read, askedPaths } = await setup()
    expect((await s.request('/api/settings', { method: 'PATCH', body: { musicCountry: 'india' }, cookie })).status).toBe(400)
    await s.request('/api/settings', { method: 'PATCH', body: { musicCountry: 'IN' }, cookie })
    await read('/music/catalog/discovery')
    expect(askedPaths()).toEqual(expect.arrayContaining(['/v1/home?country=IN', '/v1/moods?country=IN']))
  })

  it("show this server's own rows when the add-on fails", async () => {
    const broken = () => new Response('oops', { status: 500 })
    const { read } = await setup({ '/v1/home': broken, '/v1/moods': broken, '/v1/podcasts': () => Response.json([]), '/v1/stations': broken })
    const { shelves } = (await read('/music/catalog/discovery')) as { shelves: Shelf[] }
    expect(shelves.map((shelf) => shelf.title)).toEqual(['Albums', 'Artists'])
  })
})

describe("a linked add-on's pages", () => {
  it('open albums from Home and from search', async () => {
    const { read, call } = await setup()
    const id = encodeURIComponent(page('album', 'al-1'))
    const fromHome = await read(`/music/catalog/albums/${id}`)
    expect(fromHome.album).toMatchObject({ resourceType: 'album', title: 'Far Album', artistName: 'Remote Band', releaseDate: '2021', trackCount: 2, description: 'Their second.' })
    // What the add-on left out for the song is taken from its album.
    expect(fromHome.tracks[0]).toMatchObject({ title: 'One', albumName: 'Far Album', albumCatalogId: page('album', 'al-1'), artworkUrl: FAR_ALBUM.artworkUrl })

    const fromSearch = await read(`/music/catalog/albums/detail?catalogId=${id}`)
    expect(fromSearch.release).toMatchObject({ provider: 'library', releaseType: 'album', name: 'Far Album' })
    expect(fromSearch.tracks.map((track: { title: string }) => track.title)).toEqual(['One', 'Far Song'])
    expect((await call(`/music/catalog/albums/${encodeURIComponent(page('album', 'gone'))}`)).status).toBe(404)
  })

  it('open artists by id or name, and each of their sections in full', async () => {
    const { read, call } = await setup()
    const id = encodeURIComponent(page('artist', 'UC1'))
    const fromHome = await read(`/music/catalog/artists/${id}`)
    expect(fromHome).toMatchObject({ artist: { title: 'Remote Band', description: 'A band.' }, albums: [{ title: 'Far Album' }], singles: [], similarArtists: [{ title: 'Other Band' }] })

    const byId = await read(`/music/catalog/artists/detail?catalogId=${id}`)
    expect(byId).toMatchObject({ artist: { name: 'Remote Band', biography: 'A band.' }, releases: [{ name: 'Far Album' }], relatedArtists: [{ name: 'Other Band' }] })
    const byName = await read('/music/catalog/artists/detail?name=remote%20band')
    expect(byName.artist).toEqual(byId.artist)

    expect((await read(`/music/catalog/artists/detail/view/albums?catalogId=${id}`)).items).toEqual(byId.releases)
    expect((await read(`/music/catalog/artists/${id}/view/similar-artists`)).items).toEqual(fromHome.similarArtists)
    expect((await call(`/music/catalog/artists/${id}/view/nothing`)).status).toBe(404)
    // The own library's page, asked for in the same way.
    expect((await read('/music/catalog/artists/detail/view/albums?name=Harbour%20Lights')).items).toMatchObject([{ name: 'Tidal' }])
  })

  it('open playlists, podcasts and moods as lists of songs', async () => {
    const { read } = await setup()
    const open = (id: string) => read(`/music/catalog/playlists/${encodeURIComponent(id)}`)
    const titles = (list: { tracks: Array<{ title: string }> }) => list.tracks.map((track) => track.title)

    const playlist = await open(page('playlist', 'pl-1'))
    expect(playlist.playlist).toMatchObject({ resourceType: 'playlist', title: 'Quiet', curatorName: 'Songbird', trackCount: 2 })
    expect(titles(playlist)).toEqual(['a1', 'a2'])

    const podcast = await open(page('podcast', 'pod-1'))
    expect(podcast.tracks[0]).toMatchObject({ title: 'First talk', sourceUrl: broadcastAddress('songbird', 'episodes', 'ep-1'), albumCatalogId: page('podcast', 'pod-1') })
    const asAlbum = await read(`/music/catalog/albums/detail?catalogId=${encodeURIComponent(page('podcast', 'pod-1'))}`)
    expect(asAlbum).toMatchObject({ release: { name: 'Far Talk' }, tracks: [{ title: 'First talk' }] })

    const mood = await open(page('mood', 'chill'))
    expect(mood.playlist).toMatchObject({ title: 'Chill', artworkUrl: LISTS[0]!.artworkUrl })
    // One song from each playlist in turn, and none twice.
    expect(titles(mood)).toEqual(['a1', 'b1', 'a2', 'b3'])
  })

  it("lead to a song's album", async () => {
    const { read, call } = await setup()
    expect(await read('/music/catalog/songs/album?title=far%20song&artist=Remote%20Band')).toEqual({
      album: { provider: 'library', catalogId: page('album', 'al-1'), name: 'Far Album', artistName: 'Remote Band' },
    })
    expect((await call('/music/catalog/songs/album?title=Nothing&artist=Remote%20Band')).status).toBe(404)
  })
})

describe('searching a linked add-on', () => {
  it('adds to what the own library has, and names the best match when that is nothing', async () => {
    const { read } = await setup()
    const far = await read('/music/search/all?q=far')
    expect(far.songs.map((found: { title: string }) => found.title)).toEqual(['Far Song', 'Far Song (Live)'])
    expect(far.artists).toEqual([{ catalogId: page('artist', 'UC1'), name: 'Remote Band', provider: 'library', artworkUrl: REMOTE_BAND.artworkUrl }])
    expect(far.playlists.map((found: { title: string }) => found.title)).toEqual(['Quiet', 'Slow', 'Far Talk'])
    expect(far.top).toEqual({ kind: 'artist', item: far.artists[0] })

    const own = await read('/music/search/all?q=undertow')
    expect(own.songs.map((found: { title: string }) => found.title)).toEqual(['Undertow', 'Far Song', 'Far Song (Live)'])
    expect(own.top).toBeUndefined()
    expect((await read('/music/search?q=undertow')).results).toEqual(own.songs)
  })
})

describe("playing a linked add-on's songs", () => {
  it('goes through this server, with a link that opens nothing else', async () => {
    const { s, call, read, askedPaths } = await setup()
    const { result } = await read('/music/resolve', { url: SONG })
    expect(result).toMatchObject({ id: linkedSongId(SONG), sourceUrl: SONG, streamUrl: expect.stringMatching(/^http:\/\/lms\.test\/v1\/stream\/l-/) })
    expect(result.streamUrl).not.toContain(KEY)
    expect(askedPaths()).toContain('/v1/prepare/yt-abc')

    const link = new URL(result.streamUrl)
    const played = await s.request(link.pathname + link.search)
    expect([played.status, played.headers.get('content-type'), await played.text()]).toEqual([200, 'audio/flac', 'song'])
    expect((await call(`/music/stream?url=${encodeURIComponent(result.streamUrl)}`)).status).toBe(200)

    const other = `l-${Buffer.from(songAddress('songbird', 'yt-other')).toString('base64url')}`
    expect((await s.request(`/v1/stream/${other}${link.search}`)).status).toBe(403)
    expect((await call('/music/resolve', { url: 'https://elsewhere.test/song' })).status).toBe(404)

    await call('/auth/logout', {})
    expect((await s.request(link.pathname + link.search)).status).toBe(403)
  })

  it('does not get a live station ready ahead of time', async () => {
    const { read, askedPaths } = await setup()
    expect((await read('/music/resolve', { url: STATION })).result.sourceUrl).toBe(STATION)
    expect(askedPaths().filter((p) => p.startsWith('/v1/prepare'))).toEqual([])
  })

  it('shows their pictures to signed-in people only, and nothing but pictures', async () => {
    const { s, call } = await setup()
    const picture = `/music/artwork?url=${encodeURIComponent('https://covers.test/far.jpg')}`
    expect((await s.request(`/v1${picture}`)).status).toBe(401)
    const shown = await call(picture)
    expect([shown.status, shown.headers.get('content-type')]).toEqual([200, 'image/jpeg'])
    expect(new Uint8Array(await shown.arrayBuffer())).toEqual(PICTURE)
    for (const address of ['https://covers.test/page.html', 'http://covers.test/far.jpg', 'file:///etc/passwd', '']) {
      expect((await call(`/music/artwork?url=${encodeURIComponent(address)}`)).ok).toBe(false)
    }
  })

  it('goes on with songs that fit, for linked songs and for the own ones', async () => {
    const { read, asked } = await setup()
    const next = await read(`/music/related?sourceUrl=${encodeURIComponent(SONG)}`)
    expect(next.results).toMatchObject([{ title: 'Next Song' }])

    const [own] = (await read('/music/library')).tracks as Array<{ title: string; sourceUrl: string }>
    const titles = (await read(`/music/related?sourceUrl=${encodeURIComponent(own!.sourceUrl)}`)).results.map((found: { title: string }) => found.title)
    expect(titles.sort()).toEqual(['Next Song', own!.title === 'Opening' ? 'Undertow' : 'Opening'])
    expect(asked.at(-1)!.body).toMatchObject({ title: own!.title, artists: ['Harbour Lights'] })
  })

  it('finds lyrics, also for own songs that have none', async () => {
    const { read } = await setup()
    const lyrics = { found: true, plain: 'One\nTwo' }
    expect(await read(`/music/lyrics?sourceUrl=${encodeURIComponent(SONG)}&title=Far%20Song&artist=Remote%20Band`)).toMatchObject(lyrics)
    expect(await read('/music/lyrics?title=Opening&artist=Harbour%20Lights')).toMatchObject(lyrics)
    expect(await read('/music/lyrics')).toMatchObject({ found: false })
  })

  it('reads a playlist from its address, when an add-on can', async () => {
    const { s, read, change } = await setup()
    expect((await (await s.request('/v1/server')).json()).features).toContain('import')
    expect(await read('/music/import', { url: 'https://music.example/playlist/1' })).toMatchObject({ title: 'Mine', results: [{ title: 'Far Song', id: linkedSongId(SONG) }] })
    await change({ enabled: false })
    expect((await (await s.request('/v1/server')).json()).features).not.toContain('import')
  })
})

describe("keeping a linked add-on's songs", () => {
  const sent = { id: 'any', title: 'Far Song', artist: 'Remote Band', album: 'Far Album', sourceUrl: SONG, durationSec: 214, albumCatalogId: page('album', 'al-1') }
  const kept = { id: linkedSongId(SONG), title: 'Far Song', artist: 'Remote Band', album: 'Far Album', sourceUrl: SONG, durationSec: 214, albumCatalogId: page('album', 'al-1') }

  it('remembers likes, plays and playlists with what each song is called', async () => {
    const { call, read, change } = await setup()
    expect((await call('/music/liked', { track: sent })).status).toBe(200)
    await call('/music/history/batch', { events: [{ eventId: 'event-1', track: sent, playedAt: new Date().toISOString() }] })
    const { playlist } = await read('/music/playlists', { name: 'Mixed', tracks: [sent] })
    expect(playlist.tracks).toMatchObject([kept])

    const library = await read('/music/library')
    expect(library.liked).toMatchObject([kept])
    expect(library.history).toMatchObject([kept])
    expect(library.playlists[0].tracks).toMatchObject([kept])
    expect(library.tracks).toHaveLength(2)

    // While the add-on is off its songs can't play, so they stay out until it is back.
    await change({ enabled: false })
    expect(await read('/music/library')).toMatchObject({ liked: [], history: [], playlists: [{ tracks: [] }] })
    await change({ enabled: true })
    expect((await read('/music/library')).liked).toMatchObject([kept])
  })

  it('forgets what a song is called once nothing holds it any more', async () => {
    const { s, call, read } = await setup()
    const names = () => s.deps.db.select().from(lmpLinkedSongs).all().length
    await call('/music/liked', { track: sent })
    const { playlist } = await read('/music/playlists', { name: 'Mixed', tracks: [sent] })
    await call(`/music/liked?id=${kept.id}`, undefined, 'DELETE')
    expect(names()).toBe(1)
    await call(`/music/playlists/${playlist.id}`, undefined, 'DELETE')
    expect(names()).toBe(0)
  })

  it('takes no song that no linked service can play', async () => {
    const { call } = await setup()
    for (const sourceUrl of [songAddress('unknown', 'yt-abc'), 'https://elsewhere.test/song']) {
      expect((await call('/music/liked', { track: { ...sent, sourceUrl } })).status).toBe(404)
    }
  })
})

describe('addresses and ids', () => {
  it('survive the way there and back, and take nothing else', () => {
    expect(parseSongAddress(SONG)).toEqual({ addonId: 'songbird', songId: 'yt-abc', isStation: false })
    expect(parseSongAddress(STATION)).toEqual({ addonId: 'songbird', songId: 'st-1', isStation: true })
    expect(broadcastAddress('not a host', 'episodes', 'ep')).toBeNull()
    for (const address of ['https://addon.invalid/songbird/../admin', 'https://songbird.addon.invalid/stations/%2e%2e%2fadmin', 'https://songbird.addon.invalid/stations/%', `${SONG}?key=1`]) {
      expect(parseSongAddress(address)).toBeNull()
    }

    expect(parsePageId(page('mood', 'chill'))).toEqual({ addonId: 'songbird', kind: 'mood', id: 'chill' })
    for (const id of [undefined, '', 'x!songbird!song!1', 'x!songbird!album!../admin', 'aB3dE5gH7jK9mN1p']) expect(parsePageId(id)).toBeNull()
  })
})

describe('RefreshingCache', () => {
  const options = { freshMs: 1000, waitMs: 20, maxEntries: 2 }

  it('gives an old answer while it fetches a new one, and keeps it when that fails', async () => {
    let time = 0
    let answer: string | null = 'first'
    const cache = new RefreshingCache<string>(options, () => time)
    const get = () => cache.get('key', async () => answer)
    expect(await get()).toBe('first')

    answer = 'second'
    expect(await get()).toBe('first')
    time = 1000
    expect(await get()).toBe('first')
    await Promise.resolve()
    expect(await get()).toBe('second')

    answer = null
    time = 2000
    await get()
    expect(await get()).toBe('second')
  })

  it('does not wait long, asks once at a time, and leaves a failing source alone for a while', async () => {
    let time = 0
    let loads = 0
    let finish: (value: string | null) => void = () => {}
    const cache = new RefreshingCache<string>(options, () => time)
    const get = () => cache.get('slow', () => {
      loads++
      return new Promise((resolve) => (finish = resolve))
    })
    expect(await Promise.all([get(), get()])).toEqual([null, null])
    expect(loads).toBe(1)

    finish(null)
    await new Promise((resolve) => setImmediate(resolve))
    expect(await get()).toBeNull()
    expect(loads).toBe(1)
    time = 60_000
    const late = get()
    finish('here')
    expect(await late).toBe('here')
    expect(loads).toBe(2)
  })
})
