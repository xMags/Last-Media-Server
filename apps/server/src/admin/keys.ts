import { type SQL, and, eq } from 'drizzle-orm'
import { Hono } from 'hono'
import { z } from 'zod'
import { SUBSONIC_KEY_PURPOSE, sealText } from '../auth/crypto.js'
import { generateKey } from '../auth/keys.js'
import { newPublicId } from '../auth/tokens.js'
import type { AppDeps, AppEnv } from '../context.js'
import { KEY_APPS, type KeyApp, accessKeys, users } from '../db/schema.js'
import { desktopSignIns, endDesktopSignIn } from '../desktop/signIns.js'
import { isHaloSignInKey } from '../halo/accountKey.js'
import { ApiError } from '../http/errors.js'
import { readJson } from '../http/validate.js'
import { requireOwner } from './middleware.js'

export const KeyLabel = z.string().trim().min(1).max(64)

const CreateBody = z.object({
  userId: z.string().min(1).max(64),
  label: KeyLabel,
  app: z.enum(KEY_APPS),
})

type KeyRow = typeof accessKeys.$inferSelect
type UserRow = typeof users.$inferSelect

/** Makes a key for `user`. The full key is returned once; the server keeps only its hash. */
export function insertKey(deps: Pick<AppDeps, 'db' | 'secret' | 'now'>, user: UserRow, label: string, app: KeyApp): { row: KeyRow; key: string } {
  const fresh = generateKey()
  const row = deps.db
    .insert(accessKeys)
    .values({
      publicId: newPublicId(),
      userId: user.id,
      label,
      app,
      keyHash: fresh.hash,
      last4: fresh.last4,
      // Subsonic token sign-in can only be checked against the plain key.
      secretEnc: app === 'subsonic' ? sealText(deps.secret, SUBSONIC_KEY_PURPOSE, fresh.key) : null,
      createdAt: deps.now(),
    })
    .returning()
    .get()
  return { row, key: fresh.key }
}

export function toDto(k: KeyRow, user: { publicId: string; name: string }) {
  return {
    id: k.publicId,
    label: k.label,
    app: k.app,
    user: { id: user.publicId, name: user.name },
    last4: k.last4,
    createdAt: k.createdAt.toISOString(),
    lastUsedAt: k.lastUsedAt?.toISOString() ?? null,
  }
}

/**
 * Disconnects one app. Deleting a key is enough for most: its hash can never match again and
 * its signed links stop verifying. Halo also holds a sign-in of its own, which would make a
 * new key on the next request, so that ends too; the desktop app holds only a sign-in.
 * `ofUserId` limits it to that person's own. False when there is no such app.
 */
export function disconnectApp(deps: Pick<AppDeps, 'db' | 'oidc'>, id: string, ofUserId?: number): boolean {
  const { db } = deps
  if (endDesktopSignIn(db, id, ofUserId)) return true
  const own: SQL | undefined = ofUserId === undefined ? undefined : eq(accessKeys.userId, ofUserId)
  const removed = db.delete(accessKeys).where(and(eq(accessKeys.publicId, id), own)).returning().get()
  if (!removed) return false
  if (isHaloSignInKey(removed)) {
    const user = db.select({ publicId: users.publicId }).from(users).where(eq(users.id, removed.userId)).get()
    if (user) deps.oidc.store.revokeAccount(user.publicId)
  }
  return true
}

export function keyRoutes(deps: AppDeps) {
  const { db } = deps
  const app = new Hono<AppEnv>()
  app.use('*', requireOwner(deps))

  app.get('/', (c) => {
    const rows = db
      .select({ key: accessKeys, user: { publicId: users.publicId, name: users.name } })
      .from(accessKeys)
      .innerJoin(users, eq(users.id, accessKeys.userId))
      .orderBy(accessKeys.createdAt)
      .all()
    return c.json([...rows.map((r) => toDto(r.key, r.user)), ...desktopSignIns(db, deps.now())])
  })

  /** The full key is in this response only; the server keeps just its hash. */
  app.post('/', async (c) => {
    const body = await readJson(c, CreateBody)
    const user = db.select().from(users).where(eq(users.publicId, body.userId)).get()
    if (!user) throw new ApiError(404, 'not_found', "That user doesn't exist.")
    const { row, key } = insertKey(deps, user, body.label, body.app)
    return c.json({ ...toDto(row, user), key }, 201)
  })

  app.delete('/:id', (c) => {
    if (!disconnectApp(deps, c.req.param('id'))) throw new ApiError(404, 'not_found', "That key doesn't exist.")
    return c.body(null, 204)
  })

  return app
}
