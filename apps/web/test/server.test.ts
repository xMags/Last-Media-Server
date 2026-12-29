import { describe, expect, it } from 'vitest'
import type { FolderCounts, LinkedService, OutsideView, ScanProgress, User } from '../src/api/types'
import { brings, cataloguesByType, homeRows, movedTo, statusOf } from '../src/library/addons'
import { appAddress, keyDetails, keyHint } from '../src/library/apps'
import { isToday } from '../src/library/dates'
import { hereToday, storage } from '../src/library/glance'
import { holds, shortPath, takenBy, withFolder } from '../src/library/folders'
import { domainHere, domainOf, pausedLine, proxyTarget, recordName } from '../src/library/outside'
import { accessAfter, accessLine, signInState } from '../src/library/people'
import { scanLine, scanState } from '../src/library/scans'
import {
  addonsStatus,
  librariesStatus,
  outsideStatus,
  peopleStatus,
  settingsStatus,
} from '../src/library/serverStatus'
import { holdings } from '../src/library/words'

describe('the boxes below the list of the Server pages', () => {
  it('adds up each kind of media, whichever library it is in', () => {
    const none = { movies: 0, shows: 0, videos: 0, music: 0 }
    const libraries = [
      { bytesByKind: { ...none, music: 5 } },
      { bytesByKind: { ...none, movies: 100, shows: 40 } },
      { bytesByKind: { ...none, movies: 20 } },
    ]
    expect(storage(libraries)).toEqual([
      { shelf: 'films', bytes: 120 },
      { shelf: 'shows', bytes: 40 },
      { shelf: 'music', bytes: 5 },
    ])
    expect(storage([])).toEqual([])
  })

  it('puts the last one here first', () => {
    const now = new Date(2026, 11, 28, 15, 30)
    const at = (day: number, hour: number) => new Date(2026, 11, day, hour).toISOString()
    const people = [
      { name: 'Earlier', lastActiveAt: at(28, 9) },
      { name: 'Never', lastActiveAt: null },
      { name: 'Last week', lastActiveAt: at(21, 9) },
      { name: 'Later', lastActiveAt: at(28, 14) },
    ]
    expect(hereToday(people, now).map((person) => person.name)).toEqual(['Later', 'Earlier'])
  })
})

describe('folders of a library', () => {
  const counts: FolderCounts = { videos: 0, audio: 0, episodes: 0, bytes: 0, complete: true }

  it('says what a folder holds', () => {
    expect(holds(counts)).toBe('No videos or music')
    expect(holds({ ...counts, complete: false })).toBe('Large folder')
    expect(holds({ ...counts, videos: 1 })).toMatch(/^1 video/)
    expect(holds({ ...counts, videos: 1200, complete: false })).toContain('+ videos')
  })

  it('keeps a folder and the one inside it apart', () => {
    expect(withFolder(['/media/films/new'], '/media/films')).toEqual(['/media/films'])
    expect(withFolder(['/media/films'], '/media/films/new')).toEqual(['/media/films/new'])
    expect(withFolder(['D:\\Films'], 'D:\\Films2')).toEqual(['D:\\Films', 'D:\\Films2'])
  })

  it('knows which folders belong to another library', () => {
    const library = { id: 'Films1', name: 'Films' }
    expect(takenBy({ library, holds: [] }, null)).toBe('In Films')
    expect(takenBy({ library, holds: ['Films1'] }, 'Films1')).toBeNull()
    expect(takenBy({ library: null, holds: ['Films1'] }, null)).toBe('Holds a library')
  })

  it('shortens a path from its start', () => {
    expect(shortPath('/media/films', '/media')).toBe('films')
    expect(shortPath('D:\\Video\\Films\\New', '')).toBe('…\\Films\\New')
  })
})

describe('scans', () => {
  const scan = (changes: Partial<ScanProgress>): ScanProgress => ({
    libraryId: 'Films1',
    libraryName: 'Films',
    phase: 'files',
    done: 48,
    total: 132,
    startedAt: '',
    ...changes,
  })

  it('says how far a scan is', () => {
    expect(scanLine({ name: 'Films', scan: scan({}) })).toBe('Scanning Films, 48 of 132 files')
    expect(scanState({ scan: scan({ total: null }) })).toEqual({ doing: 'Scanning', soFar: '48 files' })
    expect(scanState({ scan: scan({ phase: 'metadata' }) })).toEqual({
      doing: 'Fetching details',
      soFar: '48 of 132',
    })
    expect(scanState({ scan: 'queued' })).toEqual({ doing: 'Waiting', soFar: null })
    expect(scanLine({ name: 'Films', scan: 'queued' })).toBeNull()
  })

  it('leaves out what there is none of', () => {
    const none = {
      films: 0, shows: 0, episodes: 0, videos: 0, albums: 0, tracks: 0, bytes: 0, users: 1, activeToday: 0, attention: 0,
    }
    expect(holdings({ ...none, films: 1, videos: 2, tracks: 12 })).toBe('1 film · 2 videos · 12 songs')
  })
})

describe('people', () => {
  const libraries = [{ id: 'a' }, { id: 'b' }, { id: 'c' }]

  it('ends seeing everything once a library is taken away', () => {
    const everything = { allLibraries: true, libraryIds: [] }
    expect(accessAfter(everything, libraries, 'b', false)).toEqual({ allLibraries: false, libraryIds: ['a', 'c'] })
    const one = { allLibraries: false, libraryIds: ['a'] }
    expect(accessAfter(one, libraries, 'b', true).libraryIds).toEqual(['a', 'b'])
    expect([accessLine(everything, libraries), accessLine(one, libraries)]).toEqual(['All', '1 of 3'])
  })

  it('says how far someone is with signing in', () => {
    const member = { role: 'member', passwordSet: false, inviteExpiresAt: null } as User
    expect(signInState(member)).toBe('No password yet, keys only')
    expect(signInState({ ...member, passwordSet: true })).toBeNull()
    expect(signInState({ ...member, role: 'owner' })).toBe('Owner')
  })

  it('counts a day from midnight', () => {
    const now = new Date(2026, 5, 2, 0, 10)
    expect(isToday(new Date(2026, 5, 2, 0, 1).toISOString(), now)).toBe(true)
    expect(isToday(new Date(2026, 5, 1, 23, 59).toISOString(), now)).toBe(false)
  })
})

describe('connecting apps', () => {
  it('gives each app its own address', () => {
    expect(appAddress('halo', 'https://media.example.com/')).toBe('https://media.example.com/halo')
    expect(appAddress('subsonic', 'https://media.example.com')).toBe('https://media.example.com')
  })

  it('puts the key into the address of the add-on', () => {
    const origins = { here: 'http://192.0.2.4:4810', outside: 'https://media.example.com' }
    expect(keyDetails('halo', 'lms_key', 'Ada', origins).map((detail) => detail.text)).toEqual([
      'https://media.example.com/addon/lms_key/manifest.json',
      'http://192.0.2.4:4810/addon/lms_key/manifest.json',
    ])
    expect([keyHint('3f9a'), keyHint('')]).toEqual(['lms_••••3f9a', 'Signed in'])
  })
})

describe('add-ons', () => {
  const service = (addon: Partial<NonNullable<LinkedService['addon']>>, hideCatalogs = false) =>
    ({
      kind: 'addon',
      hideCatalogs,
      addon: { types: [], resources: [], abilities: [], catalogs: [], ...addon },
    }) as unknown as LinkedService

  it('says what one brings', () => {
    const catalogs = [
      { type: 'movie', name: 'Popular' },
      { type: 'series', name: 'Popular' },
    ]
    const both = { resources: ['catalog', 'stream'], catalogs }
    expect(brings(service(both))).toBe('2 catalogues · Streams')
    expect(brings(service(both, true))).toBe('2 catalogues, not on Home · Streams')
    expect(cataloguesByType(service(both)).map(({ type }) => type)).toEqual(['Films', 'Shows'])
    expect([homeRows(service(both)), homeRows(service({ abilities: ['search'] }))]).toEqual(['catalogues', null])
    expect(statusOf({ status: 'online' })).toBe('Working')
  })

  it('moves one within the list', () => {
    expect(movedTo(['a', 'b', 'c'], 'c', 0)).toEqual(['c', 'a', 'b'])
    expect(movedTo(['a', 'b', 'c'], 'a', 9)).toEqual(['b', 'c', 'a'])
    expect(movedTo(['a', 'b', 'c'], 'a', -1)).toBeNull()
  })
})

describe('outside access', () => {
  const at = (origin: string) => new URL(origin)

  it('tells a domain from an address at home', () => {
    expect(domainHere(at('https://media.example.com'))).toBe('https://media.example.com')
    for (const home of ['http://192.0.2.4:4810', 'http://localhost:4810', 'http://server.local', 'http://[::1]:4810']) {
      expect(domainHere(at(home))).toBeNull()
    }
    expect(domainOf(' https://Media.Example.com/films?x ')).toBe('media.example.com')
    expect([recordName('tv.example.com'), recordName('example.com')]).toEqual(['tv', 'media'])
  })

  it('sends a proxy to the port the page was opened at', () => {
    expect(proxyTarget('docker', 4810, at('http://192.0.2.4:8080'))).toBe('host.docker.internal:8080')
    expect(proxyTarget('other', 4810, at('http://192.0.2.4:8080'))).toBe('192.0.2.4:8080')
    expect(proxyTarget('host', 4810, at('https://media.example.com'))).toBe('localhost:4810')
  })

  it('names a way that is set up but not in use', () => {
    const view = (changes: object) =>
      ({ mode: 'off', saved: { tunnel: '', proxy: '' }, tunnel: { tokenSet: false }, ...changes }) as OutsideView
    expect(pausedLine(view({}), 'tunnel')).toBeNull()
    expect(pausedLine(view({ tunnel: { tokenSet: true } }), 'tunnel')).toBe('Paused')
    const proxied = { saved: { tunnel: '', proxy: 'https://media.example.com' } }
    expect(pausedLine(view(proxied), 'proxy')).toBe('Paused, media.example.com')
    expect(pausedLine(view({ ...proxied, mode: 'proxy' }), 'proxy')).toBeNull()
  })
})

describe('the list of the Server pages', () => {
  const library = { scan: null, closedFolders: [], lastScanError: null, titles: 1200 }
  const text = (answer: { text: string; tone: string }) => `${answer.text}, ${answer.tone}`

  it('says what matters most about the libraries', () => {
    const failed = { ...library, lastScanError: 'Folder not found' }
    expect(text(librariesStatus([], 0))).toBe('None yet, plain')
    expect(text(librariesStatus([library], 0))).toBe('1,200 titles, plain')
    expect(text(librariesStatus([library], 2))).toBe('2 files need a name, waiting')
    expect(text(librariesStatus([library, failed], 2))).toBe('Last scan failed, failing')
    const closed = { ...failed, closedFolders: ['D:\\Films'] }
    expect(text(librariesStatus([library, closed], 2))).toBe('Needs your permission, waiting')
    expect(text(librariesStatus([{ ...failed, scan: 'queued' }], 2))).toBe('Scanning, plain')
  })

  it('counts people, apps and the add-ons in use', () => {
    const working = { enabled: true, status: 'online' } as const
    const failing = { enabled: true, status: 'error' } as const
    // One that is off may still carry its last failure.
    const off = { enabled: false, status: 'error' } as const
    expect(settingsStatus('0.2.5').text).toBe('Version 0.2.5')
    expect(peopleStatus(1, 0).text).toBe('1 person')
    expect(peopleStatus(3, 5).text).toBe('3 people · 5 apps')
    expect(text(addonsStatus([]))).toBe('None yet, plain')
    expect(text(addonsStatus([off]))).toBe('All off, plain')
    expect(text(addonsStatus([working, off]))).toBe('1 on, plain')
    expect(text(addonsStatus([working, failing]))).toBe('1 not responding, failing')
  })

  it('says how the server is reached', () => {
    const url = 'https://media.example.com'
    const status = (
      mode: OutsideView['mode'],
      state: OutsideView['tunnel']['state'],
      outsideUrl: string,
      isAllowed = true,
    ) =>
      outsideStatus({
        mode,
        outsideUrl,
        saved: { tunnel: '', proxy: '' },
        tunnel: { state, error: null, since: null, tokenSet: state !== 'off', tunnelId: null, isAllowed },
        port: 4810,
      }).text
    expect(status('off', 'connected', url)).toBe('Home network only')
    expect(status('tunnel', 'off', '')).toBe('Not set up yet')
    expect(status('tunnel', 'connected', '')).toBe('Not set up yet')
    expect(status('tunnel', 'starting', url)).toBe('Connecting')
    expect(status('tunnel', 'retrying', url)).toBe('Not connected')
    expect(status('tunnel', 'failed', url)).toBe("Can't start")
    expect(status('tunnel', 'connected', url)).toBe('media.example.com')
    expect(status('tunnel', 'retrying', url, false)).toBe('Needs your permission')
    // A tunnel that is kept but not in use says nothing.
    expect(status('proxy', 'failed', url)).toBe('media.example.com')
  })
})
