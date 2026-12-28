import { describe, expect, it } from 'vitest'
import type { FetchLike } from '../src/links/http.js'
import { makeServer } from './helpers.js'

/** Music add-ons linked to this server, as Last Music Player hears of them: links/musicAddon.ts. */

const ADDRESS = 'https://songs.test'
const KEY = 'a-key-of-the-addon'
const LINK = `${ADDRESS}/${KEY}/manifest.json`
const SONG = 'https://addon.invalid/songbird/yt-abc'

const MANIFEST = {
  id: 'songbird',
  name: 'Songbird',
  version: '1.2.0',
  contract: 1,
  capabilities: ['match', 'prepare', 'stream', 'search', 'radio', 'import', 'lyrics'],
  logo: '/assets/logo.svg?v=1.2.0',
}

interface Asked {
  url: URL
  headers: Headers
  body: unknown
}
type Answer = (asked: Asked) => Response

const FAR_SONG = {
  id: 'yt-abc',
  title: 'Far Song',
  artists: ['Remote Band', 'A Guest'],
  artistId: 'UC1',
  album: 'Far Album',
  durationMs: 214000,
  artworkUrl: 'https://covers.test/far.jpg',
}

const addonAnswers = (): Record<string, Answer> => ({
  [`/${KEY}/manifest.json`]: () => Response.json(MANIFEST),
  '/v1/search': () => Response.json({ songs: [FAR_SONG, { id: 'yt-def', title: 'No artist', artists: null }, { id: '../admin', title: 'Bad id' }], videos: [] }),
  '/v1/radio': () => Response.json({ songs: [{ id: 'yt-next', title: 'Next Song', artists: ['Remote Band'] }] }),
  '/v1/import': ({ body }) =>
    (body as { url: string }).url.includes('playlist') ? Response.json({ title: 'Mine', songs: [FAR_SONG] }) : Response.json({ code: 'unsupported_link' }, { status: 400 }),
  '/v1/lyrics': ({ body }) =>
    (body as { songId: string }).songId === 'yt-abc' ? Response.json({ text: 'One\nTwo', source: 'Source: Example' }) : Response.json({ code: 'not_found' }, { status: 404 }),
  '/v1/stream/yt-abc': () => new Response('song', { headers: { 'content-type': 'audio/flac' } }),
})

/** This server with the add-on's answers behind it; `player` asks as Last Music Player does. */
async function setup(changes: Record<string, Answer> = {}) {
  const answers = { ...addonAnswers(), ...changes }
  const asked: Asked[] = []
  const answer = (async (input: URL | string, init?: RequestInit) => {
    const request = { url: new URL(String(input)), headers: new Headers(init?.headers), body: init?.body ? JSON.parse(String(init.body)) : undefined }
    asked.push(request)
    return answers[request.url.pathname]?.(request) ?? new Response('nothing here', { status: 404 })
  }) as FetchLike

  const s = makeServer({ fetch: answer })
  const cookie = await s.claim()
  const [owner] = await (await s.request('/api/users', { cookie })).json()
  const { key } = await (await s.request('/api/keys', { body: { userId: owner.id, label: 'Player', app: 'lmp' }, cookie })).json()
  const player = (path: string, body?: object) => s.request(path, { body, headers: { authorization: `Bearer ${key}` } })
  const add = (url = LINK) => s.request('/api/links', { body: { url }, cookie })
  const linked = async () => (await (await s.request('/api/links', { cookie })).json())[0]
  return { s, cookie, key, player, add, linked, asked, answers }
}

type Player = Awaited<ReturnType<typeof setup>>['player']

const NO_KEY = 'That link has no key in it. Copy the whole link the add-on gave you.'
const NOTHING_OF_ITS_OWN =
  'That add-on has nothing of its own to pass on: no search, Home rows, podcasts, live radio, similar songs, playlist import or lyrics.'

describe('adding a music add-on', () => {
  it('takes the link it gives out, and keeps the key in it to itself', async () => {
    const { s, cookie, add } = await setup()
    const res = await add()
    expect(res.status).toBe(201)
    const link = await res.json()
    expect(link).toMatchObject({ kind: 'provider', name: 'Songbird', address: `${ADDRESS}/`, hasToken: true, status: 'online', logo: `${ADDRESS}/assets/logo.svg?v=1.2.0` })
    expect(link.addon).toMatchObject({ version: '1.2.0', catalogs: [] })
    for (const path of ['/api/links', `/api/links/${link.id}`]) {
      expect(await (await s.request(path, { cookie })).text()).not.toContain(KEY)
    }
  })

  it('says why one could not be added', async () => {
    const reasons: Array<[object, string]> = [
      [{ contract: 2 }, 'That add-on needs a newer version of this server.'],
      [{ capabilities: ['match', 'prepare', 'stream'] }, NOTHING_OF_ITS_OWN],
      [{ capabilities: ['match', 'stream'] }, NOTHING_OF_ITS_OWN],
      [{ capabilities: ['stream', 'teleport'] }, NOTHING_OF_ITS_OWN],
      [{ capabilities: ['stream', 'moods'] }, NOTHING_OF_ITS_OWN],
      [{ capabilities: ['stations'] }, "That add-on can't play what it lists, so this server can't pass it on."],
      [{ contract: undefined }, "That address doesn't serve an add-on manifest."],
    ]
    for (const [change, message] of reasons) {
      const { add } = await setup({ [`/${KEY}/manifest.json`]: () => Response.json({ ...MANIFEST, ...change }) })
      const res = await add()
      expect([res.status, (await res.json()).message]).toEqual([422, message])
    }

    const { add } = await setup({ '/manifest.json': () => Response.json(MANIFEST), '/wrong/manifest.json': () => new Response('{}', { status: 401 }) })
    expect((await (await add(`${ADDRESS}/manifest.json`)).json()).message).toBe(NO_KEY)
    expect((await (await add(`${ADDRESS}/wrong/manifest.json`)).json()).message).toBe('The service refused the key.')
  })

  it('can be checked again, and given a new link', async () => {
    const { s, cookie, add, answers, asked, player } = await setup({
      '/new-key/manifest.json': () => Response.json({ ...MANIFEST, version: '1.3.0' }),
      '/video/manifest.json': () => Response.json({ id: 'films', name: 'Films', types: ['movie'], resources: ['stream'] }),
    })
    const { id } = await (await add()).json()
    const change = (body: object) => s.request(`/api/links/${id}`, { method: 'PATCH', body, cookie })

    answers[`/${KEY}/manifest.json`] = () => Response.json({ ...MANIFEST, version: '1.2.1' })
    expect(await (await s.request(`/api/links/${id}/test`, { body: {}, cookie })).json()).toMatchObject({ status: 'online', addon: { version: '1.2.1' } })

    expect((await change({ token: 'other' })).status).toBe(400)
    expect((await change({ url: `${ADDRESS}/video/manifest.json` })).status).toBe(422)
    expect(await (await change({ url: `${ADDRESS}/new-key/manifest.json` })).json()).toMatchObject({ address: `${ADDRESS}/`, addon: { version: '1.3.0' } })
    await player('/v1/search?q=far')
    expect(asked.at(-1)!.headers.get('authorization')).toBe('Bearer new-key')
  })
})

describe('a linked music add-on in Last Music Player', () => {
  it('has its songs in search, each with an id and an address of its own', async () => {
    const { add, player, asked } = await setup()
    await add()
    const { results } = await (await player('/v1/search?q=far%20song')).json()
    expect(asked.at(-1)!.url.search).toBe('?q=far+song&kind=songs')
    expect(asked.at(-1)!.headers.get('authorization')).toBe(`Bearer ${KEY}`)
    expect(results).toHaveLength(2)
    expect(results[0]).toEqual({
      id: expect.stringMatching(/^x-[0-9a-f]{32}$/),
      title: 'Far Song',
      artist: 'Remote Band, A Guest',
      album: 'Far Album',
      sourceUrl: SONG,
      durationMs: 214000,
      artworkUrl: 'https://covers.test/far.jpg',
    })
    expect(results[1].id).not.toBe(results[0].id)
  })

  it('plays through this server, also a song nobody searched for since it started', async () => {
    const { s, key, add, player, asked } = await setup()
    await add()
    const { result } = await (await player('/v1/resolve', { url: SONG })).json()
    expect(result.streamUrl).toBe(`http://lms.test/v1/stream/linked?url=${encodeURIComponent(SONG)}`)

    const stream = await s.request(`/v1/stream/linked?url=${encodeURIComponent(SONG)}&access_token=${key}`)
    expect([stream.status, stream.headers.get('content-type'), await stream.text()]).toEqual([200, 'audio/flac', 'song'])
    expect(asked.at(-1)!.url.pathname).toBe('/v1/stream/yt-abc')
    const gone = await s.request(`/v1/stream/linked?url=${encodeURIComponent('https://addon.invalid/songbird/yt-gone')}&access_token=${key}`)
    expect(gone.status).toBe(404)
    expect((await player('/v1/resolve', { url: 'https://addon.invalid/another/yt-abc' })).status).toBe(404)
  })

  it('continues with songs that go together, reads playlists and has lyrics', async () => {
    const { add, player, linked } = await setup()
    await add()
    const related = await (await player(`/v1/related?sourceUrl=${encodeURIComponent(SONG)}`)).json()
    expect(related.results.map((t: { sourceUrl: string }) => t.sourceUrl)).toEqual(['https://addon.invalid/songbird/yt-next'])

    const playlist = await (await player('/v1/import-album', { url: 'https://music.example.com/playlist' })).json()
    expect(playlist.results).toHaveLength(1)

    const lyrics = (address: string) => player(`/v1/lyrics?artist=Remote%20Band&title=Far%20Song&sourceUrl=${encodeURIComponent(address)}`)
    expect(await (await lyrics(SONG)).json()).toMatchObject({ found: true, plain: 'One\nTwo\n\nSource: Example' })

    // Having nothing to send is no fault of the add-on.
    expect(await (await lyrics('https://addon.invalid/songbird/yt-def')).json()).toEqual({ found: false })
    expect((await player('/v1/import-album', { url: 'https://music.example.com/film' })).status).toBe(404)
    expect(await linked()).toMatchObject({ status: 'online', lastError: null })
  })

  it('is asked only for what it offers, and never about the links of others', async () => {
    const { add, player, asked } = await setup({ [`/${KEY}/manifest.json`]: () => Response.json({ ...MANIFEST, capabilities: ['search'] }) })
    await add()
    const before = asked.length
    await player(`/v1/related?sourceUrl=${encodeURIComponent(SONG)}`)
    await player(`/v1/lyrics?title=Far&artist=Band&sourceUrl=${encodeURIComponent(SONG)}`)
    await player('/v1/import-album', { url: 'https://music.example.com/playlist' })
    await player('/v1/resolve', { url: 'https://music.example.com/track/42' })
    expect(asked).toHaveLength(before)
  })
  it('has no songs here when it only lists them', async () => {
    const { add, player } = await setup({ [`/${KEY}/manifest.json`]: () => Response.json({ ...MANIFEST, capabilities: ['search'] }) })
    await add()
    expect((await (await player('/v1/search?q=far')).json()).results).toEqual([])
    expect((await player('/v1/resolve', { url: SONG })).status).toBe(404)
  })
})

describe('a music add-on without a key', () => {
  const RADIO = 'https://radio.test'
  const FAR_FM = { id: 'st-1', name: 'Far FM', tags: ['jazz'] }
  const RADIO_MANIFEST = { name: 'Far Radio', contract: 1, needsKey: false, capabilities: ['stations', 'stream'] }

  const radioAnswers = (manifest: object = RADIO_MANIFEST): Record<string, Answer> => ({
    '/manifest.json': () => Response.json(manifest),
    '/v1/stations': () => Response.json({ stations: [FAR_FM] }),
    '/v1/stream/st-1': () => new Response('live', { headers: { 'content-type': 'audio/mpeg' } }),
  })

  const stationAddress = async (player: Player): Promise<string> =>
    (await (await player('/v1/music/stations')).json()).stations[0].sourceUrl

  it('shows and plays its stations, and is asked for nothing else', async () => {
    const { s, add, player, asked } = await setup(radioAnswers())
    const res = await add(`${RADIO}/manifest.json`)
    expect(res.status).toBe(201)
    expect(await res.json()).toMatchObject({ kind: 'provider', name: 'Far Radio', address: `${RADIO}/`, hasToken: false, status: 'online' })
    asked.length = 0

    const address = await stationAddress(player)
    expect(address).toMatch(/^https:\/\/addon-[0-9a-f]{24}\.addon\.invalid\/stations\/st-1$/)
    const { result } = await (await player('/v1/music/resolve', { url: address })).json()
    const { pathname, search } = new URL(result.streamUrl)
    const stream = await s.request(pathname + search)
    expect([stream.status, await stream.text()]).toEqual([200, 'live'])

    const about = `title=Far&artist=Band&sourceUrl=${encodeURIComponent(address)}`
    await player('/v1/search?q=far')
    await player('/v1/music/search?q=far')
    await player('/v1/music/search/all?q=far')
    await player('/v1/music/lyrics?title=Far&artist=Band')
    await player(`/v1/music/lyrics?${about}`)
    await player(`/v1/music/related?${about}`)
    await player(`/v1/music/skips?${about}`)
    await player('/v1/music/import', { url: 'https://music.example.com/playlist' })
    await player('/v1/music/catalog/discovery')

    expect(new Set(asked.map(({ url }) => url.pathname))).toEqual(new Set(['/v1/stations', '/v1/stream/st-1']))
    expect(asked.filter(({ url, headers }) => headers.has('authorization') || url.searchParams.has('access_token'))).toEqual([])
  })

  it('can be checked again, and keeps the id made for it', async () => {
    const { s, cookie, add, player, asked, answers, linked } = await setup(radioAnswers())
    const { id } = await (await add(`${RADIO}/manifest.json`)).json()
    const check = async () => (await s.request(`/api/links/${id}/test`, { body: {}, cookie })).json()
    const address = await stationAddress(player)

    answers['/manifest.json'] = () => Response.json({ ...RADIO_MANIFEST, version: '1.1.0' })
    expect(await check()).toMatchObject({ status: 'online', addon: { version: '1.1.0' } })
    expect(asked.at(-1)!.url.href).toBe(`${RADIO}/manifest.json`)
    expect(await stationAddress(player)).toBe(address)

    answers['/manifest.json'] = () => Response.json({ ...RADIO_MANIFEST, needsKey: true })
    expect(await check()).toMatchObject({ status: 'error', lastError: NO_KEY })
    expect(await linked()).toMatchObject({ address: `${RADIO}/`, addon: { version: '1.1.0' } })
  })

  it('may be somewhere below its host, and says when it needs a key after all', async () => {
    const { s, cookie, add, answers } = await setup({ '/live/manifest.json': () => Response.json(RADIO_MANIFEST) })
    const link = await (await add(`${RADIO}/live/manifest.json`)).json()
    expect(link).toMatchObject({ address: `${RADIO}/live`, hasToken: false })

    answers['/live/manifest.json'] = () => Response.json({ ...RADIO_MANIFEST, needsKey: undefined })
    expect(await (await s.request(`/api/links/${link.id}/test`, { body: {}, cookie })).json()).toMatchObject({ status: 'error', lastError: NO_KEY })
  })

  it('can take the place of one with a key, and the other way round', async () => {
    const { s, cookie, add, player, asked } = await setup(radioAnswers({ ...RADIO_MANIFEST, capabilities: [...RADIO_MANIFEST.capabilities, 'search'] }))
    const { id } = await (await add()).json()
    const change = async (url: string) => (await s.request(`/api/links/${id}`, { method: 'PATCH', body: { url }, cookie })).json()

    expect(await change(`${RADIO}/manifest.json`)).toMatchObject({ address: `${RADIO}/`, hasToken: false })
    await player('/v1/search?q=far')
    expect(asked.at(-1)!.headers.has('authorization')).toBe(false)

    expect(await change(LINK)).toMatchObject({ address: `${ADDRESS}/`, hasToken: true })
    await player('/v1/search?q=far')
    expect(asked.at(-1)!.headers.get('authorization')).toBe(`Bearer ${KEY}`)
  })

  it('stays linked when it needed a key before', async () => {
    const { s, cookie, add, answers, player } = await setup({ [`/${KEY}/manifest.json`]: () => Response.json({ ...MANIFEST, id: undefined }) })
    const { id } = await (await add()).json()
    const songAddress = async () => (await (await player('/v1/search?q=far')).json()).results[0].sourceUrl
    const before = await songAddress()

    const open = () => Response.json({ ...MANIFEST, id: undefined, needsKey: false })
    Object.assign(answers, { [`/${KEY}/manifest.json`]: open, '/manifest': open })
    expect(await (await s.request(`/api/links/${id}/test`, { body: {}, cookie })).json()).toMatchObject({ status: 'online', address: `${ADDRESS}/` })
    expect(await songAddress()).toBe(before)
  })
})

describe('a music add-on whose link leads nowhere', () => {
  const answersTo = (key: string, manifest: object): Answer => ({ headers }) =>
    headers.get('authorization') === `Bearer ${key}` ? Response.json(manifest) : new Response('{}', { status: 401 })
  const nowhere: Record<string, Answer> = {
    'HTTP 404': () => new Response('', { status: 404 }),
    'a web page': () => new Response('<!doctype html>', { headers: { 'content-type': 'text/html' } }),
    'other JSON': () => Response.json({ hello: 'there' }),
  }

  it.each(Object.entries(nowhere))('is asked for its manifest with the key when the link gives %s', async (_, linkAnswer) => {
    const { s, cookie, add } = await setup({ [`/${KEY}/manifest.json`]: linkAnswer, '/manifest': answersTo(KEY, MANIFEST) })
    const res = await add()
    expect(res.status).toBe(201)
    const link = await res.json()
    expect(link).toMatchObject({ name: 'Songbird', address: `${ADDRESS}/`, hasToken: true })
    expect(await (await s.request(`/api/links/${link.id}/test`, { body: {}, cookie })).json()).toMatchObject({ status: 'online', lastError: null })
  })

  it('says that a key is wrong or missing', async () => {
    const messageFor = async (url: string, answer: Answer) => {
      const { add } = await setup({ [`/${KEY}/manifest.json`]: nowhere['HTTP 404']!, '/manifest': answer })
      const res = await add(url)
      return [res.status, (await res.json()).message]
    }
    expect(await messageFor(LINK, answersTo('another', MANIFEST))).toEqual([422, 'The service refused the key.'])
    expect(await messageFor(`${ADDRESS}/manifest.json`, () => Response.json(MANIFEST))).toEqual([422, NO_KEY])
  })

  it('is found without a key too', async () => {
    const { add } = await setup({ '/live/manifest': () => Response.json({ ...MANIFEST, needsKey: false }) })
    expect(await (await add(`${ADDRESS}/live/manifest.json`)).json()).toMatchObject({ address: `${ADDRESS}/live`, hasToken: false })
  })

  it('is not mistaken for something that is no add-on', async () => {
    const { add } = await setup()
    expect((await (await add(`${ADDRESS}/some/page/manifest.json`)).json()).message).toBe('The service answered with HTTP 404.')
  })
})

describe('a music add-on that names no id', () => {
  const NAMELESS = { ...MANIFEST, id: undefined }

  it('gets one that stays the same when it is read again or linked with another key', async () => {
    const { s, cookie, add, player } = await setup({
      [`/${KEY}/manifest.json`]: () => Response.json(NAMELESS),
      '/new-key/manifest.json': () => Response.json(NAMELESS),
    })
    const { id } = await (await add()).json()
    const songAddress = async () => (await (await player('/v1/search?q=far')).json()).results[0].sourceUrl
    const first = await songAddress()
    expect(first).toMatch(/^https:\/\/addon\.invalid\/addon-[0-9a-f]{24}\/yt-abc$/)

    await s.request(`/api/links/${id}/test`, { body: {}, cookie })
    expect(await songAddress()).toBe(first)
    await s.request(`/api/links/${id}`, { method: 'PATCH', body: { url: `${ADDRESS}/new-key/manifest.json` }, cookie })
    expect(await songAddress()).toBe(first)
  })
})

describe('a music add-on that only has lyrics', () => {
  it('is asked for lyrics, with its key, and for nothing else', async () => {
    const { add, player, asked } = await setup({
      [`/${KEY}/manifest.json`]: () => Response.json({ name: 'Words', contract: 1, capabilities: ['lyrics'] }),
      '/v1/lyrics': () => Response.json({ text: 'One\nTwo' }),
    })
    expect((await add()).status).toBe(201)
    asked.length = 0

    expect(await (await player('/v1/music/lyrics?title=Far%20Song&artist=Remote%20Band')).json()).toMatchObject({ found: true, plain: 'One\nTwo' })
    await player('/v1/music/search/all?q=far')
    await player('/v1/music/catalog/discovery')
    expect(asked.map(({ url, headers }) => [url.pathname, headers.get('authorization')])).toEqual([['/v1/lyrics', `Bearer ${KEY}`]])
  })

  it('also finds them for a song whose own add-on has none', async () => {
    const wordsHost = 'words.test'
    const { add, player, asked } = await setup({
      '/words-key/manifest.json': () => Response.json({ name: 'Words', contract: 1, capabilities: ['lyrics'] }),
      '/v1/lyrics': ({ url }) => (url.host === wordsHost ? Response.json({ text: 'One\nTwo' }) : Response.json({ code: 'not_found' }, { status: 404 })),
    })
    await add()
    await add(`https://${wordsHost}/words-key/manifest.json`)
    asked.length = 0

    const about = `artist=Remote%20Band&title=Far%20Song&sourceUrl=${encodeURIComponent(SONG)}`
    expect(await (await player(`/v1/music/lyrics?${about}`)).json()).toMatchObject({ found: true, plain: 'One\nTwo' })
    expect(asked.map(({ url }) => url.host)).toEqual(['songs.test', wordsHost])

    // So are those of a song that no add-on lists.
    expect(await (await player('/v1/music/lyrics?artist=Remote%20Band&title=Far%20Song')).json()).toMatchObject({ found: true })
  })
})
