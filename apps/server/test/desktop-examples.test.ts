import path from 'node:path'
import { describe, expect, it } from 'vitest'
import type { FetchLike } from '../src/links/http.js'
import { NOW, setupDesktop } from './desktop.fixtures.js'
import { writeFile } from './fixtures.js'
import { makeServer } from './helpers.js'

/**
 * Example answers for the desktop app, kept in `desktop-examples` and read by the app's own
 * tests as well. When one of these fails, the app that people have installed may no longer
 * understand this server: only additions are safe. After one, `vitest run -u` saves it.
 */
describe('example answers for the desktop app', () => {
  it('are what the server sends', async () => {
    const { s, root, cookie, get, watch } = await setupDesktop()
    watch('tt1000001', { positionSec: 600, minutesAgo: 5 })
    watch('tt1000002:1:1', { watched: true, minutesAgo: 10 })
    const library = await get('')
    const film = library.films.find((f: { name: string }) => f.name === 'The Long Harbour')
    const stable = stableText(root)
    const console = async (address: string) => (await s.request(address, { cookie })).json()

    await expect(stable(await console('/health'))).toMatchFileSnapshot(example('health'))
    await expect(stable(await console('/api/auth/me'))).toMatchFileSnapshot(example('me'))
    await expect(stable(library)).toMatchFileSnapshot(example('library'))
    await expect(stable(await get('/watching'))).toMatchFileSnapshot(example('watching'))
    await expect(stable(await get(`/films/${film.id}`))).toMatchFileSnapshot(example('film'))
    await expect(stable(await get(`/films/${library.videos[0].id}`))).toMatchFileSnapshot(example('video'))
    await expect(stable(await get(`/shows/${library.shows[0].id}`))).toMatchFileSnapshot(example('show'))
    await expect(stable(await get(`/albums/${library.albums[0].id}`))).toMatchFileSnapshot(example('album'))
  })

  it('are what the server sends for files that need a name', async () => {
    const { s, root, cookie } = await setupDesktop()
    writeFile(root, 'tv/Northbound/Season 02/Northbound special.mkv', 900)
    writeFile(root, 'tv/Paper Boats/Paper Boats.S01E02.mkv', 800)
    await scanAll(s, cookie)
    const stable = stableText(root)
    const console = async (address: string) => (await s.request(address, { cookie })).json()

    await expect(stable(await console('/api/attention'))).toMatchFileSnapshot(example('unnamed'))
    await expect(stable(await console('/api/metadata/search?type=movie&q=harbour'))).toMatchFileSnapshot(example('candidates'))
  })

  it('are what the server sends its owner about libraries and folders', async () => {
    const { s, root, cookie } = await setupDesktop()
    const stable = stableText(root)
    const ask = async (address: string) => (await s.request(address, { cookie })).json()

    await expect(stable(await ask('/api/libraries'))).toMatchFileSnapshot(example('libraries'))
    await expect(stable(await ask('/api/browse'))).toMatchFileSnapshot(example('folders'))
  })

  it('are what the server sends its owner about people and apps', async () => {
    const { s, root, cookie, libraries } = await setupDesktop()
    const stable = stableText(root)
    const ask = async (address: string, body?: object) => (await s.request(address, { cookie, body })).json()

    const person = await ask('/api/users', { name: 'Tomas', allLibraries: false, libraryIds: [libraries.films] })
    const invite = await ask(`/api/users/${person.id}/invite`, {})
    const key = await ask('/api/keys', { userId: person.id, label: 'Living room TV', app: 'halo' })
    const [app] = await ask('/api/keys')
    const account = await ask('/api/me')

    await expect(stable(await ask('/api/users'))).toMatchFileSnapshot(example('people'))
    await expect(stable({ ...invite, token: 'example-token' })).toMatchFileSnapshot(example('invite'))
    await expect(stable({ ...key, last4: 'ab12', key: 'lms_example' })).toMatchFileSnapshot(example('new-key'))
    await expect(stable([{ ...app, last4: 'ab12' }])).toMatchFileSnapshot(example('connected-apps'))
    await expect(stable(account)).toMatchFileSnapshot(example('my-account'))
  })

  it('are what the server sends its owner about add-ons, outside access and settings', async () => {
    const s = makeServer({ now: () => NOW, fetch: addons })
    const cookie = await s.claim()
    const stable = stableText(s.deps.env.mediaRoot)
    const ask = async (address: string, body?: object) => (await s.request(address, { cookie, body })).json()

    const video = await ask('/api/links', { url: VIDEO_ADDON })
    await ask('/api/links', { url: MUSIC_ADDON })
    await expect(stable(await ask('/api/links'))).toMatchFileSnapshot(example('add-ons'))
    await expect(stable(await ask(`/api/links/${video.id}`))).toMatchFileSnapshot(example('add-on'))
    await expect(stable(await ask('/api/outside'))).toMatchFileSnapshot(example('outside'))
    await expect(stable(await ask('/api/settings'))).toMatchFileSnapshot(example('settings'))
  })
})

const VIDEO_ADDON = 'https://archive.test/manifest.json'
const MUSIC_ADDON = 'https://songs.test/a-key-of-the-addon/manifest.json'

const MANIFESTS: Record<string, object> = {
  [VIDEO_ADDON]: {
    id: 'org.example.archive',
    name: 'Family Archive',
    version: '1.0.0',
    description: 'Films from the family archive.',
    types: ['movie', 'series'],
    resources: ['catalog', 'stream'],
    catalogs: [{ type: 'movie', id: 'new', name: 'New arrivals' }],
    behaviorHints: { configurable: true },
  },
  [MUSIC_ADDON]: { id: 'songbird', name: 'Songbird', version: '1.2.0', contract: 1, capabilities: ['match', 'prepare', 'stream', 'search', 'home'] },
}

/** Two add-ons, one for films and shows and one for music. */
const addons: FetchLike = async (address) => {
  const manifest = MANIFESTS[String(address)]
  return manifest ? Response.json(manifest) : new Response(null, { status: 404 })
}

async function scanAll(s: ReturnType<typeof makeServer>, cookie: string) {
  const libraries: Array<{ id: string }> = await (await s.request('/api/libraries', { cookie })).json()
  for (const { id } of libraries) await s.request(`/api/libraries/${id}/scan`, { method: 'POST', body: {}, cookie })
  await s.deps.scanner.whenIdle()
}

const example = (name: string) => path.join(import.meta.dirname, 'desktop-examples', `${name}.json`)

/** The answer as text, with what differs from run to run (random ids, the temporary folder) made the same. */
function stableText(root: string) {
  const ids = new Map<string, string>()
  const stableId = (id: string) => {
    if (!ids.has(id)) ids.set(id, `Example${String(ids.size + 1).padStart(9, '0')}`)
    return ids.get(id)!
  }
  return (answer: unknown) => {
    const shared = JSON.stringify(answer, (_, value) => (typeof value === 'string' && value.startsWith(root) ? `/media${value.slice(root.length).replaceAll('\\', '/')}` : value), 2)
    return `${shared.replace(/(?<=["/:])[0-9A-Za-z]{16}(?=["/:])(?!":)/g, stableId).replace(/(?<=\?v=)[0-9a-f]{10}/g, '0123456789')}\n`
  }
}
