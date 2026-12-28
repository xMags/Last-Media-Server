import { eq, inArray } from 'drizzle-orm'
import { describe, expect, it } from 'vitest'
import { haloWatchStates, libraries as libraryTable, mediaFiles, titles, tracks, users } from '../src/db/schema.js'
import { libraryAnswer } from '../src/desktop/list.js'
import { countEpisodes, showEpisodes } from '../src/desktop/showEpisodes.js'
import { NOW, setupDesktop } from './desktop.fixtures.js'
import { makeServer } from './helpers.js'

const HARBOUR = 'tt1000001'
const NORTHBOUND = 'tt1000002'
/** Answers are loosely typed in tests; the example answers check their exact shape. */
const named = (list: any[], name: string) => list.find((item) => item.name === name)

describe('the library list', () => {
  it('needs a sign-in, and gives a member only their own libraries', async () => {
    const { s, get, member, libraries } = await setupDesktop()
    expect((await s.request('/api/library')).status).toBe(401)

    const all = await get('')
    expect(all.libraries.map((l: { name: string }) => l.name)).toEqual(['Films', 'Home videos', 'Shows', 'Music', 'Clips'])
    expect([all.films.length, all.shows.length, all.videos.length, all.albums.length]).toEqual([1, 1, 2, 1])

    const riya = await member('Riya', [libraries.home])
    const hers = await get('', riya.cookie)
    expect(hers.libraries).toEqual([{ id: libraries.home, name: 'Home videos', kind: 'movies' }])
    expect(hers.videos.map((v: { name: string }) => v.name)).toEqual(['Garden party'])
    expect([hers.films, hers.shows, hers.albums]).toEqual([[], [], []])
    expect(JSON.stringify(hers)).not.toContain('Harbour')

    const nobody = await member('Sam', [])
    expect(await get('', nobody.cookie)).toMatchObject({ libraries: [], films: [], shows: [], videos: [], albums: [] })
  })

  it('answers "nothing new" until something changes', async () => {
    const { s, cookie } = await setupDesktop()
    const first = await s.request('/api/library', { cookie })
    const etag = first.headers.get('etag')!
    const again = (tag: string) => s.request('/api/library', { cookie, headers: { 'if-none-match': tag } })
    expect((await again(etag)).status).toBe(304)
    expect((await again(`W/${etag}`)).status).toBe(304)
    s.deps.db.update(titles).set({ name: 'The Longer Harbour' }).where(eq(titles.imdbId, HARBOUR)).run()
    expect((await again(etag)).status).toBe(200)
  })

  it('leaves out ignored files, and titles with nothing left to play', async () => {
    const { s, get } = await setupDesktop()
    s.deps.db.update(mediaFiles).set({ status: 'ignored' }).run()
    expect(await get('')).toMatchObject({ films: [], shows: [], albums: [] })
  })

  it('answers for 10,000 titles in under 300 ms', () => {
    const { deps } = makeServer()
    fillLibrary(deps.db, 10_000)
    libraryAnswer(deps, [1])
    const started = performance.now()
    const body = JSON.stringify(libraryAnswer(deps, [1]))
    const took = performance.now() - started
    expect(JSON.parse(body).films).toHaveLength(10_000)
    expect(took).toBeLessThan(300)
  })
})

describe('episodes of a show', () => {
  const known = (list: Array<[season: number, episode: number, released: string | null]>) => list.map(([season, episode, released]) => ({ season, episode, released }))
  const file = (season: number, episode: number, episodeEnd = episode, durationSec: number | null = 1200) => ({ publicId: `s${season}e${episode}`, size: 1000, season, episode, episodeEnd, durationSec })
  const shown = (list: ReturnType<typeof showEpisodes>) => list.map((e) => `${e.season}:${e.episode}${e.held ? '' : ' missing'}`)

  it('lists aired episodes without a file, and none that are still to come', () => {
    const list = showEpisodes([file(1, 1)], known([[1, 1, '2020-01-01'], [1, 2, '2020-01-08'], [1, 3, '2030-01-01'], [1, 4, null]]), NOW)
    expect(shown(list)).toEqual(['1:1', '1:2 missing'])
    expect(countEpisodes(list)).toEqual({ held: 1, aired: 2 })
  })

  it('takes an undated episode as aired when a later one has aired or is there', () => {
    expect(shown(showEpisodes([], known([[1, 1, null], [1, 2, '2020-01-01']]), NOW))).toEqual(['1:1 missing', '1:2 missing'])
    expect(shown(showEpisodes([file(1, 2)], known([[1, 1, null], [1, 2, null], [1, 3, null]]), NOW))).toEqual(['1:1 missing', '1:2'])
  })

  it('puts specials last and counts them only when there is nothing else', () => {
    const list = showEpisodes([file(0, 1), file(2, 1), file(1, 1)], known([[0, 2, '2020-01-01']]), NOW)
    expect(shown(list)).toEqual(['1:1', '2:1', '0:1'])
    expect(countEpisodes(list)).toEqual({ held: 2, aired: 2 })
    expect(countEpisodes(showEpisodes([file(0, 1)], [], NOW))).toEqual({ held: 1, aired: 1 })
  })

  it('splits a file with two episodes', () => {
    const list = showEpisodes([file(1, 1, 2, 3000), { ...file(1, 1), episode: null, episodeEnd: null }], [], NOW)
    expect(list).toEqual([1, 2].map((episode) => ({ season: 1, episode, held: true, fileId: 's1e1', durationSec: 1500 })))
  })

  it('plays the largest copy and shows the longest length', () => {
    const small = { ...file(1, 1, 1, 1300), publicId: 'small', size: 400 }
    const large = { ...file(1, 1, 1, 1200), publicId: 'large', size: 4000 }
    for (const files of [[small, large], [large, small]]) {
      expect(showEpisodes(files, [], NOW)).toEqual([{ season: 1, episode: 1, held: true, fileId: 'large', durationSec: 1300 }])
    }
  })
})

describe('film, show and album pages', () => {
  it('end a description the catalogue cut off at a whole word', async () => {
    const { s, get } = await setupDesktop()
    // 233 characters with the end below, as long as the catalogue lets one be.
    const sentence = 'A ship comes home. '.repeat(11).padEnd(216, 'x') + ' '
    const film = (await get('')).films[0]
    const overviewOf = async (overview: string | null) => {
      s.deps.db.update(titles).set({ overview }).run()
      return (await get(`/films/${film.id}`)).overview
    }
    expect(await overviewOf(`${sentence}A terrible fu...`)).toBe(`${sentence}A terrible…`)
    expect(await overviewOf('And then...')).toBe('And then...')
    expect(await overviewOf(null)).toBeNull()
  })

  it('number the songs of an album whose tags hold no numbers', async () => {
    const { s, get } = await setupDesktop()
    const numbersWithout = async (names: string[]) => {
      s.deps.db.update(tracks).set({ trackNo: null }).where(inArray(tracks.title, names)).run()
      const page = await get(`/albums/${(await get('')).albums[0].id}`)
      return page.discs.map((disc: { tracks: Array<{ number: number; name: string }> }) => disc.tracks.map((track) => [track.number, track.name]))
    }
    expect(await numbersWithout(['Song 1'])).toEqual([[[2, 'Song 2'], [3, 'Song 1']], [[3, 'Song 3']]])
    expect(await numbersWithout(['Song 1', 'Song 2', 'Song 3'])).toEqual([[[1, 'Song 1'], [2, 'Song 2']], [[1, 'Song 3']]])
  })

  it('show folders to the owner only', async () => {
    const { get, member, libraries } = await setupDesktop()
    const { id } = named((await get('')).films, 'The Long Harbour')
    const [ownersFile] = (await get(`/films/${id}`)).files
    expect(ownersFile.folder).toContain('The Long Harbour (2019)')

    const riya = await member('Riya', [libraries.films])
    const page = await get(`/films/${id}`, riya.cookie)
    expect(page.files[0]).toEqual({ ...ownersFile, folder: null })
    expect(page.files[0]).toMatchObject({ name: 'The Long Harbour (2019).mkv', picture: '2160p HDR10 · HEVC 10-bit', sound: ['English DTS-HD MA 5.1', 'German DD 2.0'], subtitles: ['English', 'German'] })
  })

  it('answer for titles of other libraries as if they were not there', async () => {
    const { s, get, member, libraries } = await setupDesktop()
    const all = await get('')
    const riya = await member('Riya', [libraries.home])
    const pages = [`/films/${named(all.films, 'The Long Harbour').id}`, `/shows/${all.shows[0].id}`, `/albums/${all.albums[0].id}`]
    const pictures = [named(all.films, 'The Long Harbour').poster, all.shows[0].poster].map((address: string) => address.replace('/api/library', ''))
    for (const address of [...pages, ...pictures, `/pictures/albums/${all.albums[0].id}/cover`]) {
      expect((await s.request(`/api/library${address}`, { cookie: riya.cookie })).status, address).toBe(404)
    }
    // A film's id doesn't open the show page, nor the other way round.
    expect((await get(`/shows/${named(all.films, 'The Long Harbour').id}`)).code).toBe('not_found')
  })

  it('list seasons with their gaps', async () => {
    const { get } = await setupDesktop()
    const [show] = (await get('')).shows
    expect(show).toMatchObject({ episodes: { held: 3, aired: 5 }, durationSec: 9000, quality: '1080p' })
    const page = await get(`/shows/${show.id}`)
    const seasons = page.seasons.map((s: { number: number; episodes: Array<{ number: number; held: boolean }> }) => [s.number, s.episodes.map((e) => (e.held ? e.number : -e.number))])
    expect(seasons).toEqual([[1, [1, -2, -3, 4]], [2, [1]]])
    expect(page.next).toEqual({ season: 1, episode: 1 })
  })

  it('serve pictures to people who may see the title', async () => {
    const { s, get, cookie } = await setupDesktop()
    const all = await get('')
    const film = named(all.films, 'The Long Harbour')
    const poster = await s.request(film.poster, { cookie })
    expect([poster.status, poster.headers.get('content-type')]).toEqual([200, 'image/jpeg'])
    expect((await s.request(film.poster)).status).toBe(401)
    const page = await get(`/shows/${all.shows[0].id}`)
    expect((await s.request(page.seasons[0].episodes[0].picture, { cookie })).status).toBe(200)
    expect((await s.request(`/api/library/pictures/titles/${film.id}/..%2Fsecret`, { cookie })).status).toBe(404)
  })
})

describe('continue watching', () => {
  const summary = (list: Array<{ playId: string; progress: { positionSec: number } | null }>) => list.map((item) => [item.playId, item.progress?.positionSec ?? null])

  it('holds part-watched films and the next episode, newest first', async () => {
    const { get, watch } = await setupDesktop()
    watch(HARBOUR, { positionSec: 600, minutesAgo: 50 })
    watch(`${NORTHBOUND}:1:1`, { watched: true, minutesAgo: 10 })
    const list = await get('/watching')
    // Episodes 2 and 3 aren't in the folders.
    expect(summary(list)).toEqual([[`${NORTHBOUND}:1:4`, null], [HARBOUR, 600]])
    expect(list[0]).toMatchObject({ kind: 'show', name: 'Northbound', episode: { season: 1, number: 4, name: 'Chapter 1.4', severalSeasons: true } })
  })

  it('goes on with an episode that was started', async () => {
    const { get, watch } = await setupDesktop()
    watch(`${NORTHBOUND}:1:1`, { watched: true, minutesAgo: 10 })
    watch(`${NORTHBOUND}:1:4`, { positionSec: 900, minutesAgo: 5 })
    expect(summary(await get('/watching'))).toEqual([[`${NORTHBOUND}:1:4`, 900]])
    const page = await get(`/shows/${(await get('')).shows[0].id}`)
    expect(page.next).toEqual({ season: 1, episode: 4 })
    expect(page.seasons[0].episodes[3].progress).toEqual({ positionSec: 900, durationSec: 3000, watched: false })
  })

  it('leaves out finished films, finished shows, removed entries and titles that are gone', async () => {
    const { s, get, watch } = await setupDesktop()
    watch(HARBOUR, { watched: true })
    watch(`${NORTHBOUND}:2:1`, { watched: true })
    watch('tt9999999', { positionSec: 100 })
    expect(await get('/watching')).toEqual([])

    const party = named((await get('')).videos, 'Garden party')
    watch(`lms:${party.id}`, { positionSec: 60 })
    expect(summary(await get('/watching'))).toEqual([[`lms:${party.id}`, 60]])
    s.deps.db.delete(mediaFiles).run()
    expect(await get('/watching')).toEqual([])
  })

  it('leaves out what was removed from the history', async () => {
    const { get, watch } = await setupDesktop()
    watch(HARBOUR, { positionSec: 600, removed: true })
    expect(await get('/watching')).toEqual([])
  })

  it("shows a member neither the owner's history nor titles they may not see", async () => {
    const { s, get, member, watch, libraries } = await setupDesktop()
    watch(HARBOUR, { positionSec: 600 })
    const riya = await member('Riya', [libraries.films])
    expect(await get('/watching', riya.cookie)).toEqual([])
    const sam = await member('Sam', [libraries.home])
    const samRow = s.deps.db.select().from(users).where(eq(users.publicId, sam.id)).get()!
    s.deps.db.update(haloWatchStates).set({ userId: samRow.id }).run()
    expect(await get('/watching', sam.cookie)).toEqual([])
  })
})

function fillLibrary(db: ReturnType<typeof makeServer>['deps']['db'], count: number): void {
  const probe = JSON.stringify({ version: 2, durationSec: 6000, container: 'matroska', video: { codec: 'hevc', width: 3840, height: 2160, hdr: true, dynamicRange: 'HDR10', bitDepth: 10 }, audio: [{ codec: 'dts', lang: 'eng', channels: 6, profile: 'DTS-HD MA' }], subtitles: Array.from({ length: 12 }, () => ({ codec: 'subrip', lang: 'eng' })) })
  db.transaction((tx) => {
    tx.insert(libraryTable).values({ publicId: 'library000000001', name: 'Films', kind: 'movies', createdAt: NOW }).run()
    for (let i = 1; i <= count; i++) {
      const id = String(i).padStart(16, '0')
      tx.insert(titles).values({ publicId: id, libraryId: 1, type: 'movie', matchKey: id, name: `Film ${i}`, year: 2000, poster: `https://img.test/${i}.jpg`, genres: '["Drama","Crime"]', addedAt: NOW }).run()
      tx.insert(mediaFiles).values({ publicId: id, libraryId: 1, path: `/media/${id}.mkv`, size: 1000, mtimeMs: 1, titleId: i, status: 'matched', probe, addedAt: NOW, seenAt: 1 }).run()
    }
  })
}
