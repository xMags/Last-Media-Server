import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import { loadEnv } from '../src/config/env.js'
import { AppFolderAccess } from '../src/library/folderAccess.js'
import { resolveMediaFolder } from '../src/library/folders.js'
import { Refusals } from '../src/library/refusals.js'

const cleanups: Array<() => void> = []
afterEach(() => {
  while (cleanups.length) cleanups.pop()?.()
})

function folders() {
  const dir = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), 'lms-access-')))
  cleanups.push(() => fs.rmSync(dir, { recursive: true, force: true }))
  const [open, closed] = [path.join(dir, 'open'), path.join(dir, 'closed')]
  fs.mkdirSync(path.join(open, 'films'), { recursive: true })
  fs.mkdirSync(closed)
  const file = path.join(dir, 'allowed.json')
  const renewed: string[] = []
  const access = new AppFolderAccess(file, { renewFolder: async (folder) => void renewed.push(folder) })
  const allow = (list: string[]) => fs.writeFileSync(file, JSON.stringify({ folders: list, tunnelId: null }))
  return { dir, open, closed, access, allow, renewed }
}

describe('folders opened in the app', () => {
  it('are none until the app has written them down', () => {
    const { access, allow, open } = folders()
    expect(access.openFolders()).toEqual([])
    allow([open])
    expect(access.openFolders()).toEqual([open])
  })

  it('are the only ones a library can have, with all that is in them', async () => {
    const { access, allow, open, closed, dir } = folders()
    allow([open])
    const resolve = (folder: string) => resolveMediaFolder(null, folder, access.openFolders())
    expect(await resolve(path.join(open, 'films'))).toBe(path.join(open, 'films'))
    for (const folder of [closed, dir, `${open}2`, path.join(open, '..', 'closed')]) {
      await expect(resolve(folder)).rejects.toMatchObject({ code: 'folder_closed' })
    }
  })

  it('are opened again once per scan when something in them is refused', async () => {
    const { access, allow, open, renewed } = folders()
    allow([open])
    const refusals = new Refusals(access)
    expect(await refusals.canRead(path.join(open, 'missing.mkv'), open)).toBe(false)
    expect(renewed).toEqual([])
    await access.renew(path.join(open, 'films'))
    expect(renewed).toEqual([open])
  })
})

describe('the environment of the box', () => {
  it('comes whole or not at all', () => {
    expect(loadEnv({ LMS_CONFIG_DIR: os.tmpdir() }).box).toBeNull()
    const box = { LMS_DOOR: '\\\\.\\pipe\\LOCAL\\door', LMS_ALLOWED_FILE: 'C:\\allowed.json' }
    expect(loadEnv({ LMS_CONFIG_DIR: os.tmpdir(), ...box }).box).toEqual({ door: box.LMS_DOOR, allowedFile: box.LMS_ALLOWED_FILE })
    expect(() => loadEnv({ LMS_CONFIG_DIR: os.tmpdir(), LMS_DOOR: 'x' })).toThrow(/belong together/)
  })
})
