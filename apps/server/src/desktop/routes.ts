import { createHash } from 'node:crypto'
import { type Context, Hono } from 'hono'
import { requireSession } from '../admin/middleware.js'
import { visibleLibraryIds } from '../auth/access.js'
import type { AppDeps, AppEnv } from '../context.js'
import { ApiError } from '../http/errors.js'
import { pictureResponse, titlePicture } from '../media/titlePictures.js'
import { albumCover } from '../music/catalog.js'
import { libraryAnswer } from './list.js'
import { type Viewer, albumPage, filmPage, findTitle, showPage } from './pages.js'
import { continueWatching } from './watching.js'

/**
 * The libraries for the desktop app: open to anyone signed in, and always only what that
 * person may see. A title of another library answers as if it weren't there.
 * Answers are described in answers.ts.
 */
export function desktopRoutes(deps: AppDeps) {
  const { db } = deps
  const app = new Hono<AppEnv>()
  app.use('*', requireSession(deps))

  const viewerOf = (c: Context<AppEnv>): Viewer => ({ user: c.get('user'), libraryIds: visibleLibraryIds(db, c.get('user')) })

  app.get('/', (c) => jsonUnlessSame(c, libraryAnswer(deps, viewerOf(c).libraryIds)))

  app.get('/watching', (c) => {
    const { user, libraryIds } = viewerOf(c)
    return jsonUnlessSame(c, continueWatching(db, user.id, libraryIds, deps.now()))
  })

  app.get('/films/:id', (c) => {
    const viewer = viewerOf(c)
    const film = findTitle(db, viewer, c.req.param('id'), 'movie')
    return c.json(orNotFound(film && filmPage(db, viewer, film), 'film'))
  })

  app.get('/shows/:id', (c) => {
    const viewer = viewerOf(c)
    const show = findTitle(db, viewer, c.req.param('id'), 'show')
    return c.json(orNotFound(show && showPage(deps, viewer, show), 'show'))
  })

  app.get('/albums/:id', (c) => c.json(orNotFound(albumPage(db, viewerOf(c), c.req.param('id')), 'album')))

  app.get('/pictures/titles/:id/:file', async (c) => {
    const title = orNotFound(findTitle(db, viewerOf(c), c.req.param('id')), 'picture')
    const picture = await titlePicture(deps, title, c.req.param('file'))
    // The app never fetches from anywhere but this server, so a picture not saved here is missing.
    return pictureResponse(c, orNotFound(picture && 'file' in picture ? picture : null, 'picture'))
  })

  app.get('/pictures/albums/:id/cover', async (c) => {
    const cover = await albumCover(db, viewerOf(c).libraryIds, c.req.param('id'), c.req.method, deps.env.mediaRoot)
    return orNotFound(cover, 'picture')
  })

  return app
}

/** The answer, or 304 without a body when the app already has this one. */
function jsonUnlessSame(c: Context, answer: unknown): Response {
  const body = JSON.stringify(answer)
  const etag = `"${createHash('sha256').update(body).digest('base64url').slice(0, 27)}"`
  const headers = { etag, 'cache-control': 'private, no-cache' }
  // A proxy that compresses the answer marks its tag as weak.
  const known = c.req.header('if-none-match')?.replace(/^W\//, '')
  if (known === etag) return c.body(null, 304, headers)
  return c.body(body, 200, { ...headers, 'content-type': 'application/json' })
}

function orNotFound<T>(found: T | null | undefined, what: string): T {
  if (!found) throw new ApiError(404, 'not_found', `That ${what} isn't in your libraries.`)
  return found
}
