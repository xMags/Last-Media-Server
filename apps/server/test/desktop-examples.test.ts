import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { setupDesktop } from './desktop.fixtures.js'
import { writeFile } from './fixtures.js'
import type { makeServer } from './helpers.js'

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
    await expect(stable(await get(`/shows/${library.shows[0].id}`))).toMatchFileSnapshot(example('show'))
    await expect(stable(await get(`/albums/${library.albums[0].id}`))).toMatchFileSnapshot(example('album'))
  })

  it('are what the server sends for files that need a name', async () => {
    const { s, root, cookie } = await setupDesktop()
    writeFile(root, 'tv/Northbound/Season 02/Northbound special.mkv', 900)
    await scanAll(s, cookie)
    const stable = stableText(root)
    const console = async (address: string) => (await s.request(address, { cookie })).json()

    await expect(stable(await console('/api/attention'))).toMatchFileSnapshot(example('unnamed'))
    await expect(stable(await console('/api/metadata/search?type=movie&q=harbour'))).toMatchFileSnapshot(example('candidates'))
  })
})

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
