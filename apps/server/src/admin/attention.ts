import { and, desc, eq, inArray } from 'drizzle-orm'
import { Hono } from 'hono'
import { z } from 'zod'
import { newPublicId } from '../auth/tokens.js'
import type { AppDeps, AppEnv } from '../context.js'
import { libraries, mediaFiles, titles } from '../db/schema.js'
import { ApiError } from '../http/errors.js'
import { readJson } from '../http/validate.js'
import { numberEpisodes } from '../library/episodesInFilms.js'
import { guessTitle, isVideo } from '../library/videos.js'
import { pictureResponse } from '../media/titlePictures.js'
import { CandidatePosters } from '../metadata/candidatePosters.js'
import { MetadataUnavailable } from '../metadata/provider.js'
import { requireOwner } from './middleware.js'

type LibraryRow = typeof libraries.$inferSelect
type FileRow = typeof mediaFiles.$inferSelect
type TitleRow = typeof titles.$inferSelect

/** A catalogue outage becomes a clear "try again" instead of a failed request. */
async function catalogue<T>(ask: () => Promise<T>): Promise<T> {
  try {
    return await ask()
  } catch (err) {
    if (err instanceof MetadataUnavailable) throw new ApiError(503, 'catalogue_down', "The catalogue can't be reached right now. Try again in a minute.")
    throw err
  }
}

const MatchBody = z.object({
  imdbId: z.string().regex(/^tt\d{5,10}$/, 'Pick a result from the list.'),
  season: z.number().int().min(0).max(999).optional(),
  episode: z.number().int().min(0).max(9999).optional(),
  episodeEnd: z.number().int().min(0).max(9999).optional(),
})

export function attentionRoutes(deps: AppDeps) {
  const { db } = deps
  const app = new Hono<AppEnv>()
  app.use('*', requireOwner(deps))

  const findFile = (publicId: string) => {
    const row = db
      .select({ file: mediaFiles, library: libraries, title: titles })
      .from(mediaFiles)
      .innerJoin(libraries, eq(libraries.id, mediaFiles.libraryId))
      .leftJoin(titles, eq(titles.id, mediaFiles.titleId))
      .where(eq(mediaFiles.publicId, publicId))
      .get()
    if (!row) throw new ApiError(404, 'not_found', "That file isn't in a library any more.")
    return row
  }

  /**
   * The title with this id. A library of films may hold shows too, and the catalogue of films
   * has other titles under the ids of some shows, so what the file is taken for is asked first.
   */
  const findById = async (library: LibraryRow, file: FileRow, title: TitleRow | null, { imdbId, episode }: z.infer<typeof MatchBody>) => {
    if (library.kind === 'shows') return deps.metadata.get('show', imdbId)
    const isEpisode = episode !== undefined || title?.type === 'show' || guessTitle(db, library, file.path)?.type === 'show'
    const [first, second] = isEpisode ? (['show', 'movie'] as const) : (['movie', 'show'] as const)
    return (await deps.metadata.get(first, imdbId)) ?? deps.metadata.get(second, imdbId)
  }

  app.get('/', (c) => {
    const status = c.req.query('status') === 'ignored' ? 'ignored' : 'unmatched'
    const rows = db
      .select({ file: mediaFiles, library: libraries, title: titles })
      .from(mediaFiles)
      .innerJoin(libraries, eq(libraries.id, mediaFiles.libraryId))
      .leftJoin(titles, eq(titles.id, mediaFiles.titleId))
      .where(eq(mediaFiles.status, status))
      .orderBy(desc(mediaFiles.addedAt))
      .limit(1000)
      .all()
    return c.json(
      rows.map((r) => ({
        id: r.file.publicId,
        path: r.file.path,
        sizeBytes: r.file.size,
        library: { id: r.library.publicId, name: r.library.name, kind: r.library.kind },
        problem: r.file.problem,
        guess: r.title
          ? { kind: r.title.type === 'show' ? 'show' : 'film', name: r.title.name, year: r.title.year, imdbId: r.title.imdbId, season: r.file.season, episode: r.file.episode }
          : null,
      })),
    )
  })

  /**
   * Applies a catalogue match to the file's title, so every file of that title
   * is fixed at once. If the library already has a title with that id, the two
   * are merged.
   */
  app.post('/:id/match', async (c) => {
    const body = await readJson(c, MatchBody)
    const { file, library, title } = findFile(c.req.param('id'))
    if (library.kind === 'music') throw new ApiError(400, 'wrong_kind', 'Music is matched from its tags.')
    if (library.kind === 'videos') throw new ApiError(400, 'wrong_kind', 'Videos keep the names of their files.')
    const detail = await catalogue(() => findById(library, file, title, body))
    if (!detail) throw new ApiError(404, 'not_in_catalogue', "That title couldn't be found. Try another result.")

    const { type } = detail
    const existing = db
      .select()
      .from(titles)
      .where(and(eq(titles.libraryId, library.id), eq(titles.type, type), eq(titles.imdbId, body.imdbId)))
      .get()

    // One file of a show that is a film leaves the show; its other episodes stay.
    const ownTitleId = title?.type === 'show' && type === 'movie' ? null : file.titleId
    let titleId: number
    if (title && ownTitleId && (isVideo(title) || title.type !== type)) {
      titleId = deps.scanner.nameVideo(library, title, detail)
    } else if (ownTitleId && (!existing || existing.id === ownTitleId)) {
      titleId = ownTitleId
    } else if (ownTitleId && existing) {
      // Merge: keep the file's title (it holds the name key future scans look for).
      titleId = ownTitleId
      db.update(mediaFiles).set({ titleId }).where(eq(mediaFiles.titleId, existing.id)).run()
      db.delete(titles).where(eq(titles.id, existing.id)).run()
    } else if (existing) {
      titleId = existing.id
    } else {
      titleId = db
        .insert(titles)
        .values({ publicId: newPublicId(), libraryId: library.id, type, matchKey: `imdb:${body.imdbId}`, name: detail.name, year: detail.year, addedAt: deps.now() })
        .returning({ id: titles.id })
        .get().id
    }

    deps.scanner.applyDetail(titleId, detail)
    db.update(titles).set({ manual: true, metaCheckedAt: deps.now() }).where(eq(titles.id, titleId)).run()

    const episode = body.episode ?? file.episode
    const needsEpisode = type === 'show' && episode === null
    db.update(mediaFiles)
      .set({
        titleId,
        manual: true,
        ...(type === 'show'
          ? {
              season: body.season ?? file.season ?? 1,
              episode,
              episodeEnd: body.episodeEnd ?? (body.episode !== undefined ? body.episode : file.episodeEnd),
            }
          : { season: null, episode: null, episodeEnd: null }),
        status: needsEpisode ? 'unmatched' : 'matched',
        problem: needsEpisode ? 'Episode number missing' : null,
      })
      .where(eq(mediaFiles.id, file.id))
      .run()
    numberEpisodes(db, library)
    deps.scanner.refreshStatuses(library.id)
    // A title left without files after a move.
    deps.scanner.removeEmptyTitles(library.id)
    return c.body(null, 204)
  })

  app.post('/:id/ignore', (c) => {
    const { file } = findFile(c.req.param('id'))
    db.update(mediaFiles).set({ status: 'ignored' }).where(eq(mediaFiles.id, file.id)).run()
    return c.body(null, 204)
  })

  app.post('/:id/unignore', (c) => {
    const { file } = findFile(c.req.param('id'))
    db.update(mediaFiles)
      .set({ status: file.problem ? 'unmatched' : 'matched' })
      .where(and(eq(mediaFiles.id, file.id), inArray(mediaFiles.status, ['ignored'])))
      .run()
    deps.scanner.refreshStatuses(file.libraryId)
    return c.body(null, 204)
  })

  return app
}

const POSTER_MAX_AGE_SEC = 24 * 60 * 60

export function metadataRoutes(deps: AppDeps) {
  const app = new Hono<AppEnv>()
  const posters = new CandidatePosters()
  app.use('*', requireOwner(deps))
  app.get('/search', async (c) => {
    const q = (c.req.query('q') ?? '').trim().slice(0, 200)
    const type = c.req.query('type') === 'show' ? 'show' : 'movie'
    if (!q) return c.json([])
    const candidates = await catalogue(() => deps.metadata.search(type, q))
    // `poster` is the catalogue's own address; `picture` is the same one through this server.
    return c.json(candidates.map((candidate) => ({ ...candidate, picture: posters.address(candidate) })))
  })

  app.get('/posters/:imdbId', async (c) => {
    const source = posters.source(c.req.param('imdbId'))
    const poster = source && (await deps.artwork.get(source))
    if (!poster) throw new ApiError(404, 'not_found', "That poster isn't available.")
    return pictureResponse(c, { ...poster, maxAgeSec: POSTER_MAX_AGE_SEC })
  })
  return app
}
