import path from 'node:path'
import { eq } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { mediaFiles, titles } from '../src/db/schema.js'
import { videoKey } from '../src/library/videos.js'
import type { MetaDetail, MetadataProvider } from '../src/metadata/provider.js'
import { writeFile } from './fixtures.js'
import { makeServer } from './helpers.js'

/** Films and shows kept in one folder, which was added as films. */

const title = (type: 'movie' | 'show', imdbId: string, name: string, seasons = 0): MetaDetail => ({
  imdbId, type, name, year: 2021, poster: null, overview: null, background: null, genres: [], releaseInfo: null,
  episodes: Array.from({ length: seasons }, (_, i) => ({ season: i + 1, episode: 1, name: null, overview: null, thumbnail: null, released: null })),
})

const HARBOUR = title('movie', 'tt1000001', 'The Long Harbour')
const NORTHBOUND = title('show', 'tt1000002', 'Northbound')
const PAPER_BOAT = title('show', 'tt1000003', 'Paper Boat')
/** The catalogue of films has something else under the ID of a show. */
const NAMESAKE = title('movie', 'tt1000003', 'Night of the Lanterns')
const CATALOGUE = [HARBOUR, NORTHBOUND, PAPER_BOAT, NAMESAKE, title('show', 'tt1000004', 'Glass Coast', 1), title('show', 'tt1000005', 'Glass Coast', 3)]

const metadata: MetadataProvider = {
  search: async (type, q) => CATALOGUE.filter((m) => m.type === type && m.name.toLowerCase() === q.toLowerCase()),
  get: async (type, id) => CATALOGUE.find((m) => m.type === type && m.imdbId === id) ?? null,
}

const BOATS = ['Series/Paper Boats/Paper.Boat.S01E01.Dawn.2160p.mkv', 'Series/Paper Boats/Paper.Boat.S01E02.Dusk.2160p.mkv']
const FILES = ['Drama/The Long Harbour (2021).mkv', 'Series/Northbound/Northbound  S05 E01.mkv', 'Series/Northbound/Northbound  S05 E02.mkv', ...BOATS]

async function setup(files: string[], kind = 'movies') {
  const s = makeServer({ metadata })
  const { db, scanner, env } = s.deps
  for (const file of files) writeFile(env.mediaRoot, `mixed/${file}`)
  const cookie = await s.claim()
  const ask = async (address: string) => (await s.request(address, { cookie })).json()
  const { id } = await (await s.request('/api/libraries', { body: { name: 'Mixed', kind, folders: ['mixed'] }, cookie })).json()
  await scanner.whenIdle()

  const fileRow = (name: string) => db.select().from(mediaFiles).all().find((file) => path.basename(file.path) === path.basename(name))!
  return {
    s,
    cookie,
    db,
    ask,
    fileRow,
    scan: async () => {
      await s.request(`/api/libraries/${id}/scan`, { method: 'POST', body: {}, cookie })
      await scanner.whenIdle()
    },
    match: async (name: string, body: object) => (await s.request(`/api/attention/${fileRow(name).publicId}/match`, { body, cookie })).status,
    held: async () => {
      const { films, shows, videos } = await ask('/api/library')
      const names = (items: Array<{ name: string }>) => items.map((item) => item.name).sort()
      const counted = shows.map((show: { name: string; episodes: { held: number } }) => `${show.name} ${show.episodes.held}`).sort()
      return { films: names(films), shows: counted, videos: names(videos) }
    },
  }
}

const SORTED = { films: ['The Long Harbour'], shows: ['Northbound 2', 'Paper Boat 2'], videos: [] }

describe('episodes among films', () => {
  it('become shows, whichever kind the library is', async () => {
    const { held, ask } = await setup(FILES)
    expect(await held()).toEqual(SORTED)
    expect(await ask('/api/attention')).toEqual([])

    const asShows = await setup(FILES.slice(1), 'shows')
    expect(await asShows.held()).toEqual({ ...SORTED, films: [] })
  })

  it('are moved to their shows when an older version took them for videos', async () => {
    const { db, held, scan } = await setup(FILES)
    for (const file of db.select().from(mediaFiles).all()) {
      if (file.episode === null) continue
      const taken = { publicId: file.publicId, libraryId: file.libraryId, type: 'movie' as const, matchKey: videoKey(file.path), name: 'x', addedAt: new Date(), metaCheckedAt: new Date() }
      const { id } = db.insert(titles).values(taken).returning().get()
      db.update(mediaFiles).set({ titleId: id, season: null, episode: null, episodeEnd: null }).where(eq(mediaFiles.id, file.id)).run()
    }
    db.delete(titles).where(eq(titles.type, 'show')).run()
    expect((await held()).shows).toEqual([])

    await scan()
    expect(await held()).toEqual(SORTED)
  })

  it('join their show when its ID was looked up as a film', async () => {
    const { db, held, scan, fileRow } = await setup([...FILES, 'Series/Paper Boats/Paper.Boat.S01E03.mkv'])
    const { libraryId } = fileRow(BOATS[0]!)
    const wrong = { publicId: 'Wrong00000000001', libraryId, type: 'movie' as const, matchKey: 'imdb:tt1000003', name: NAMESAKE.name, imdbId: NAMESAKE.imdbId, manual: true, addedAt: new Date(), metaCheckedAt: new Date() }
    const { id } = db.insert(titles).values(wrong).returning().get()
    for (const name of BOATS) {
      db.update(mediaFiles).set({ titleId: id, season: null, episode: null, episodeEnd: null, manual: true }).where(eq(mediaFiles.id, fileRow(name).id)).run()
    }

    await scan()
    expect(await held()).toEqual({ ...SORTED, shows: ['Northbound 2', 'Paper Boat 3'] })
    expect(fileRow(BOATS[1]!)).toMatchObject({ season: 1, episode: 2, status: 'matched' })
  })

  it('keep an unknown show, which the owner names by its ID', async () => {
    const files = ['Series/pb.S01E01.mkv', 'Series/pb.S01E02.mkv']
    const { ask, held, match, scan } = await setup(files)
    const waiting = await ask('/api/attention')
    const guesses = waiting.map((file: { guess: { kind: string; episode: number } }) => `${file.guess.kind} ${file.guess.episode}`)
    expect(guesses.sort()).toEqual(['show 1', 'show 2'])

    expect(await match('pb.S01E01.mkv', { imdbId: 'tt1000003' })).toBe(204)
    await scan()
    expect(await held()).toEqual({ films: [], shows: ['Paper Boat 2'], videos: [] })
    expect(await ask('/api/attention')).toEqual([])
  })

  it('tell shows of one name apart, when only one has them', async () => {
    const { db } = await setup(['Glass Coast/Glass Coast S03E01.mkv'])
    expect(db.select().from(titles).all()).toMatchObject([{ imdbId: 'tt1000005' }])

    const unclear = await setup(['Glass Coast/Glass Coast S01E01.mkv'])
    expect(unclear.db.select().from(titles).all()).toMatchObject([{ name: 'Glass Coast', imdbId: null }])
  })

  it('can be a film after all, without taking the others along', async () => {
    const { held, match, scan } = await setup(FILES)
    expect(await match('Northbound  S05 E02.mkv', { imdbId: 'tt1000001' })).toBe(204)
    await scan()
    expect(await held()).toEqual({ ...SORTED, shows: ['Northbound 1', 'Paper Boat 2'] })
  })

  it('make a video a show by the ID of one', async () => {
    const { ask, match } = await setup(['clip.mp4'])
    expect(await match('clip.mp4', { imdbId: 'tt1000002' })).toBe(204)
    const [waiting] = await ask('/api/attention')
    expect(waiting).toMatchObject({ problem: 'Episode number missing', guess: { kind: 'show', name: 'Northbound', imdbId: 'tt1000002' } })
  })

  it('take up room of their own, apart from the films', async () => {
    const { ask } = await setup([...FILES, 'clip.mp4'])
    const [library] = await ask('/api/libraries')
    expect(library).toMatchObject({ bytes: 6000, bytesByKind: { movies: 1000, shows: 4000, videos: 1000, music: 0 } })
  })

  it('are a catalogue of shows for Halo, apart from the films', async () => {
    const { s, cookie, ask } = await setup(FILES)
    const [{ id }] = await ask('/api/users')
    const { key } = await (await s.request('/api/keys', { body: { userId: id, label: 'TV', app: 'halo' }, cookie })).json()
    const { catalogs } = await ask(`/addon/${key}/manifest.json`)
    expect(catalogs.map((c: { type: string; name: string }) => [c.type, c.name])).toEqual([['movie', 'Your Movies'], ['series', 'Your Shows']])

    const names = async (c: { type: string; id: string }) => {
      const { metas } = await ask(`/addon/${key}/catalog/${c.type}/${c.id}.json`)
      return metas.map((meta: { name: string }) => meta.name).sort()
    }
    expect([await names(catalogs[0]), await names(catalogs[1])]).toEqual([['The Long Harbour'], ['Northbound', 'Paper Boat']])
  })
})
