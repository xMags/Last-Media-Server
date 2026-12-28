import { and, eq, like } from 'drizzle-orm'
import { sha256Hex } from '../auth/tokens.js'
import type { Db } from '../db/client.js'
import { sessions, users } from '../db/schema.js'

/**
 * Sign-ins of the desktop app, for the lists of connected apps. The app signs in like the
 * console does, so each is a session; its User-Agent says it is the app, and on which PC:
 * `LastMediaServerDesktop/0.2.0 (STUDIO-PC)`, the name percent-encoded.
 */

const USER_AGENT = 'LastMediaServerDesktop/'
const PC_NAME = /^LastMediaServerDesktop\/\S+ \(([^()]{1,200})\)$/
const ID_PREFIX = 'desktop-'

export function desktopSignIns(db: Db, now: Date, userId?: number) {
  return readSignIns(db, userId)
    .filter(({ session }) => session.expiresAt > now)
    .map(({ session, user }) => ({
      id: publicIdOf(session.id),
      label: labelOf(session.userAgent),
      app: 'desktop' as const,
      user: { id: user.publicId, name: user.name },
      last4: '',
      createdAt: session.createdAt.toISOString(),
      lastUsedAt: session.lastSeenAt.toISOString(),
    }))
}

/** Signs one PC out. False when there is no such sign-in, or it isn't this person's. */
export function endDesktopSignIn(db: Db, id: string, userId?: number): boolean {
  if (!id.startsWith(ID_PREFIX)) return false
  const found = readSignIns(db, userId).find(({ session }) => publicIdOf(session.id) === id)
  if (!found) return false
  return db.delete(sessions).where(eq(sessions.id, found.session.id)).run().changes > 0
}

function readSignIns(db: Db, userId: number | undefined) {
  return db
    .select({ session: sessions, user: { publicId: users.publicId, name: users.name } })
    .from(sessions)
    .innerJoin(users, eq(users.id, sessions.userId))
    .where(and(like(sessions.userAgent, `${USER_AGENT}%`), userId === undefined ? undefined : eq(sessions.userId, userId)))
    .orderBy(sessions.createdAt)
    .all()
}

/** The stored id is what a session is looked up by, so lists carry only a hash of it. */
const publicIdOf = (sessionId: string) => ID_PREFIX + sha256Hex(`desktop-sign-in:${sessionId}`).slice(0, 16)

function labelOf(userAgent: string | null): string {
  const encoded = PC_NAME.exec(userAgent ?? '')?.[1]
  if (!encoded) return 'Desktop app'
  try {
    return `Desktop app on ${decodeURIComponent(encoded)}`
  } catch {
    return 'Desktop app'
  }
}
