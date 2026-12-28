import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { mediaFiles, titles } from '../src/db/schema.js'
import { type MetaDetail, type MetadataProvider, MetadataUnavailable } from '../src/metadata/provider.js'
import { setupDesktop } from './desktop.fixtures.js'
import { writeFile } from './fixtures.js'
import { makeServer } from './helpers.js'

/** Clips and recordings, which no catalogue knows. */

type Named = { id: string; name: string }

const names = (items: Named[]) => items.map((item) => item.name).sort()

const DAY_MS = 24 * 60 * 60 * 1000

const known = (type: 'movie' | 'show', imdbId: string, name: string, year: number): MetaDetail => ({
  imdbId, type, name, year, poster: null, overview: null, background: null, genres: [], releaseInfo: null, episodes: [],
})

/** Libraries with these files, and a catalogue that can change while the server runs. */
async function setupMixed(files: string[], catalogue: MetaDetail[]) {
  const state = { catalogue, isDown: false, now: new Date('2026-06-01T12:00:00.000Z') }
  const ask = () => {
    if (state.isDown) throw new MetadataUnavailable('down')
    return state.catalogue
  }
  const metadata: MetadataProvider = {
    search: async (type, q) => ask().filter((m) => m.type === type && m.name.toLowerCase() === q.toLowerCase()),
    get: async (type, id) => ask().find((m) => m.type === type && m.imdbId === id) ?? null,
  }
  const s = makeServer({ metadata, now: () => state.now })
  const root = s.deps.env.mediaRoot
  for (const file of ['films/.keep', 'tv/.keep', ...files]) writeFile(root, file, 1000)
  const cookie = await s.claim()
  for (const [name, kind, folder] of [['Films', 'movies', 'films'], ['Shows', 'shows', 'tv']]) {
    await s.request('/api/libraries', { body: { name, kind, folders: [folder] }, cookie })
  }
  await s.deps.scanner.whenIdle()

  const ask200 = async (address: string) => (await s.request(address, { cookie })).json()
  return {
    s,
    root,
    state,
    library: () => ask200('/api/library'),
    page: (id: string) => ask200(`/api/library/films/${id}`),
    waiting: async () => (await ask200('/api/attention')).map((file: { path: string }) => path.basename(file.path)),
    scan: async () => {
      for (const { id } of await ask200('/api/libraries')) await s.request(`/api/libraries/${id}/scan`, { method: 'POST', body: {}, cookie })
      await s.deps.scanner.whenIdle()
    },
    match: async (fileId: string, body: object) => (await s.request(`/api/attention/${fileId}/match`, { body, cookie })).status,
  }
}

describe('files that are no known film or show', () => {
  const HARBOUR = known('movie', 'tt1000001', 'The Long Harbour', 2019)
  const NORTHBOUND = known('show', 'tt1000002', 'Northbound', 2021)

  it('become videos, each by the name of its file', async () => {
    const files = ['films/The Long Harbour (2019).mkv', 'films/Holiday 2023 beach.mp4', 'films/Holiday 2023 dinner.mp4', 'films/a/IMG_0001.mp4', 'films/b/IMG_0001.mp4']
    const { library, waiting } = await setupMixed(files, [HARBOUR])
    const { films, videos } = await library()
    expect(names(films)).toEqual(['The Long Harbour'])
    expect(names(videos)).toEqual(['Holiday 2023 beach', 'Holiday 2023 dinner', 'IMG_0001', 'IMG_0001'])
    expect(await waiting()).toEqual([])
  })

  it('stay with a show when they are numbered or the show is known', async () => {
    const files = ['tv/Northbound/Northbound.S01E01.mkv', 'tv/Northbound/a talk.mkv', 'tv/Paper Boats/Paper Boats.S01E02.mkv', 'tv/Paper Boats/the harbour.mkv', 'tv/loose clip.mp4']
    const { library, waiting } = await setupMixed(files, [NORTHBOUND])
    const { shows, videos } = await library()
    expect(names(shows)).toEqual(['Northbound', 'Paper Boats'])
    expect(names(videos)).toEqual(['loose clip', 'the harbour'])
    expect((await waiting()).sort()).toEqual(['Paper Boats.S01E02.mkv', 'a talk.mkv'])
  })

  it('wait for the catalogue while it is away', async () => {
    const { library, scan, state, root } = await setupMixed([], [HARBOUR])
    writeFile(root, 'films/clip.mp4', 1000)
    state.isDown = true
    await scan()
    expect([names((await library()).films), (await library()).videos]).toEqual([['clip'], []])

    state.isDown = false
    await scan()
    expect([(await library()).films, names((await library()).videos)]).toEqual([[], ['clip']])
  })

  it('keep their ids and what the owner chose through later scans', async () => {
    const { library, scan, s } = await setupMixed(['films/clip.mp4'], [])
    const [before] = (await library()).videos
    s.deps.db.update(mediaFiles).set({ mtimeMs: 1 }).run()
    await scan()
    expect((await library()).videos).toEqual([before])
  })

  it('are looked for again a week later', async () => {
    const { library, scan, state, waiting } = await setupMixed(['films/The Long Harbour (2019).mkv'], [])
    const [video] = (await library()).videos
    state.catalogue = [HARBOUR]
    await scan()
    expect((await library()).films).toEqual([])

    state.now = new Date(state.now.getTime() + 8 * DAY_MS)
    await scan()
    const { films, videos } = await library()
    expect(films).toMatchObject([{ id: video.id, name: 'The Long Harbour' }])
    expect([videos, await waiting()]).toEqual([[], []])
  })

  it('can be given their title by the owner', async () => {
    const files = ['films/The Long Harbour (2019).mkv', 'films/harbour copy.mkv', 'films/other 2020 a.mkv', 'films/other 2020 b.mkv', 'tv/Northbound evening.mkv']
    const catalogue = [HARBOUR, NORTHBOUND, known('movie', 'tt1000003', 'Dusk', 2020), known('movie', 'tt1000004', 'Dawn', 2020)]
    const { s, library, page, match, scan } = await setupMixed(files, catalogue)
    const { videos } = await library()
    const fileOf = async (name: string) => (await page(videos.find((v: Named) => v.name === name).id)).files[0].id

    expect(await match(await fileOf('harbour copy'), { imdbId: 'tt1000001' })).toBe(204)
    expect(await match(await fileOf('other 2020 a'), { imdbId: 'tt1000003' })).toBe(204)
    expect(await match(await fileOf('other 2020 b'), { imdbId: 'tt1000004' })).toBe(204)
    expect(await match(await fileOf('Northbound evening'), { imdbId: 'tt1000002', season: 1, episode: 2 })).toBe(204)
    await scan()

    const after = await library()
    expect(names(after.films)).toEqual(['Dawn', 'Dusk', 'The Long Harbour'])
    expect(after.shows).toMatchObject([{ name: 'Northbound', episodes: { held: 1 } }])
    expect(after.videos).toEqual([])
    const harbour = after.films.find((f: Named) => f.name === 'The Long Harbour')
    expect((await page(harbour.id)).files).toHaveLength(2)
    expect(s.deps.db.select().from(titles).all()).toHaveLength(4)
  })

  it('say what to look for, to the owner', async () => {
    const files = ['films/The_Long.Harbour.2018.1080p.mkv', 'tv/Glass Coast/Season 2/evening.mkv']
    const { library, page } = await setupMixed(files, [])
    const { videos } = await library()
    const findAs = async (name: string) => (await page(videos.find((v: Named) => v.name === name).id)).findAs
    expect(await findAs('The_Long.Harbour.2018.1080p')).toEqual({ kind: 'film', name: 'The Long Harbour', season: null })
    expect(await findAs('evening')).toEqual({ kind: 'show', name: 'Glass Coast', season: 2 })
  })
})

describe('video libraries', () => {
  it('list every file by its own name, apart from the films', async () => {
    const { get, libraries } = await setupDesktop()
    const { films, videos } = await get('')
    expect(names(films)).toEqual(['The Long Harbour'])
    const video = videos.find((video: { libraryId: string }) => video.libraryId === libraries.videos)
    expect(video).toMatchObject({ name: 'Rain on the roof, part 2', year: null, genres: [] })
    expect(video.picture).toMatch(/\/frame-wide\.jpg\?v=/)

    const page = await get(`/films/${video.id}`)
    expect(page).toMatchObject({ name: 'Rain on the roof, part 2', playId: `lms:${video.id}`, findAs: null })
  })

  it('never ask the catalogue, and need no names from the owner', async () => {
    const asked: string[] = []
    const metadata: MetadataProvider = { search: async (_, q) => (asked.push(q), []), get: async () => null }
    const s = makeServer({ metadata })
    const root = s.deps.env.mediaRoot
    writeFile(root, 'clips/The Matrix (1999).mp4', 100)
    writeFile(root, 'clips/a/Clip.mp4', 100)
    writeFile(root, 'clips/b/Clip.mp4', 100)
    const cookie = await s.claim()
    await s.request('/api/libraries', { body: { name: 'Clips', kind: 'videos', folders: ['clips'] }, cookie })
    await s.deps.scanner.whenIdle()

    const { videos } = await (await s.request('/api/library', { cookie })).json()
    expect(names(videos)).toEqual(['Clip', 'Clip', 'The Matrix (1999)'])
    expect(asked).toEqual([])
    expect(await (await s.request('/api/attention', { cookie })).json()).toEqual([])
    const { totals } = await (await s.request('/api/overview', { cookie })).json()
    expect(totals).toMatchObject({ films: 0, videos: 3, attention: 0 })

    const [file] = s.deps.db.select().from(mediaFiles).all()
    const match = await s.request(`/api/attention/${file!.publicId}/match`, { body: { imdbId: 'tt1111111' }, cookie })
    expect(match.status).toBe(400)
  })

  it('are told apart among what is half watched', async () => {
    const { get, watch } = await setupDesktop()
    const { videos } = await get('')
    watch(`lms:${videos[0].id}`, { positionSec: 20 })
    watch('tt1000001', { positionSec: 600, minutesAgo: 5 })
    const watching: Array<{ name: string; kind: string; isVideo: boolean }> = await get('/watching')
    expect(watching.map((item) => [item.name, item.kind, item.isVideo])).toEqual([
      ['Garden party', 'film', true],
      ['The Long Harbour', 'film', false],
    ])
  })

  it('can be made from a library of films and back', async () => {
    const { s, cookie, get, libraries } = await setupDesktop()
    const change = async (id: string, kind: string) => {
      const res = await s.request(`/api/libraries/${id}`, { method: 'PATCH', body: { kind }, cookie })
      await s.deps.scanner.whenIdle()
      return res
    }
    const before = (await get('')).videos.find((video: Named) => video.name === 'Garden party')

    expect(await (await change(libraries.home, 'videos')).json()).toMatchObject({ kind: 'videos' })
    const library = await get('')
    expect(names(library.films)).toEqual(['The Long Harbour'])
    expect(names(library.videos)).toEqual(['Garden party', 'Rain on the roof, part 2'])
    // Changing what the library holds does not make its files new.
    expect(library.videos.find((video: Named) => video.name === 'Garden party').addedAt).toBe(before.addedAt)
    expect(await (await s.request('/api/attention', { cookie })).json()).toEqual([])

    await change(libraries.home, 'movies')
    expect(names((await get('')).videos)).toEqual(['Garden party', 'Rain on the roof, part 2'])
    expect((await change(libraries.home, 'music')).status).toBe(400)
    expect((await change(libraries.music, 'videos')).status).toBe(400)
  })

  it('are a catalogue of films for Halo', async () => {
    const { s, cookie } = await setupDesktop()
    const [{ id }] = await (await s.request('/api/users', { cookie })).json()
    const { key } = await (await s.request('/api/keys', { body: { userId: id, label: 'TV', app: 'halo' }, cookie })).json()
    const { catalogs } = await (await s.request(`/addon/${key}/manifest.json`)).json()
    const clips = catalogs.find((catalog: Named) => catalog.name === 'Clips')
    expect(clips.type).toBe('movie')
    const { metas } = await (await s.request(`/addon/${key}/catalog/movie/${clips.id}.json`)).json()
    expect(names(metas)).toEqual(['Rain on the roof, part 2'])
  })
})
