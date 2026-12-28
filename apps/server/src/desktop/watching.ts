import { and, desc, eq, inArray, isNull, ne, or } from 'drizzle-orm'
import type { Db } from '../db/client.js'
import { episodes, haloWatchStates, mediaFiles, titles } from '../db/schema.js'
import { isVideo } from '../library/videos.js'
import { catalogueId } from '../surfaces/common.js'
import type { Progress, WatchingItem } from './answers.js'
import { readProbe } from './format.js'
import { type FrameFile, backdropAddress, episodeAddress } from './pictures.js'
import { type ShowEpisode, episodeKey, showEpisodes } from './showEpisodes.js'

type TitleRow = typeof titles.$inferSelect

/** Titles looked at from the newest history; far more than one row of the app can show. */
const TITLES_CONSIDERED = 60

interface WatchedVideo {
  videoId: string
  progress: Progress
}

export interface NextUp {
  episode: ShowEpisode
  /** Null when the episode hasn't been started. */
  progress: Progress | null
}

/** Part-watched films, and for each show the episode to go on with, last watched first. */
export function continueWatching(db: Db, userId: number, libraryIds: number[], now: Date): WatchingItem[] {
  const history = [...Map.groupBy(readHistory(db, userId), (state) => state.itemId)].slice(0, TITLES_CONSIDERED)
  const owned = titlesByCatalogueId(db, libraryIds, history.map(([itemId]) => itemId))
  return history.flatMap(([itemId, states]) => {
    const title = owned.get(itemId)
    if (!title) return []
    return (title.type === 'movie' ? watchingFilm(db, title, states) : watchingShow(db, title, states, now)) ?? []
  })
}

/** What a person has watched of one title, by video id. */
export function progressOf(db: Db, userId: number, title: TitleRow): Map<string, Progress> {
  return new Map(readHistory(db, userId, catalogueId(title)).map((state) => [state.videoId, state.progress]))
}

/**
 * Where to go on in a show: the episode under way, or the one after the last one watched
 * that has a file and hasn't been seen. Null when nothing was started or nothing is left.
 * `history` is newest first.
 */
export function nextUp(title: TitleRow, all: readonly ShowEpisode[], history: ReadonlyArray<[videoId: string, Progress]>): NextUp | null {
  const seen = new Map(history)
  const videoIdOf = (episode: ShowEpisode) => episodeVideoId(title, episode)
  const latest = history.find(([, progress]) => progress.watched || progress.positionSec > 0)
  if (!latest) return null

  const [videoId, progress] = latest
  const place = all.findIndex((episode) => videoIdOf(episode) === videoId)
  if (!progress.watched) {
    const episode = all[place]
    return episode?.held ? { episode, progress } : null
  }
  // The watched file may be gone from the folders and unknown to the catalogue.
  if (place < 0) return null
  const episode = all.slice(place + 1).find((later) => later.held && !seen.get(videoIdOf(later))?.watched)
  if (!episode) return null
  const started = seen.get(videoIdOf(episode))
  return { episode, progress: started && started.positionSec > 0 ? started : null }
}

export const episodeVideoId = (title: TitleRow, e: { season: number; episode: number }) => `${catalogueId(title)}:${e.season}:${e.episode}`

function watchingFilm(db: Db, title: TitleRow, states: WatchedVideo[]): WatchingItem | null {
  const playId = catalogueId(title)
  const progress = states.find((state) => state.videoId === playId)?.progress
  if (!progress || progress.watched || progress.positionSec <= 0) return null
  const files = playableFiles(db, title)
  const largest = largestOf(files)
  if (!largest) return null
  return { kind: 'film', isVideo: isVideo(title), titleId: title.publicId, playId, fileId: largest.publicId, name: title.name, episode: null, progress, picture: backdropAddress(title, largest) }
}

function watchingShow(db: Db, title: TitleRow, states: WatchedVideo[], now: Date): WatchingItem | null {
  const files = playableFiles(db, title)
  const known = db.select().from(episodes).where(eq(episodes.titleId, title.id)).all()
  const all = showEpisodes(files, known, now)
  const next = nextUp(title, all, states.map((state) => [state.videoId, state.progress]))
  if (!next) return null
  const { episode, progress } = next
  const details = known.find((e) => episodeKey(e) === episodeKey(episode))
  return {
    kind: 'show',
    isVideo: false,
    titleId: title.publicId,
    playId: episodeVideoId(title, episode),
    fileId: episode.fileId,
    name: title.name,
    episode: {
      season: episode.season,
      number: episode.episode,
      name: details?.name ?? null,
      severalSeasons: new Set(all.map((e) => e.season)).size > 1,
    },
    progress,
    picture: (details && episodeAddress(title, details)) ?? backdropAddress(title, largestOf(files)),
  }
}

/** A person's history, newest first; episodes saved at the same moment (a whole season marked as watched) latest first. */
function readHistory(db: Db, userId: number, itemId?: string): Array<WatchedVideo & { itemId: string }> {
  return db
    .select()
    .from(haloWatchStates)
    .where(and(eq(haloWatchStates.userId, userId), isNull(haloWatchStates.removedAt), itemId === undefined ? undefined : eq(haloWatchStates.itemId, itemId)))
    .orderBy(desc(haloWatchStates.updatedAt))
    .all()
    .sort((a, b) => b.updatedAt - a.updatedAt || b.videoId.localeCompare(a.videoId, 'en', { numeric: true }))
    .map(({ itemId, videoId, positionSec, durationSec, watched }) => ({ itemId, videoId, progress: { positionSec, durationSec, watched } }))
}

/** The caller's titles behind these ids. Of a title in two libraries, the one added first. */
function titlesByCatalogueId(db: Db, libraryIds: number[], itemIds: string[]): Map<string, TitleRow> {
  const own = itemIds.filter((id) => id.startsWith('lms:')).map((id) => id.slice('lms:'.length))
  const rows = db
    .select()
    .from(titles)
    .where(and(inArray(titles.libraryId, libraryIds), or(inArray(titles.imdbId, itemIds), inArray(titles.publicId, own))))
    .orderBy(desc(titles.id))
    .all()
  return new Map(rows.map((title) => [catalogueId(title), title]))
}

function playableFiles(db: Db, title: TitleRow) {
  return db
    .select()
    .from(mediaFiles)
    .where(and(eq(mediaFiles.titleId, title.id), ne(mediaFiles.status, 'ignored')))
    .all()
    .map((file) => ({ ...file, durationSec: readProbe(file.probe)?.durationSec ?? null }))
}

function largestOf<T extends FrameFile>(files: readonly T[]): T | null {
  return files.length ? files.reduce((a, b) => (b.size > a.size ? b : a)) : null
}
