import path from 'node:path'
import { and, asc, desc, eq, inArray, ne } from 'drizzle-orm'
import type { UserRow } from '../auth/sessions.js'
import type { AppDeps } from '../context.js'
import type { Db } from '../db/client.js'
import { albums, artists, episodes, libraries, mediaFiles, subtitles, titles, tracks } from '../db/schema.js'
import { endAtWord } from '../halo/core/addon/descriptions.js'
import { qualityLabel } from '../library/probe.js'
import { guessTitle, isVideo } from '../library/videos.js'
import { type TrackRow, tracksOfAlbum } from '../music/catalog.js'
import { catalogueId } from '../surfaces/common.js'
import type { AlbumPage, Episode, FileDetails, FilmPage, FindAs, Season, ShowPage } from './answers.js'
import { albumFormat, readProbe, soundLabels, subtitleLabels } from './format.js'
import { longest } from './list.js'
import { backdropAddress, coverAddress, episodeAddress, posterAddress } from './pictures.js'
import { type ShowEpisode, countEpisodes, episodeKey, showEpisodes } from './showEpisodes.js'
import { episodeVideoId, nextUp, progressOf } from './watching.js'

type TitleRow = typeof titles.$inferSelect
type EpisodeRow = typeof episodes.$inferSelect

/** Who is asking, and the libraries they may see. */
export interface Viewer {
  user: UserRow
  libraryIds: number[]
}

/** A title of the viewer's libraries that has something to play. */
export function findTitle(db: Db, viewer: Viewer, publicId: string, type?: TitleRow['type']): TitleRow | undefined {
  return db
    .select()
    .from(titles)
    .where(and(eq(titles.publicId, publicId), inArray(titles.libraryId, viewer.libraryIds), type && eq(titles.type, type)))
    .get()
}

export function filmPage(db: Db, viewer: Viewer, film: TitleRow): FilmPage | null {
  const files = readFiles(db, film)
  if (!files.length) return null
  const playId = catalogueId(film)
  const isOwner = viewer.user.role === 'owner'
  return {
    ...titleDetails(film, files),
    playId,
    durationSec: longest(files),
    progress: progressOf(db, viewer.user.id, film).get(playId) ?? null,
    files: fileDetails(db, files, isOwner),
    findAs: isOwner ? findAs(db, film, files[0]!.path) : null,
  }
}

/** What to look for to correct a title: for videos, and for films whose file is an episode. */
function findAs(db: Db, title: TitleRow, file: string): FindAs | null {
  const library = db.select().from(libraries).where(eq(libraries.id, title.libraryId)).get()
  if (!library || library.kind === 'videos') return null
  const guess = guessTitle(db, library, file)
  if (!isVideo(title) && guess?.type !== 'show') return null

  const isShow = library.kind === 'shows' || guess?.type === 'show'
  return { kind: isShow ? 'show' : 'film', name: guess?.name ?? title.name, season: guess?.season ?? null }
}

export function showPage(deps: Pick<AppDeps, 'db' | 'now'>, viewer: Viewer, show: TitleRow): ShowPage | null {
  const { db } = deps
  const files = readFiles(db, show)
  if (!files.length) return null
  const known = db.select().from(episodes).where(eq(episodes.titleId, show.id)).all()
  const all = showEpisodes(files, known, deps.now())
  const progress = progressOf(db, viewer.user.id, show)
  const next = nextUp(show, all, [...progress])?.episode ?? all.find((episode) => episode.held)
  const details = new Map(known.map((episode) => [episodeKey(episode), episode]))
  const describe = (episode: ShowEpisode) => {
    const playId = episodeVideoId(show, episode)
    return describeEpisode(show, episode, details.get(episodeKey(episode)), { playId, progress: progress.get(playId) ?? null })
  }
  return {
    ...titleDetails(show, files),
    playId: catalogueId(show),
    episodes: countEpisodes(all),
    seasons: seasonsOf(all, describe),
    next: next ? { season: next.season, episode: next.episode } : null,
  }
}

export function albumPage(db: Db, viewer: Viewer, publicId: string): AlbumPage | null {
  const found = db
    .select({ album: albums, artist: artists.name, coverSong: mediaFiles })
    .from(albums)
    .innerJoin(artists, eq(artists.id, albums.artistId))
    .leftJoin(tracks, eq(tracks.id, albums.coverTrackId))
    .leftJoin(mediaFiles, eq(mediaFiles.id, tracks.mediaFileId))
    .where(and(eq(albums.publicId, publicId), inArray(albums.libraryId, viewer.libraryIds)))
    .get()
  const songs = found ? tracksOfAlbum(db, viewer.libraryIds, publicId) : []
  if (!found || !songs.length) return null
  const { album, artist, coverSong } = found
  return {
    id: album.publicId,
    name: album.name,
    artist,
    year: album.year,
    genre: album.genre,
    durationSec: Math.round(songs.reduce((sum, song) => sum + (song.durationMs ?? 0), 0) / 1000),
    format: albumFormat(songs),
    cover: coverAddress(album, coverSong),
    discs: discsOf(songs, artist),
  }
}

function titleDetails(title: TitleRow, files: ReturnType<typeof readFiles>) {
  // Largest first, so the first is the one its pictures come from.
  const frame = files[0] ?? null
  return {
    id: title.publicId,
    name: title.name,
    year: title.year,
    genres: title.genres ? (JSON.parse(title.genres) as string[]) : [],
    overview: title.overview && endAtWord(title.overview),
    poster: posterAddress(title, frame),
    backdrop: backdropAddress(title, frame),
  }
}

function readFiles(db: Db, title: TitleRow) {
  return db
    .select()
    .from(mediaFiles)
    .where(and(eq(mediaFiles.titleId, title.id), ne(mediaFiles.status, 'ignored')))
    .orderBy(desc(mediaFiles.size), asc(mediaFiles.id))
    .all()
    .map((file) => {
      const probe = readProbe(file.probe)
      return { ...file, probe, durationSec: probe?.durationSec ?? null }
    })
}

function fileDetails(db: Db, files: ReturnType<typeof readFiles>, isOwner: boolean): FileDetails[] {
  const rows = db.select().from(subtitles).where(inArray(subtitles.mediaFileId, files.map((file) => file.id))).orderBy(subtitles.id).all()
  const besideFile = Map.groupBy(rows, (row) => row.mediaFileId)
  return files.map((file) => ({
    id: file.publicId,
    name: path.basename(file.path),
    folder: isOwner ? path.dirname(file.path) : null,
    sizeBytes: file.size,
    durationSec: file.durationSec,
    picture: qualityLabel(file.probe),
    sound: soundLabels(file.probe),
    subtitles: subtitleLabels(file.probe, besideFile.get(file.id) ?? []),
  }))
}

function seasonsOf(all: readonly ShowEpisode[], describe: (episode: ShowEpisode) => Episode): Season[] {
  const bySeason = Map.groupBy(all, (episode) => episode.season)
  return [...bySeason].map(([number, list]) => ({ number, episodes: list.map(describe) }))
}

function describeEpisode(show: TitleRow, episode: ShowEpisode, details: EpisodeRow | undefined, playing: Pick<Episode, 'playId' | 'progress'>): Episode {
  return {
    number: episode.episode,
    ...playing,
    name: details?.name ?? null,
    overview: details?.overview ?? null,
    durationSec: episode.durationSec,
    picture: details ? episodeAddress(show, details) : null,
    held: episode.held,
    fileId: episode.fileId,
  }
}

/** Songs whose tags hold no number get the next free one, in the order they are listed. */
function numbered(songs: readonly TrackRow[]) {
  let last = 0
  return songs.map((song) => {
    last = song.trackNo ?? last + 1
    return { song, number: last }
  })
}

function discsOf(songs: readonly TrackRow[], albumArtist: string): AlbumPage['discs'] {
  const byDisc = Map.groupBy(songs, (song) => song.discNo ?? 1)
  return [...byDisc].map(([number, list]) => ({
    number,
    tracks: numbered(list).map(({ song, number }) => {
      const artist = song.artistCredit ?? song.artistName
      return {
        id: song.id,
        number,
        name: song.title,
        artist: artist === albumArtist ? null : artist,
        durationSec: song.durationMs === null ? null : Math.round(song.durationMs / 1000),
      }
    }),
  }))
}
