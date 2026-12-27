import path from 'node:path'
import type { TagReader } from '../src/library/music.js'
import type { FetchLike } from '../src/links/http.js'
import { type PageKind, broadcastAddress, pageId, songAddress } from '../src/links/musicAddress.js'
import { writeFile } from './fixtures.js'
import { makeServer } from './helpers.js'

/** A music add-on that answers every call of the contract, linked to a server with two songs of its own. */

const ADDRESS = 'https://songs.test'
export const KEY = 'a-key-of-the-addon'
export const SONG = songAddress('songbird', 'yt-abc')
export const STATION = broadcastAddress('songbird', 'stations', 'st-1')!

export const MANIFEST = {
  id: 'songbird',
  name: 'Songbird',
  version: '1.2.0',
  contract: 1,
  capabilities: ['match', 'prepare', 'stream', 'search', 'pages', 'home', 'moods', 'radio', 'import', 'lyrics', 'podcasts', 'stations'],
}

export const song = (id: string, title = id) => ({ id, title, artists: ['Remote Band'], durationMs: 214000 })
export const FAR_SONG = { ...song('yt-abc', 'Far Song'), artistId: 'UC1', album: 'Far Album', albumId: 'al-1', artworkUrl: 'https://covers.test/far.jpg' }
export const FAR_ALBUM = { id: 'al-1', title: 'Far Album', artists: ['Remote Band'], kind: 'album', year: 2021, artworkUrl: 'https://covers.test/far.jpg' }
export const REMOTE_BAND = { id: 'UC1', name: 'Remote Band', artworkUrl: 'https://covers.test/band.jpg' }
export const LISTS = [{ id: 'pl-1', title: 'Quiet', owner: 'Songbird', songCount: 2, artworkUrl: 'https://covers.test/quiet.jpg' }, { id: 'pl-2', title: 'Slow' }]

export const PICTURE = new Uint8Array([0xff, 0xd8, 0xff, 0xe0])

export const page = (kind: PageKind, id: string) => pageId({ addonId: 'songbird', kind, id })

interface Asked {
  url: URL
  body: unknown
}
export type Answer = (asked: Asked) => Response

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
        { id: 'countries', category: 'countries', title: 'Around the world', countries: ['IN', 'br', 'nowhere'] },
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
export async function setup(changes: Record<string, Answer> = {}, now?: () => Date) {
  const answers = { ...addonAnswers(), ...changes }
  const asked: Asked[] = []
  const fetch = (async (input: URL | string, init?: RequestInit) => {
    const request = { url: new URL(String(input)), body: init?.body ? JSON.parse(String(init.body)) : undefined }
    asked.push(request)
    return answers[request.url.pathname]?.(request) ?? new Response('nothing here', { status: 404 })
  }) as FetchLike

  const s = makeServer({ fetch, tagReader, now })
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

export type Shelf = { id: string; title: string; resourceType: string; category?: string; country?: string; items: Array<Record<string, unknown>> }
