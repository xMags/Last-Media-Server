import { describe, expect, it } from 'vitest'
import { albumLink, episodeLink, filmLink } from '../src/library/links'
import { type Route, inviteToken, pathOf, resolve } from '../src/library/routes'

describe('links to the players', () => {
  it('names the file of a film', () => {
    const link = filmLink('tt1000001', 'Example000000009')
    expect(link).toBe('halo://play/movie/tt1000001?file=Example000000009')
    expect(filmLink('lms:abc', null)).toBe('halo://play/movie/lms:abc')
  })

  it('names the show of an episode', () => {
    const link = episodeLink('tt1000002:1:4', 'Example000000010')
    expect(link).toBe('halo://play/series/tt1000002?video=tt1000002:1:4&file=Example000000010')
    // A show the catalogue doesn't know has an id with a colon of its own.
    expect(episodeLink('lms:abc:0:12', null)).toBe('halo://play/series/lms:abc?video=lms:abc:0:12')
  })

  it('may start an album with a song', () => {
    expect(albumLink('Album1', 'Song2')).toBe('lastmusicplayer://play/album/Album1?track=Song2')
    expect(albumLink('Album1', null)).toBe('lastmusicplayer://play/album/Album1')
  })
})

describe('routes', () => {
  it('finds every page again from its own address', () => {
    const routes: Route[] = [
      { page: 'shelf', shelf: 'music' },
      { page: 'title', shelf: 'shows', id: 'Show1' },
      { page: 'naming', fileId: 'File1' },
      { page: 'wrongTitle', shelf: 'films', filmId: 'Film1' },
      { page: 'wrongTitle', shelf: 'videos', filmId: 'Clip1' },
      { page: 'server', section: 'outside' },
      { page: 'addon', id: 'Addon1' },
      { page: 'account' },
    ]
    for (const route of routes) expect(resolve(pathOf(route), 'owner')).toEqual(route)
  })

  it.each([
    ['/', '/films', '/films'],
    ['/libraries', '/server/libraries', '/films'],
    ['/attention', '/server/libraries', '/films'],
    ['/users', '/server/people', '/account'],
    ['/connect', '/server/people', '/account'],
    ['/addons', '/server/addons', '/films'],
    ['/addons/Addon1', '/server/addons/Addon1', '/films'],
    ['/linked', '/server/addons', '/films'],
    ['/linked/Addon1', '/server/addons/Addon1', '/films'],
    ['/outside', '/server/outside', '/films'],
    ['/settings', '/server/settings', '/account'],
    ['/nothing/here', '/films', '/films'],
  ])('leads %s to its new place', (path, owner, member) => {
    expect(resolve(path, 'owner')).toEqual({ moveTo: owner })
    expect(resolve(path, 'member')).toEqual({ moveTo: member })
  })

  it('keeps the pages of the owner from everyone else', () => {
    for (const path of ['/server', '/server/people', '/server/addons/Addon1', '/name/File1', '/films/Film1/name']) {
      expect(resolve(path, 'member'), path).toEqual({ moveTo: '/films' })
    }
  })

  it('never takes an address of the server', () => {
    const taken = /^\/(api|media|addon|v1|rest|halo|player|oidc|outside-check)(\/|$)|^\/music\/v1/
    const pages: Route[] = [{ page: 'shelf', shelf: 'music' }, { page: 'addon', id: 'a' }, { page: 'account' }]
    for (const page of pages) expect(pathOf(page)).not.toMatch(taken)
  })

  it('knows an invite link', () => {
    const token = 'a'.repeat(43)
    expect(inviteToken(`/invite/${token}`)).toBe(token)
    expect(inviteToken('/invite/short')).toBeNull()
  })
})
