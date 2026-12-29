import fs from 'node:fs'
import path from 'node:path'
import { describe, expect, it } from 'vitest'
import { SetupCode } from '../src/auth/setupCode.js'
import { loadEnv } from '../src/config/env.js'
import type { AppDeps } from '../src/context.js'
import { serveFile } from '../src/media/range.js'
import { makeServer } from './helpers.js'

describe('what the server runs in', () => {
  it('offers any folder on Windows, and the mounted ones in Docker', () => {
    expect(loadEnv({}, 'win32')).toMatchObject({ runsIn: 'windows', mediaRoot: null })
    expect(loadEnv({}, 'linux')).toMatchObject({ runsIn: 'docker', mediaRoot: path.resolve('/media') })
    const chosen = loadEnv({ LMS_MEDIA_ROOT: 'films' }, 'win32')
    expect(chosen.mediaRoot).toBe(path.resolve('films'))
  })
})

describe('a server without a media root', () => {
  /** A claimed server that may use any folder, and a folder outside of its usual media root. */
  async function openServer() {
    const s = makeServer()
    const films = path.join(path.dirname(s.deps.env.mediaRoot), 'Films elsewhere')
    fs.mkdirSync(path.join(films, 'inner'), { recursive: true })
    fs.writeFileSync(path.join(films, 'Harbour.mkv'), 'x'.repeat(100))
    ;(s.deps as AppDeps).env.mediaRoot = null
    return { s, films, cookie: await s.claim() }
  }

  it('starts the folder picker above the drives', async () => {
    const { s, cookie } = await openServer()
    const top = await (await s.request('/api/browse', { cookie })).json()
    expect(top).toMatchObject({ root: '', path: '', parent: null, crumbs: [{ name: 'This PC', path: '' }] })
    expect(top.here.library).toBeNull()
  })

  it('leads from a folder back up to its drive and the PC', async () => {
    const { s, films, cookie } = await openServer()
    const inside = await (await s.request(`/api/browse?path=${encodeURIComponent(films)}`, { cookie })).json()
    expect(inside.folders.map((folder: { name: string }) => folder.name)).toEqual(['inner'])
    expect(inside.crumbs[0]).toEqual({ name: 'This PC', path: '' })
    expect(inside.crumbs[1].path).toBe(path.parse(fs.realpathSync.native(films)).root)
    expect(inside.crumbs.at(-1).name).toBe('Films elsewhere')
    expect(inside.parent).toBe(inside.crumbs.at(-2).path)
  })

  it('takes any folder given in full, and only that', async () => {
    const { s, films, cookie } = await openServer()
    const add = (folder: string) => s.request('/api/libraries', { body: { name: 'Films', kind: 'movies', folders: [folder] }, cookie })
    expect((await (await add('Films elsewhere')).json()).code).toBe('folder_missing')
    expect((await (await add(path.join(films, 'gone'))).json()).code).toBe('folder_missing')
    expect((await (await add(path.join(films, 'Harbour.mkv'))).json()).code).toBe('not_a_folder')
    expect((await add(films)).status).toBe(201)
    await s.deps.scanner.whenIdle()

    const settings = await (await s.request('/api/settings', { cookie })).json()
    expect(settings.mediaRoot).toBeNull()
  })

  it('still serves nothing from outside a library', async () => {
    const { films } = await openServer()
    const within = { mediaRoot: null, folders: [path.join(films, 'inner')] }
    const film = path.join(films, 'Harbour.mkv')
    const statusOf = async (folders: string[]) =>
      (await serveFile(film, { method: 'HEAD', range: undefined, within: { ...within, folders } })).status
    expect(await statusOf(within.folders)).toBe(404)
    expect(await statusOf([films])).toBe(200)
  })
})

describe('a server that sees only the folders opened in the app', () => {
  it('keeps what it knows of a folder that is closed', async () => {
    let open: string[] = []
    const s = makeServer({ folderAccess: { openFolders: () => open, renew: async () => {} } })
    const films = fs.realpathSync.native(s.deps.env.mediaRoot)
    fs.writeFileSync(path.join(films, 'Harbour.mkv'), 'x'.repeat(100))
    ;(s.deps as AppDeps).env.mediaRoot = null
    const cookie = await s.claim()
    const add = () => s.request('/api/libraries', { body: { name: 'Films', kind: 'movies', folders: [films] }, cookie })
    const ask = async (address: string) => (await s.request(address, { cookie })).json()

    expect((await (await add()).json()).code).toBe('folder_closed')
    expect((await ask('/api/browse')).folders).toEqual([])

    open = [films]
    expect((await ask('/api/browse')).folders).toMatchObject([{ path: films }])
    expect((await ask(`/api/browse?path=${encodeURIComponent(films)}`)).crumbs).toHaveLength(2)
    const library = await (await add()).json()
    await s.deps.scanner.whenIdle()
    expect((await ask('/api/libraries'))[0]).toMatchObject({ files: 1, titles: 1, closedFolders: [] })

    open = []
    await s.request(`/api/libraries/${library.id}/scan`, { method: 'POST', cookie })
    await s.deps.scanner.whenIdle()
    expect((await ask('/api/libraries'))[0]).toMatchObject({ files: 1, titles: 1, closedFolders: [films], lastScanError: null })
  })
})

describe('a setup code an app on the same PC reads', () => {
  it('says when it was used', () => {
    let used = 0
    const code = new SetupCode('ABCD2345', () => used++)
    expect(code.matches('wrong')).toBe(false)
    expect(used).toBe(0)
    code.consume()
    expect(used).toBe(1)
    expect(code.active).toBe(false)
  })
})
