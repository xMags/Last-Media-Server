import path from 'node:path'
import { type SQL, eq, sql } from 'drizzle-orm'
import type { Db } from '../db/client.js'
import { libraries, libraryFolders, titles } from '../db/schema.js'
import { isWithin } from './folders.js'
import { parseEpisode, parseEpisodeAmongFilms, parseMovie } from './parse.js'

/**
 * Videos: clips and recordings that are neither a known film nor an episode of a show. Each
 * is a title of its own, kept under its file (`matchKey`) and called what the file is called.
 * They fill `videos` libraries, and are what is left over in libraries of films and shows.
 */

const FILE_KEY = 'file:'

export const videoKey = (file: string): string => FILE_KEY + file

export const videoName = (file: string): string => path.parse(file).name

export function isVideo(title: { matchKey: string }): boolean {
  return title.matchKey.startsWith(FILE_KEY)
}

/** `isVideo` for a query. */
export const isVideoRow: SQL = sql`${titles.matchKey} like ${`${FILE_KEY}%`}`

export interface VideoGuess {
  type: 'movie' | 'show'
  name: string
  year: number | null
  season: number | null
}

/** The film or show the name of a video speaks of, or null when it speaks of none. */
export function guessTitle(db: Db, library: typeof libraries.$inferSelect, file: string): VideoGuess | null {
  if (library.kind !== 'movies' && library.kind !== 'shows') return null

  const inLibrary = pathInLibrary(libraryRoots(db, library.id), file)
  const episode = library.kind === 'shows' ? parseEpisode(inLibrary) : parseEpisodeAmongFilms(inLibrary)
  if (episode) {
    const { show, year, season } = episode
    return show ? { type: 'show', name: show, year, season } : null
  }
  const { title, year } = parseMovie(file)
  return title ? { type: 'movie', name: title, year, season: null } : null
}

export function libraryRoots(db: Db, libraryId: number): string[] {
  const folders = db.select({ path: libraryFolders.path }).from(libraryFolders).where(eq(libraryFolders.libraryId, libraryId)).all()
  return folders.map((folder) => folder.path)
}

/** The path of a file from the folder of its library on, since the folders above it say nothing about it. */
export function pathInLibrary(roots: string[], file: string): string {
  const root = roots.find((folder) => isWithin(folder, file))
  return root ? path.relative(root, file) : file
}
