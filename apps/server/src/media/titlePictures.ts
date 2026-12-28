import fs from 'node:fs'
import { and, eq } from 'drizzle-orm'
import type { Context } from 'hono'
import type { AppDeps } from '../context.js'
import { episodes, type titles } from '../db/schema.js'
import { stillSourceFor } from './stills.js'

const DAY_SEC = 24 * 60 * 60

/** A picture saved on this server, or where the catalogue keeps it when it couldn't be saved. */
type TitlePicture = { file: string; type: string; size: number; maxAgeSec: number } | { elsewhere: string }

/**
 * One of a title's pictures by file name: `poster.jpg`, `background.jpg`, `s1e2.jpg` for an
 * episode, and `frame.jpg` or `frame-wide.jpg` from the title's own video, for titles without
 * catalogue artwork. Saved on first request. The caller checks who may see the title.
 */
export async function titlePicture(
  deps: Pick<AppDeps, 'db' | 'artwork' | 'stills'>,
  title: typeof titles.$inferSelect,
  name: string,
): Promise<TitlePicture | null> {
  if (name === 'frame.jpg' || name === 'frame-wide.jpg') {
    const video = stillSourceFor(deps.db, title.id)
    const still = video ? await deps.stills.get(video, name === 'frame.jpg' ? 'poster' : 'wide') : null
    // Kept for less time than catalogue art: the file behind it can change under the same address.
    return still && { ...still, type: 'image/jpeg', maxAgeSec: DAY_SEC }
  }
  const source = artworkSource(deps, title, name)
  if (!source) return null
  const saved = await deps.artwork.get(source)
  if (saved) return { ...saved, maxAgeSec: 7 * DAY_SEC }
  return /^https?:\/\//i.test(source) ? { elsewhere: source } : null
}

export function pictureResponse(c: Context, picture: Exclude<TitlePicture, { elsewhere: string }>): Response {
  const headers = {
    'content-type': picture.type,
    'content-length': String(picture.size),
    'cache-control': `private, max-age=${picture.maxAgeSec}`,
    'x-content-type-options': 'nosniff',
  }
  if (c.req.method === 'HEAD') return c.body(null, 200, headers)
  return c.body(new Uint8Array(fs.readFileSync(picture.file)), 200, headers)
}

function artworkSource(deps: Pick<AppDeps, 'db'>, title: typeof titles.$inferSelect, name: string): string | null {
  if (name === 'poster.jpg') return title.poster
  if (name === 'background.jpg') return title.background
  const numbers = /^s(\d{1,4})e(\d{1,4})\.jpg$/.exec(name)
  if (!numbers) return null
  const [season, episode] = [Number(numbers[1]), Number(numbers[2])]
  const row = deps.db
    .select({ thumbnail: episodes.thumbnail })
    .from(episodes)
    .where(and(eq(episodes.titleId, title.id), eq(episodes.season, season), eq(episodes.episode, episode)))
    .get()
  return row?.thumbnail ?? null
}
