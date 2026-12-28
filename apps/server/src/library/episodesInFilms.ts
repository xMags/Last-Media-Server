import { and, eq, isNotNull, isNull } from 'drizzle-orm'
import type { Db } from '../db/client.js'
import { type libraries, mediaFiles, titles } from '../db/schema.js'
import type { MetaType } from '../metadata/provider.js'
import { type EpisodeGuess, parseEpisodeAmongFilms } from './parse.js'
import { libraryRoots, pathInLibrary } from './videos.js'

/**
 * Episodes in libraries of films. People keep films and shows in one folder, so there the name
 * of a file decides which of the two it is.
 */

type LibraryRow = typeof libraries.$inferSelect
type TitleRow = typeof titles.$inferSelect
type FileRow = typeof mediaFiles.$inferSelect

/** What the scanner does with titles, as far as it is needed here. */
interface Titles {
  findOrCreateTitle(libraryId: number, type: MetaType, name: string, year: number | null): number
  nameVideo(library: LibraryRow, title: TitleRow, as: { type: MetaType; imdbId: string }): number
  removeEmptyTitles(libraryId: number): void
}

/**
 * Gives files that were taken for films or videos to the show their name speaks of. A film
 * the owner picked by hand stays what it is.
 */
export function moveEpisodesToShows(db: Db, library: LibraryRow, scannerTitles: Titles): void {
  const taken = unnumberedEpisodes(db, library).filter(({ file, title }) => !file.manual && title?.type !== 'show')
  if (!taken.length) return

  db.transaction(() => {
    for (const { file, guess } of taken) {
      const titleId = scannerTitles.findOrCreateTitle(library.id, 'show', guess.show, guess.year)
      const status = file.status === 'ignored' ? ('ignored' as const) : ('matched' as const)
      db.update(mediaFiles).set({ titleId, ...numbersOf(guess), status, problem: null }).where(eq(mediaFiles.id, file.id)).run()
    }
    scannerTitles.removeEmptyTitles(library.id)
  })
}

/**
 * Makes a film the show it shares its IMDb ID with, when its files are episodes. An ID names
 * one title, so the owner meant the show; the catalogue of films has other titles under such IDs.
 */
export function joinFilmsToTheirShows(db: Db, library: LibraryRow, scannerTitles: Titles): void {
  const shows = db
    .select({ imdbId: titles.imdbId })
    .from(titles)
    .where(and(eq(titles.libraryId, library.id), eq(titles.type, 'show'), isNotNull(titles.imdbId)))
    .all()
  const showIds = new Set(shows.map((show) => show.imdbId))

  const films = new Map<number, TitleRow>()
  for (const { title } of unnumberedEpisodes(db, library)) {
    if (title?.type === 'movie' && showIds.has(title.imdbId)) films.set(title.id, title)
  }
  for (const film of films.values()) scannerTitles.nameVideo(library, film, { type: 'show', imdbId: film.imdbId! })
  numberEpisodes(db, library)
}

/** Fills in the numbers of files that belong to a show and name their episode. */
export function numberEpisodes(db: Db, library: LibraryRow): void {
  for (const { file, title, guess } of unnumberedEpisodes(db, library)) {
    if (title?.type !== 'show') continue
    const status = file.status === 'ignored' ? ('ignored' as const) : ('matched' as const)
    db.update(mediaFiles).set({ ...numbersOf(guess), status, problem: null }).where(eq(mediaFiles.id, file.id)).run()
  }
}

interface UnnumberedEpisode {
  file: FileRow
  title: TitleRow | null
  guess: EpisodeGuess
}

function unnumberedEpisodes(db: Db, library: LibraryRow): UnnumberedEpisode[] {
  if (library.kind !== 'movies') return []
  const roots = libraryRoots(db, library.id)
  const rows = db
    .select({ file: mediaFiles, title: titles })
    .from(mediaFiles)
    .leftJoin(titles, eq(titles.id, mediaFiles.titleId))
    .where(and(eq(mediaFiles.libraryId, library.id), isNull(mediaFiles.episode)))
    .orderBy(mediaFiles.id)
    .all()
  return rows.flatMap((row) => {
    const guess = parseEpisodeAmongFilms(pathInLibrary(roots, row.file.path))
    return guess ? [{ ...row, guess }] : []
  })
}

function numbersOf({ season, episode, episodeEnd }: EpisodeGuess) {
  return { season: season ?? 1, episode, episodeEnd }
}
