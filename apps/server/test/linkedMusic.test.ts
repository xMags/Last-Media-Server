import { describe, expect, it, vi } from 'vitest'
import { artistPictures, lmpLinkedSongs } from '../src/db/schema.js'
import { broadcastAddress, linkedSongId, parsePageId, parseSongAddress, songAddress } from '../src/links/musicAddress.js'
import { RefreshingCache } from '../src/links/refreshingCache.js'
import { isSameName, songName } from '../src/links/songNames.js'
import { ArtistPictures } from '../src/lmp/artistPictures.js'
import { type Answer, FAR_ALBUM, FAR_SONG, KEY, LISTS, MANIFEST, PICTURE, REMOTE_BAND, SONG, STATION, type Shelf, page, setup, song } from './songbird.js'

/** The music of a linked music add-on for people signed in to this server with Last Music Player: links/linkedMusic.ts. */

describe("a linked add-on's Home rows", () => {
  it('come after the rows of the own library, and open in full', async () => {
    const { read } = await setup()
    const { shelves } = (await read('/music/catalog/discovery')) as { shelves: Shelf[] }
    expect(shelves.map((shelf) => [shelf.title, shelf.resourceType])).toEqual([
      ['Albums', 'album'],
      ['Artists', 'artist'],
      ['Top songs', 'song'],
      ['Around the world', 'playlist'],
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

  it('say what they are about, so the Player keeps its own look', async () => {
    const genres = Array.from({ length: 30 }, (_, n) => ({ id: `genre-${n}`, title: `Genre ${n}` }))
    const charts = genres.map(({ id, title }) => ({ id: `chart-${id}`, title }))
    const { read, s, call } = await setup({
      '/v1/home': () =>
        Response.json({
          rows: [
            { id: 'fresh', category: 'new-songs', title: 'Fresh', country: 'nowhere', songs: [FAR_SONG] },
            { id: 'hits', category: 'biggest-hits', title: 'Hits', playlists: charts.slice(0, 1) },
            { id: 'top', category: 'top-songs', title: 'LOUD NAME', country: 'IN', songs: [FAR_SONG] },
            { id: 'charts', category: 'genre-charts', title: 'Charts', playlists: charts },
            { id: 'lands', category: 'countries', title: 'Lands', countries: ['IN'] },
            { id: 'odd', category: 'for-you', title: 'Not for them to say', songs: [FAR_SONG] },
            { id: 'plain', title: 'Our favourites', songs: [FAR_SONG] },
          ],
        }),
      '/v1/moods': () => Response.json({ moods: [], genres, decades: [] }),
    })
    const discovery = async () => ((await read('/music/catalog/discovery')) as { shelves: Shelf[] }).shelves
    const shelves = await discovery()
    expect(shelves.map((shelf) => [shelf.title, shelf.category])).toEqual([
      ['Albums', undefined],
      ['Artists', undefined],
      ['Fresh', 'new-songs'],
      ['Hits', 'biggest-hits'],
      ['LOUD NAME', 'top-songs'],
      ['Charts', 'genre-charts'],
      ['Lands', 'countries'],
      ['Not for them to say', 'other'],
      ['Our favourites', 'other'],
      ['Genres', 'genres'],
      ['Podcasts', 'podcasts'],
      ['Live radio', 'stations'],
    ])
    // All tiles come at once: their page is made from what Home got.
    expect(shelves.find((shelf) => shelf.category === 'genres')!.items).toHaveLength(genres.length)
    expect(shelves.find((shelf) => shelf.category === 'genre-charts')!.items).toHaveLength(charts.length)
    expect(shelves.filter((shelf) => shelf.country).map((shelf) => [shelf.category, shelf.country])).toEqual([['top-songs', 'IN']])
    expect(shelves.find((shelf) => shelf.category === 'countries')!.items).toMatchObject([{ title: 'India', countryCode: 'IN' }])

    const { tracks } = await read('/music/library')
    await call('/music/history/batch', { events: [{ eventId: 'event-1', track: tracks[0], playedAt: s.deps.now().getTime() }] })
    const chosen = (await discovery()).filter((shelf) => shelf.id.startsWith('personal-'))
    expect(chosen.length).toBeGreaterThan(0)
    expect(new Set(chosen.map((shelf) => shelf.category))).toEqual(new Set(['for-you']))
  })

  it('have the only row of artists, when they have one', async () => {
    const { read } = await setup({
      '/v1/home': () => Response.json({ rows: [{ id: 'artists', category: 'popular-artists', title: 'Popular artists', artists: [REMOTE_BAND] }] }),
    })
    const { shelves } = (await read('/music/catalog/discovery')) as { shelves: Shelf[] }
    expect(shelves.filter((shelf) => shelf.resourceType === 'artist').map((shelf) => shelf.title)).toEqual(['Popular artists'])
    expect(await read('/music/catalog/shelves/artists')).toMatchObject({ items: [{ title: 'Harbour Lights' }] })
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

  it('open a mood as its playlists, for a Player that can show them', async () => {
    const { read, call } = await setup()
    const { shelves } = (await read('/music/catalog/discovery')) as { shelves: Shelf[] }
    const [tile] = shelves.find((shelf) => shelf.category === 'moods')!.items
    expect(tile).toMatchObject({ title: 'Chill', opens: 'playlists' })

    const mood = await read(`/music/catalog/moods/${encodeURIComponent(String(tile!.catalogId))}`)
    expect(mood).toMatchObject({ title: 'Chill', playlists: [{ title: 'Quiet', catalogId: page('playlist', 'pl-1') }, { title: 'Slow' }] })
    expect((await call(`/music/catalog/moods/${encodeURIComponent(page('mood', 'gone'))}`)).status).toBe(404)
  })

  it("open a country as its top songs, whatever the owner's country is", async () => {
    const { read, call, askedPaths } = await setup()
    const { shelves } = (await read('/music/catalog/discovery')) as { shelves: Shelf[] }
    const countries = shelves.find((shelf) => shelf.title === 'Around the world')!.items
    expect(countries).toMatchObject([{ title: 'Brazil' }, { title: 'India', catalogId: page('country', 'IN') }])

    const india = await read(`/music/catalog/playlists/${encodeURIComponent(page('country', 'IN'))}`)
    expect(india).toMatchObject({ playlist: { title: 'India', trackCount: 1 }, tracks: [{ title: 'Far Song' }] })
    expect(askedPaths()).toContain('/v1/home?country=IN')
    expect((await call(`/music/catalog/playlists/${encodeURIComponent(page('country', 'India'))}`)).status).toBe(404)
  })

  it('open a country as its top songs even when other songs come first', async () => {
    const { read } = await setup({
      '/v1/home': () =>
        Response.json({
          rows: [
            { id: 'fresh', category: 'new-songs', title: 'Fresh', songs: [song('new-1', 'Brand New')] },
            { id: 'top', category: 'top-songs', title: 'Top', songs: [FAR_SONG] },
          ],
        }),
    })
    const india = await read(`/music/catalog/playlists/${encodeURIComponent(page('country', 'IN'))}`)
    expect(india.tracks.map((track: { title: string }) => track.title)).toEqual(['Far Song'])
  })

  it("lead to a song's album", async () => {
    const { read, call } = await setup()
    expect(await read('/music/catalog/songs/album?title=far%20song&artist=Remote%20Band')).toEqual({
      album: { provider: 'library', catalogId: page('album', 'al-1'), name: 'Far Album', artistName: 'Remote Band' },
    })
    expect((await call('/music/catalog/songs/album?title=Nothing&artist=Remote%20Band')).status).toBe(404)
  })
})

describe("an own artist whom a linked add-on knows too", () => {
  const LIGHTS = { id: 'UC9', name: 'Harbour Lights', artworkUrl: 'https://covers.test/lights.jpg' }
  const ownAlbum = { id: 'al-7', title: 'Tidal', artists: ['Harbour Lights'], kind: 'album' }
  const otherAlbum = { ...ownAlbum, id: 'al-8', title: 'Lowlands' }
  const answers: Record<string, Answer> = {
    '/v1/search': () => Response.json({ songs: [], artists: [REMOTE_BAND, LIGHTS] }),
    '/v1/artists/UC9': () =>
      Response.json({
        ...LIGHTS,
        description: 'From the coast.',
        songs: [{ ...song('yt-1', 'UNDERTOW'), artists: ['Harbour Lights'] }, { ...song('yt-2', 'Ebb'), artists: ['Harbour Lights'] }],
        albums: [ownAlbum, otherAlbum],
        videos: [song('yt-3', 'Live at the pier')],
        playlists: LISTS,
        similarArtists: [REMOTE_BAND],
      }),
  }
  const ownArtist = async (read: Awaited<ReturnType<typeof setup>>['read']) =>
    ((await read('/music/catalog/discovery')) as { shelves: Shelf[] }).shelves.find((shelf) => shelf.id === 'artists')!.items[0]!

  it('has one page with the music of both, and people like them', async () => {
    const { read } = await setup(answers)
    const names = (list: Array<{ title?: string; name?: string }>) => list.map((item) => item.title ?? item.name)

    const byName = await read('/music/catalog/artists/detail?name=harbour%20lights')
    expect(byName.artist).toMatchObject({ name: 'Harbour Lights', artworkUrl: LIGHTS.artworkUrl, biography: 'From the coast.', genreNames: ['Ambient'] })
    expect(names(byName.topSongs).sort()).toEqual(['Ebb', 'Opening', 'Undertow'])
    expect(names(byName.releases)).toEqual(['Tidal', 'Lowlands'])
    expect(byName.releases[0].catalogId).not.toBe(page('album', 'al-7'))
    expect(names(byName.videos)).toEqual(['Live at the pier'])
    expect(names(byName.playlists)).toEqual(['Quiet', 'Slow'])
    expect(byName.relatedArtists).toMatchObject([{ name: 'Remote Band', catalogId: page('artist', 'UC1') }])

    const { catalogId } = await ownArtist(read)
    const byId = await read(`/music/catalog/artists/${catalogId}`)
    expect(byId.artist).toMatchObject({ title: 'Harbour Lights', artworkUrl: LIGHTS.artworkUrl, description: 'From the coast.' })
    expect(names(byId.albums)).toEqual(['Tidal', 'Lowlands'])
    expect(names(byId.similarArtists)).toEqual(['Remote Band'])
    expect(names((await read(`/music/catalog/artists/${catalogId}/view/full-albums`)).items)).toEqual(['Tidal', 'Lowlands'])
  })

  it('gets a photo on Home once it is known, looked up only once', async () => {
    const { s, read, askedPaths } = await setup(answers)
    expect((await ownArtist(read)).artworkUrl).toBeUndefined()
    await vi.waitFor(async () => expect((await ownArtist(read)).artworkUrl).toBe(LIGHTS.artworkUrl))
    expect(s.deps.db.select().from(artistPictures).all()).toMatchObject([{ nameKey: 'harbourlights', url: LIGHTS.artworkUrl }])
    expect(askedPaths().filter((p) => p.startsWith('/v1/search'))).toHaveLength(1)
  })

  it('is not looked up at an add-on that cannot be searched, which says nothing about them', async () => {
    const { s, read, askedPaths } = await setup({ [`/${KEY}/manifest.json`]: () => Response.json({ ...MANIFEST, capabilities: ['lyrics'] }) })
    await ownArtist(read)
    const pictures = new ArtistPictures(s.deps.db, s.deps.linkedMusic, () => new Date(), 0)
    pictures.photoOf('Harbour Lights')
    await new Promise((resolve) => setTimeout(resolve, 50))
    expect(askedPaths()).toEqual([`/${KEY}/manifest.json`])
    expect(s.deps.db.select().from(artistPictures).all()).toEqual([])
  })

  it('is not looked up again for a while when the add-on has no answer', async () => {
    let time = Date.now()
    const { s, askedPaths, answers: current } = await setup({ '/v1/search': () => new Response('busy', { status: 503 }) })
    const pictures = new ArtistPictures(s.deps.db, s.deps.linkedMusic, () => new Date(time), 0)
    const lookups = () => askedPaths().filter((p) => p.startsWith('/v1/search')).length
    const settled = () => new Promise((resolve) => setTimeout(resolve, 50))

    pictures.photoOf('Harbour Lights')
    pictures.photoOf('Remote Band')
    await settled()
    pictures.photoOf('Remote Band')
    await settled()
    expect(lookups()).toBe(1)
    expect(s.deps.db.select().from(artistPictures).all()).toEqual([])

    current['/v1/search'] = answers['/v1/search']!
    time += 16 * 60_000
    pictures.photoOf('Remote Band')
    pictures.photoOf('Nobody At All')
    await vi.waitFor(() => expect(s.deps.db.select().from(artistPictures).all()).toHaveLength(2))
    expect(pictures.photoOf('Remote Band')).toBe(REMOTE_BAND.artworkUrl)
    expect(pictures.photoOf('Nobody At All')).toBeUndefined()
  })

  it('is listed once in a search', async () => {
    const { read } = await setup(answers)
    const { artists } = await read('/music/search/all?q=harbour')
    expect(artists.map((artist: { name: string }) => artist.name)).toEqual(['Harbour Lights', 'Remote Band'])
  })

  it('keeps the page of the own library when the add-on fails', async () => {
    const { read } = await setup({ '/v1/search': () => new Response('oops', { status: 500 }) })
    const found = await read('/music/catalog/artists/detail?name=harbour%20lights')
    expect(found).toMatchObject({ artist: { name: 'Harbour Lights' }, releases: [{ name: 'Tidal' }], relatedArtists: [] })
  })
})

describe("a linked add-on's podcasts, stations and skips", () => {
  const features = async (s: Awaited<ReturnType<typeof setup>>['s']) => (await (await s.request('/v1/server')).json()).features as string[]

  it('are named to the Player while the add-on is on', async () => {
    const { s, change } = await setup()
    expect(await features(s)).toEqual(expect.arrayContaining(['countries', 'search-groups', 'podcasts', 'stations']))
    expect(await features(s)).not.toContain('skips')
    await change({ enabled: false })
    expect(await features(s)).toEqual(['catalog', 'search', 'lyrics', 'related'])
  })

  it("are those of the listener's country, or of the owner's when the Player names none", async () => {
    const { s, cookie, read, askedPaths } = await setup()
    await s.request('/api/settings', { method: 'PATCH', body: { musicCountry: 'IN' }, cookie })

    expect(await read('/music/podcasts?country=br')).toMatchObject({ podcasts: [{ title: 'Far Talk', catalogId: page('podcast', 'pod-1') }] })
    expect(await read('/music/stations?country=world')).toMatchObject({ stations: [{ title: 'Far FM', sourceUrl: STATION }] })
    await read('/music/podcasts?country=nowhere')
    await read('/music/stations?q=far%20fm')
    await read('/music/catalog/discovery?country=br')
    await read('/music/search/all?q=far&country=br')
    expect(askedPaths()).toEqual(
      expect.arrayContaining(['/v1/podcasts?country=BR', '/v1/stations', '/v1/podcasts?country=IN', '/v1/stations?q=far+fm', '/v1/home?country=BR', '/v1/search?q=far&country=BR']),
    )
  })

  it('need a signed-in person', async () => {
    const { s } = await setup()
    for (const p of ['/music/podcasts', '/music/stations', '/music/skips', `/music/catalog/moods/${encodeURIComponent(page('mood', 'chill'))}`]) {
      expect((await s.request(`/v1${p}`)).status).toBe(401)
    }
  })

  it('tell what to pass over in a song, when the add-on can', async () => {
    const manifest = { ...MANIFEST, capabilities: [...MANIFEST.capabilities, 'skips'] }
    const { s, read } = await setup({
      [`/${KEY}/manifest.json`]: () => Response.json(manifest),
      '/v1/skips/yt-abc': () => Response.json({ skips: [{ startMs: 0, endMs: 21800 }, { startMs: 5, endMs: 5 }, 'odd'] }),
    })
    expect(await features(s)).toContain('skips')
    expect(await read(`/music/skips?sourceUrl=${encodeURIComponent(SONG)}`)).toEqual({ skips: [{ startMs: 0, endMs: 21800 }] })
    expect(await read('/music/skips?sourceUrl=https%3A%2F%2Felsewhere.test%2Fsong')).toEqual({ skips: [] })
  })
})

describe('searching a linked add-on', () => {
  it('adds to what the own library has, and names the best match', async () => {
    const { read } = await setup()
    const far = await read('/music/search/all?q=far')
    expect(far.songs.map((found: { title: string }) => found.title)).toEqual(['Far Song', 'Far Song (Live)'])
    expect(far.artists).toEqual([{ catalogId: page('artist', 'UC1'), name: 'Remote Band', provider: 'library', artworkUrl: REMOTE_BAND.artworkUrl }])
    expect(far.playlists.map((found: { title: string }) => found.title)).toEqual(['Quiet', 'Slow', 'Far Talk'])
    expect(far.top).toEqual({ kind: 'artist', item: far.artists[0] })

    const own = await read('/music/search/all?q=undertow')
    expect(own.songs.map((found: { title: string }) => found.title)).toEqual(['Undertow', 'Far Song', 'Far Song (Live)'])
    expect(own.top).toEqual({ kind: 'song', item: own.songs[0] })
    expect((await read('/music/search?q=undertow')).results).toEqual(own.songs)
  })

  it('lists a song of this server once, but another recording of it as well', async () => {
    const undertow = { ...song('yt-own', 'UNDERTOW'), artists: ['Harbour Lights', 'A Guest'], durationMs: undefined }
    const { read } = await setup({ '/v1/search': () => Response.json({ songs: [undertow, { ...undertow, id: 'yt-long', durationMs: 900_000 }, FAR_SONG] }) })
    for (const { songs } of [await read('/music/search/all?q=undertow'), { songs: (await read('/music/search?q=undertow')).results }]) {
      expect(songs.map((found: { title: string }) => found.title)).toEqual(['Undertow', 'UNDERTOW', 'Far Song'])
      expect(songs[1].durationSec).toBe(900)
    }
  })

  it('names the first song when a video or nothing at all matches best', async () => {
    const lists = { songs: [FAR_SONG], videos: [song('yt-live', 'Far Song (Live)')], albums: [FAR_ALBUM], artists: [REMOTE_BAND], playlists: LISTS, podcasts: [] }
    for (const top of ['videos', undefined]) {
      const { read } = await setup({ '/v1/search': () => Response.json({ ...lists, top }) })
      const found = await read('/music/search/all?q=far&apart=videos')
      expect(found.top).toEqual({ kind: 'song', item: found.songs[0] })
      expect(found.top.item.title).toBe('Far Song')
    }
  })

  it('names own music of exactly that name first, and an own artist instead of the linked one', async () => {
    const harbour = { ...REMOTE_BAND, name: 'HARBOUR LIGHTS' }
    const { read } = await setup({ '/v1/search': () => Response.json({ top: 'artists', songs: [FAR_SONG], artists: [harbour] }) })
    expect((await read('/music/search/all?q=tidal')).top).toMatchObject({ kind: 'album', item: { name: 'Tidal' } })
    const found = await read('/music/search/all?q=harbour')
    expect(found.top).toEqual({ kind: 'artist', item: found.artists[0] })
    expect(found.top.item.name).toBe('Harbour Lights')
  })

  it('lists videos, podcasts and stations by themselves for a Player that asks', async () => {
    const { read } = await setup()
    const found = await read('/music/search/all?q=far&apart=videos,podcasts,stations')
    const titles = (list: Array<{ title: string }>) => list.map((item) => item.title)
    expect(titles(found.songs)).toEqual(['Far Song'])
    expect(titles(found.videos)).toEqual(['Far Song (Live)'])
    expect(titles(found.playlists)).toEqual(['Quiet', 'Slow'])
    expect(titles(found.podcasts)).toEqual(['Far Talk'])
    expect(found.stations).toMatchObject([{ title: 'Far FM', sourceUrl: STATION }])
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

  it('says what a live station plays, or else where it is from', async () => {
    const stations = [
      { id: 'a', name: 'Tagged', tags: ['jazz', 'soul', 'talk'], country: 'BR' },
      { id: 'b', name: 'Placed', tags: [], country: 'br' },
      { id: 'c', name: 'Unknown', country: 'nowhere' },
    ]
    const { read } = await setup({ '/v1/stations': () => Response.json({ stations }) })
    const lines = (await read('/music/stations')).stations.map((station: { artist: string }) => station.artist)
    expect(lines).toEqual(['jazz, soul', 'Brazil', 'Unknown'])
  })

  it("passes on all of a country's stations, with their languages and tags", async () => {
    const stations = Array.from({ length: 401 }, (_, number) => ({ id: `st-${number}`, name: `Station ${number}`, languages: ['tamil'], tags: ['pop', 'hits', 'news'] }))
    const { read } = await setup({ '/v1/stations': () => Response.json({ stations }) })
    const answer = await read('/music/stations')
    expect(answer.stations).toHaveLength(400)
    expect(answer.stations[0]).toMatchObject({ title: 'Station 0', languages: ['tamil'], tags: ['pop', 'hits', 'news'] })
    const found = await read('/music/search/all?q=station&apart=stations')
    expect(found.stations[0]).toMatchObject({ languages: ['tamil'] })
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

  it("remembers live stations the Player plays by itself, but doesn't look for them", async () => {
    const { s, call, read, change } = await setup()
    const sourceUrl = broadcastAddress('radiometa', 'stations', '960cf833-0601-11e8-ae97-52543be04c81')!
    const station = { id: 'radiometa-960cf833', title: 'Example FM', artist: 'Jazz', artworkUrl: 'https://covers.test/fm.png', sourceUrl }
    await change({ enabled: false })
    expect((await call('/music/liked', { track: station })).status).toBe(200)
    await call('/music/history/batch', { events: [{ eventId: 'event-1', track: station, playedAt: new Date().toISOString() }] })

    const kept = { id: linkedSongId(sourceUrl), title: 'Example FM', artist: 'Jazz', artworkUrl: 'https://covers.test/fm.png', sourceUrl }
    expect(await read('/music/library')).toMatchObject({ liked: [kept], history: [kept] })
    expect(s.deps.links.mayHave(sourceUrl)).toBe(false)
    expect((await call('/music/resolve', { url: sourceUrl })).status).not.toBe(200)
  })

  it('takes no song that no linked service can play', async () => {
    const { call } = await setup()
    for (const sourceUrl of [songAddress('unknown', 'yt-abc'), songAddress('radiometa', 'yt-abc'), 'https://elsewhere.test/song']) {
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

describe('names', () => {
  it('are the same however a service writes them', () => {
    expect(isSameName('A.R. Rahman', 'A. R. Rahman')).toBe(true)
    expect(isSameName('Björk', 'BJORK')).toBe(true)
    expect(songName('Far Song', 'Remote Band')).toBe(songName('Far Song ', 'Remote Band, Other Band'))
    // Vowel signs are marks too, and tell words apart; and a name may be all punctuation.
    expect(isSameName('की', 'का')).toBe(false)
    expect(isSameName('!!!', '???')).toBe(false)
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

  it('takes an answer for another version as old', async () => {
    const cache = new RefreshingCache<string>(options, () => 0)
    const get = (version: string) => cache.get('key', async () => version, version)
    expect(await get('one')).toBe('one')
    expect(await get('two')).toBe('one')
    await Promise.resolve()
    expect(await get('two')).toBe('two')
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
