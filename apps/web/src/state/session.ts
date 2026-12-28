import { ApiError, get, onConnection, send } from '../api/client'
import type { Me } from '../api/types'
import { Store, useStore } from './store'

const RETRY_MS = 3000
const NAME_KEY = 'lms-name'

export type Session =
  | { kind: 'starting' }
  /** The page has just been opened and there is no server to ask. */
  | { kind: 'unreachable' }
  | { kind: 'setup' }
  | { kind: 'signedOut'; hasEnded: boolean }
  | { kind: 'signedIn'; me: Me }

const session = new Store<Session>({ kind: 'starting' })
/** Whether the server stopped answering while someone is signed in. */
const away = new Store(false)

export const useSession = () => useStore(session)
export const useIsAway = () => useStore(away)

/** The person signed in. Only for what is shown to someone who is. */
export function useMe(): Me {
  const now = useSession()
  if (now.kind !== 'signedIn') throw new Error('Nobody is signed in.')
  return now.me
}

/** Finds out where things stand, and follows the connection from then on. */
export function startSession(): () => void {
  const stopListening = onConnection((event) => {
    if (event === 'signedOut') return endSession()
    if (session.get().kind === 'signedIn') away.set(event === 'unreachable')
  })
  const retrying = setInterval(() => {
    if (session.get().kind === 'unreachable') void readSession()
    if (away.get()) void readMe()
  }, RETRY_MS)
  void readSession()

  return () => {
    stopListening()
    clearInterval(retrying)
  }
}

export async function signIn(name: string, password: string): Promise<void> {
  begin(await send<Me>('POST', '/auth/login', { name, password }))
}

export async function setUp(code: string, name: string, password: string): Promise<void> {
  begin(await send<Me>('POST', '/setup/claim', { code, name, password }))
}

export async function signOut(): Promise<void> {
  await send('POST', '/auth/logout')
  away.set(false)
  session.set({ kind: 'signedOut', hasEnded: false })
}

/** The name used last in this browser, so that only the password has to be typed. */
export function lastName(): string {
  try {
    return localStorage.getItem(NAME_KEY) ?? ''
  } catch {
    return ''
  }
}

async function readSession(): Promise<void> {
  try {
    const { claimed } = await get<{ claimed: boolean }>('/setup')
    if (!claimed) return session.set({ kind: 'setup' })
    await readMe()
  } catch {
    session.set({ kind: 'unreachable' })
  }
}

async function readMe(): Promise<void> {
  try {
    const me = await get<Me>('/auth/me')
    // Asking again while the server is away changes nothing about who is signed in.
    if (session.get().kind !== 'signedIn') begin(me)
  } catch (error) {
    if (error instanceof ApiError && error.isUnreachable) {
      if (session.get().kind !== 'signedIn') throw error
      return
    }
    if (session.get().kind !== 'signedIn') session.set({ kind: 'signedOut', hasEnded: false })
  }
}

function begin(me: Me) {
  try {
    localStorage.setItem(NAME_KEY, me.name)
  } catch {
    // Storage is blocked: the name has to be typed again next time.
  }
  away.set(false)
  session.set({ kind: 'signedIn', me })
}

function endSession() {
  if (session.get().kind !== 'signedIn') return
  away.set(false)
  session.set({ kind: 'signedOut', hasEnded: true })
}
