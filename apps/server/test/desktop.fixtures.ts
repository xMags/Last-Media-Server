import path from 'node:path'
import { haloWatchStates, users } from '../src/db/schema.js'
import type { TagReader } from '../src/library/music.js'
import type { ProbeInfo, Prober } from '../src/library/probe.js'
import type { MetaDetail, MetadataProvider } from '../src/metadata/provider.js'
import { writeFile } from './fixtures.js'
import { makeServer, sessionCookie } from './helpers.js'

export const NOW = new Date('2026-06-01T12:00:00.000Z')

const episode = (season: number, number: number, released: string | null, thumbnail: string | null = null) => ({
  season, episode: number, name: `Chapter ${season}.${number}`, overview: 'What happens.', thumbnail, released,
})

const CATALOGUE: MetaDetail[] = [
  { imdbId: 'tt1000001', type: 'movie', name: 'The Long Harbour', year: 2019, poster: 'https://img.test/harbour.jpg', overview: 'A ship comes home.', background: 'https://img.test/harbour-wide.jpg', genres: ['Drama', 'Mystery'], releaseInfo: '2019', episodes: [] },
  {
    imdbId: 'tt1000002', type: 'show', name: 'Northbound', year: 2021, poster: 'https://img.test/north.jpg', overview: 'Two sisters drive north.', background: null, genres: ['Drama'], releaseInfo: '2021–',
    episodes: [
      episode(0, 1, '2021-01-01T00:00:00.000Z'),
      episode(1, 1, '2021-01-01T00:00:00.000Z', 'https://img.test/n11.jpg'),
      episode(1, 2, '2021-01-08T00:00:00.000Z'),
      episode(1, 3, null),
      episode(1, 4, '2021-01-22T00:00:00.000Z'),
      episode(2, 1, '2026-05-01T00:00:00.000Z'),
      episode(2, 2, '2026-07-01T00:00:00.000Z'),
      episode(2, 3, null),
    ],
  },
]

const metadata: MetadataProvider = {
  search: async (type, q) => CATALOGUE.filter((m) => m.type === type && m.name.toLowerCase().includes(q.toLowerCase())),
  get: async (type, id) => CATALOGUE.find((m) => m.type === type && m.imdbId === id) ?? null,
}

const FILM_PROBE: ProbeInfo = {
  version: 3, durationSec: 6120, container: 'matroska',
  video: { codec: 'hevc', width: 3840, height: 2160, hdr: true, dynamicRange: 'HDR10', bitDepth: 10 },
  audio: [{ codec: 'dts', lang: 'eng', channels: 6, profile: 'DTS-HD MA' }, { codec: 'ac3', lang: 'ger', channels: 2, profile: null }],
  subtitles: [{ codec: 'subrip', lang: 'ger' }],
}
const EPISODE_PROBE: ProbeInfo = {
  version: 3, durationSec: 3000, container: 'matroska',
  video: { codec: 'h264', width: 1920, height: 1080, hdr: false, dynamicRange: null, bitDepth: 8 },
  audio: [{ codec: 'aac', lang: null, channels: 2, profile: null }],
  subtitles: [],
}
const CLIP_PROBE: ProbeInfo = {
  version: 3, durationSec: 42, container: 'mov',
  video: { codec: 'h264', width: 1920, height: 1080, aspect: 0.563, hdr: false, dynamicRange: null, bitDepth: 8 },
  audio: [], subtitles: [],
}
const PROBES: Array<[string, ProbeInfo]> = [['Harbour', FILM_PROBE], ['Northbound', EPISODE_PROBE], ['Garden party', CLIP_PROBE]]

const prober: Prober = async (file) => PROBES.find(([name]) => file.includes(name))?.[1] ?? null

const tagReader: TagReader = async (file) => {
  const number = Number(path.basename(file).slice(0, 2))
  const common = { title: `Song ${number}`, artist: number === 3 ? 'Ash Grove' : 'The Northern Echo', albumartist: 'The Northern Echo', album: 'Dawn', trackNumber: number, discNumber: number === 3 ? 2 : 1, year: 2018, genres: ['Folk'] }
  return { common, format: { duration: 120, codec: 'FLAC', bitsPerSample: 24, sampleRate: 96000, bitrate: 2_000_000 } } as never
}

/** One of each library: a film, a show with gaps and an episode still to come, a clip among films, an album of two discs, a library of clips. */
export async function setupDesktop(now: () => Date = () => NOW) {
  const s = makeServer({ metadata, prober, tagReader, now, fetch: async () => new Response(JPEG, { headers: { 'content-type': 'image/jpeg' } }) })
  const root = s.deps.env.mediaRoot
  writeFile(root, 'films/The Long Harbour (2019)/The Long Harbour (2019).mkv', 5000)
  writeFile(root, 'films/The Long Harbour (2019)/The Long Harbour (2019).en.srt', 50)
  writeFile(root, 'home/Garden party.mp4', 700)
  writeFile(root, 'tv/Northbound/Season 01/Northbound.S01E01.mkv', 1000)
  writeFile(root, 'tv/Northbound/Season 01/Northbound.S01E04.mkv', 1100)
  writeFile(root, 'tv/Northbound/Season 02/Northbound.S02E01.mkv', 1200)
  for (const n of [1, 2, 3]) writeFile(root, `music/Dawn/0${n}.flac`, 2000 + n)
  writeFile(root, 'music/Dawn/cover.jpg', 20)
  writeFile(root, 'clips/Summer 2024/Rain on the roof, part 2.mp4', 600)
  const cookie = await s.claim()
  const addLibrary = async (name: string, kind: string, folder: string) =>
    (await (await s.request('/api/libraries', { body: { name, kind, folders: [folder] }, cookie })).json()).id as string
  const libraries = {
    films: await addLibrary('Films', 'movies', 'films'),
    home: await addLibrary('Home videos', 'movies', 'home'),
    shows: await addLibrary('Shows', 'shows', 'tv'),
    music: await addLibrary('Music', 'music', 'music'),
    videos: await addLibrary('Clips', 'videos', 'clips'),
  }
  await s.deps.scanner.whenIdle()

  const get = async (address: string, as = cookie) => (await s.request(`/api/library${address}`, { cookie: as })).json()

  /** A member who sees only these libraries, signed in. */
  const member = async (name: string, libraryIds: string[]) => {
    const { id } = await (await s.request('/api/users', { body: { name, allLibraries: false, libraryIds }, cookie })).json()
    const { token } = await (await s.request(`/api/users/${id}/invite`, { body: {}, cookie })).json()
    const accepted = await s.request(`/api/invite/${token}`, { body: { password: 'battery staple' } })
    return { id: id as string, cookie: sessionCookie(accepted) }
  }

  /** What the owner's Halo saved as watched; `minutesAgo` orders the entries. */
  const watch = (videoId: string, state: { positionSec?: number; watched?: boolean; minutesAgo?: number; removed?: boolean }) => {
    const owner = s.deps.db.select().from(users).get()!
    const at = NOW.getTime() - (state.minutesAgo ?? 0) * 60_000
    const row = { userId: owner.id, videoId, itemId: /^(tt\d+|lms:\w+)/.exec(videoId)![0], positionSec: state.positionSec ?? 0, durationSec: 3000, watched: state.watched ?? false, removedAt: state.removed ? at : null, updatedAt: at }
    s.deps.db.insert(haloWatchStates).values(row).run()
  }
  return { s, root, cookie, libraries, get, member, watch }
}

const JPEG = new Uint8Array([0xff, 0xd8, 0xff, 0xe0, ...new Array(20).fill(0)])
