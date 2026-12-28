import { isUtf8 } from 'node:buffer'
import { createHash } from 'node:crypto'
import { and, eq, sql } from 'drizzle-orm'
import type { AppDeps } from '../context.js'
import { accessKeys, users } from '../db/schema.js'
import { SUBSONIC_KEY_PURPOSE, openText } from './crypto.js'
import { type UserRow, resolveKey } from './keys.js'
import { PASSWORD_MAX } from './password.js'
import type { PasswordCheck } from './passwordSignIn.js'
import { safeEqual, sha256Hex } from './tokens.js'

const INVALID: PasswordCheck = { ok: false, retryAfter: 0 }
const TOUCH_INTERVAL_MS = 60 * 1000

/** Subsonic clients submit their credentials on every request, including artwork and audio. */
export class SubsonicSignIn {
  private readonly pending = new Map<string, Promise<PasswordCheck>>()

  constructor(private readonly deps: Pick<AppDeps, 'db' | 'now' | 'secret' | 'passwordSignIn'>) {}

  async checkPassword(name: string, value: string, ip: string): Promise<PasswordCheck> {
    const password = decodePassword(value)
    if (!password || password.length > PASSWORD_MAX) return INVALID

    const { db, now } = this.deps
    const key = resolveKey(db, password, 'subsonic', now(), name)
    if (key) return { ok: true, user: key.user }

    // A burst of parallel requests for one library must not consume the whole address limit.
    // Share only identical checks while Argon2 runs. Never cache a completed sign-in.
    const request = sha256Hex(JSON.stringify([ip, name, password]))
    const pending = this.pending.get(request)
    if (pending) return pending

    const check = this.checkAccount(name, password, ip)
    this.pending.set(request, check)
    try {
      return await check
    } finally {
      this.pending.delete(request)
    }
  }

  /** A salted token can only be verified against a dedicated, recoverable Subsonic key. */
  checkToken(name: string, token: string, salt: string): UserRow | null {
    if (!/^[a-f0-9]{32}$/i.test(token)) return null
    const { db, secret, now } = this.deps
    const keys = db
      .select({ sealed: accessKeys.secretEnc })
      .from(accessKeys)
      .innerJoin(users, eq(users.id, accessKeys.userId))
      .where(and(eq(accessKeys.app, 'subsonic'), sql`lower(${users.name}) = lower(${name})`))
      .all()

    for (const { sealed } of keys) {
      const key = sealed && openText(secret, SUBSONIC_KEY_PURPOSE, sealed)
      if (!key) continue
      const expected = createHash('md5').update(key + salt).digest('hex')
      if (safeEqual(expected, token.toLowerCase())) {
        return resolveKey(db, key, 'subsonic', now(), name)?.user ?? null
      }
    }
    return null
  }

  private async checkAccount(name: string, password: string, ip: string): Promise<PasswordCheck> {
    const { db, passwordSignIn } = this.deps
    const checked = await passwordSignIn.check(name, password, ip)
    if (!checked.ok) return checked

    // The account, its password and its library permissions can all change during Argon2.
    const current = db.select().from(users).where(eq(users.id, checked.user.id)).get()
    if (!current || current.name !== checked.user.name) return INVALID
    if (current.passwordHash !== checked.user.passwordHash) return INVALID

    const now = this.deps.now()
    if (now.getTime() - (current.lastActiveAt?.getTime() ?? 0) >= TOUCH_INTERVAL_MS) {
      db.update(users).set({ lastActiveAt: now }).where(eq(users.id, current.id)).run()
    }
    return { ok: true, user: current }
  }
}

function decodePassword(value: string): string | null {
  if (!value.startsWith('enc:')) return value

  // Buffer.from silently truncates odd or malformed hex, which could leave a valid password.
  const hex = value.slice('enc:'.length)
  if (hex.length % 2 !== 0 || !/^[a-f0-9]+$/i.test(hex)) return null
  const bytes = Buffer.from(hex, 'hex')
  return isUtf8(bytes) ? bytes.toString('utf8') : null
}
