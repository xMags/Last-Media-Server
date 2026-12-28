import type { Role } from '../api/types'
import { SHELVES, type Shelf } from './titles'

/** Invite links: /invite/<32 random bytes, base64url>. */
const INVITE_PATH = /^\/invite\/([A-Za-z0-9_-]{43})\/?$/

export const SERVER_PAGES = ['libraries', 'people', 'addons', 'outside', 'settings'] as const
export type ServerPage = (typeof SERVER_PAGES)[number]

/** The shelves whose titles have a film's page. */
export type FilmShelf = Extract<Shelf, 'films' | 'videos'>

/** A page of the app. Ids are the server's public ones. */
export type Route =
  | { page: 'shelf'; shelf: Shelf }
  | { page: 'title'; shelf: Shelf; id: string }
  | { page: 'naming'; fileId: string }
  | { page: 'wrongTitle'; shelf: FilmShelf; filmId: string }
  | { page: 'server'; section: ServerPage }
  | { page: 'addon'; id: string }
  | { page: 'account' }

const HOME = '/films'
export const ACCOUNT = '/account'

/** Where the addresses of older versions lead: the owner's place, and everyone else's. */
const MOVED: Record<string, { owner: string; member: string }> = {
  '': { owner: HOME, member: HOME },
  libraries: { owner: '/server/libraries', member: HOME },
  attention: { owner: '/server/libraries', member: HOME },
  users: { owner: '/server/people', member: ACCOUNT },
  connect: { owner: '/server/people', member: ACCOUNT },
  addons: { owner: '/server/addons', member: HOME },
  linked: { owner: '/server/addons', member: HOME },
  outside: { owner: '/server/outside', member: HOME },
  settings: { owner: '/server/settings', member: ACCOUNT },
}
/** Pages of one add-on, which keep its id. */
const WITH_ADDON = ['addons', 'linked']

export function pathOf(route: Route): string {
  switch (route.page) {
    case 'shelf':
      return `/${route.shelf}`
    case 'title':
      return `/${route.shelf}/${route.id}`
    case 'naming':
      return `/name/${route.fileId}`
    case 'wrongTitle':
      return `/${route.shelf}/${route.filmId}/name`
    case 'server':
      return `/server/${route.section}`
    case 'addon':
      return `/server/addons/${route.id}`
    case 'account':
      return ACCOUNT
  }
}

/** The page at an address, or where to go instead when there is none for this person. */
export function resolve(path: string, role: Role): Route | { moveTo: string } {
  const parts = path.split('/').filter(Boolean)
  const route = routeAt(parts)
  if (route && (role === 'owner' || !isForOwner(route))) return route
  if (route) return { moveTo: HOME }

  const [first = '', id] = parts
  if (id && role === 'owner' && WITH_ADDON.includes(first)) return { moveTo: `/server/addons/${id}` }
  return { moveTo: MOVED[first]?.[role] ?? HOME }
}

/** The token of an invite link, which needs no sign-in. */
export function inviteToken(path: string): string | null {
  return INVITE_PATH.exec(path)?.[1] ?? null
}

function routeAt(parts: string[]): Route | null {
  const [first, second, third] = parts
  if (parts.length === 1 && first === 'account') return { page: 'account' }
  if (parts.length === 2 && first === 'name') return { page: 'naming', fileId: second! }
  if (first === 'server') return serverRoute(parts)

  const shelf = SHELVES.find((shelf) => shelf === first)
  if (!shelf) return null
  if (parts.length === 1) return { page: 'shelf', shelf }
  if (parts.length === 2) return { page: 'title', shelf, id: second! }
  if ((shelf === 'films' || shelf === 'videos') && parts.length === 3 && third === 'name') {
    return { page: 'wrongTitle', shelf, filmId: second! }
  }
  return null
}

function serverRoute([, name, id, ...more]: string[]): Route | null {
  if (more.length > 0) return null
  if (name === undefined) return { page: 'server', section: 'libraries' }
  if (name === 'addons' && id) return { page: 'addon', id }
  const section = SERVER_PAGES.find((section) => section === name)
  return section && !id ? { page: 'server', section } : null
}

function isForOwner({ page }: Route): boolean {
  return page === 'server' || page === 'addon' || page === 'naming' || page === 'wrongTitle'
}
