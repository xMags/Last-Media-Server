import { and, eq, inArray, isNull, ne, sql } from 'drizzle-orm'
import { getSetting } from '../config/settings.js'
import type { AppDeps } from '../context.js'
import type { Db } from '../db/client.js'
import { albums, artists, episodes, libraries, mediaFiles, titles, tracks } from '../db/schema.js'
import { aspectOf, pictureLabel } from '../library/probe.js'
import { isVideo } from '../library/videos.js'
import type { AlbumItem, LibraryAnswer, ShowItem, VideoItem } from './answers.js'
import { albumFormat, readProbe } from './format.js'
import { backdropAddress, coverAddress, posterAddress } from './pictures.js'
import { type KnownEpisode, countEpisodes, showEpisodes } from './showEpisodes.js'

type TitleRow = typeof titles.$inferSelect
type TitleFile = ReturnType<typeof readTitleFiles>[number]

/** Everything the app needs to show, sort and search the libraries with these ids, in one answer. */
export function libraryAnswer(deps: Pick<AppDeps, 'db' | 'now'>, libraryIds: number[]): LibraryAnswer {
  const { db } = deps
  const rows = db.select().from(libraries).where(inArray(libraries.id, libraryIds)).orderBy(libraries.createdAt, libraries.id).all()
  const publicIds = new Map(rows.map((library) => [library.id, library.publicId]))
  const { films, shows, videos } = titleItems(db, libraryIds, publicIds, deps.now())
  return {
    serverName: getSetting(db, 'serverName'),
    libraries: rows.map((library) => ({ id: library.publicId, name: library.name, kind: library.kind })),
    films,
    shows,
    videos,
    albums: albumItems(db, libraryIds, publicIds),
  }
}

function titleItems(db: Db, libraryIds: number[], libraryPublicIds: ReadonlyMap<number, string>, now: Date) {
  const files = Map.groupBy(readTitleFiles(db, libraryIds), (file) => file.titleId!)
  const known = readKnownEpisodes(db, libraryIds)
  const films: LibraryAnswer['films'] = []
  const shows: ShowItem[] = []
  const videos: VideoItem[] = []

  for (const title of db.select().from(titles).where(inArray(titles.libraryId, libraryIds)).orderBy(titles.id).all()) {
    const held = files.get(title.id)
    if (!held) continue
    const item = titleItem(title, held, libraryPublicIds.get(title.libraryId)!)
    if (isVideo(title)) {
      videos.push({ ...item, durationSec: longest(held), picture: backdropAddress(title, held[0]!), aspect: aspectOf(held[0]!.probe) })
      continue
    }
    if (title.type === 'movie') {
      films.push({ ...item, durationSec: longest(held) })
      continue
    }
    const all = showEpisodes(held, known.get(title.id) ?? [], now)
    const total = all.reduce((sum, episode) => sum + (episode.durationSec ?? 0), 0)
    shows.push({ ...item, durationSec: total || null, episodes: countEpisodes(all) })
  }
  return { films, shows, videos }
}

function titleItem(title: TitleRow, files: TitleFile[], libraryId: string) {
  const largest = files.reduce((a, b) => (b.size > a.size ? b : a))
  // A film is as new as it was first found; a show comes back to the front with a new episode.
  const addedAt = title.type === 'show' ? new Date(Math.max(...files.map((file) => file.addedAt.getTime()))) : title.addedAt
  return {
    id: title.publicId,
    libraryId,
    name: title.name,
    year: title.year,
    genres: title.genres ? (JSON.parse(title.genres) as string[]) : [],
    addedAt: addedAt.toISOString(),
    sizeBytes: files.reduce((sum, file) => sum + file.size, 0),
    quality: pictureLabel(largest.probe),
    poster: posterAddress(title, largest),
  }
}

/** The longest copy: a shorter one is more likely a trailer or a cut. */
export function longest(files: ReadonlyArray<{ durationSec: number | null }>): number | null {
  return Math.max(0, ...files.map((file) => file.durationSec ?? 0)) || null
}

function readTitleFiles(db: Db, libraryIds: number[]) {
  return db
    .select({
      publicId: mediaFiles.publicId,
      titleId: mediaFiles.titleId,
      season: mediaFiles.season,
      episode: mediaFiles.episode,
      episodeEnd: mediaFiles.episodeEnd,
      size: mediaFiles.size,
      mtimeMs: mediaFiles.mtimeMs,
      addedAt: mediaFiles.addedAt,
      probe: mediaFiles.probe,
    })
    .from(mediaFiles)
    .where(and(inArray(mediaFiles.libraryId, libraryIds), ne(mediaFiles.status, 'ignored'), sql`${mediaFiles.titleId} is not null`))
    .orderBy(mediaFiles.id)
    .all()
    .map((file) => {
      const probe = readProbe(file.probe)
      return { ...file, probe, durationSec: probe?.durationSec ?? null }
    })
}

function readKnownEpisodes(db: Db, libraryIds: number[]): Map<number, KnownEpisode[]> {
  const rows = db
    .select({ titleId: episodes.titleId, season: episodes.season, episode: episodes.episode, released: episodes.released })
    .from(episodes)
    .innerJoin(titles, eq(titles.id, episodes.titleId))
    .where(inArray(titles.libraryId, libraryIds))
    .all()
  return Map.groupBy(rows, (row) => row.titleId)
}

function albumItems(db: Db, libraryIds: number[], libraryPublicIds: ReadonlyMap<number, string>): AlbumItem[] {
  const songs = Map.groupBy(readSongGroups(db, libraryIds), (group) => group.albumId)
  const rows = db
    .select({ album: albums, artist: artists.name, coverSong: mediaFiles })
    .from(albums)
    .innerJoin(artists, eq(artists.id, albums.artistId))
    .leftJoin(tracks, eq(tracks.id, albums.coverTrackId))
    .leftJoin(mediaFiles, eq(mediaFiles.id, tracks.mediaFileId))
    .where(inArray(albums.libraryId, libraryIds))
    .orderBy(albums.id)
    .all()

  return rows.flatMap(({ album, artist, coverSong }) => {
    const groups = songs.get(album.id)
    if (!groups) return []
    return {
      id: album.publicId,
      libraryId: libraryPublicIds.get(album.libraryId)!,
      name: album.name,
      artist,
      year: album.year,
      genre: album.genre,
      addedAt: album.addedAt.toISOString(),
      sizeBytes: sumOf(groups, (group) => group.sizeBytes),
      durationSec: Math.round(sumOf(groups, (group) => group.durationMs) / 1000),
      trackCount: sumOf(groups, (group) => group.count),
      format: albumFormat(groups),
      cover: coverAddress(album, coverSong),
    }
  })
}

/** An album's songs, those of one format added up, so a large collection isn't read song by song. */
function readSongGroups(db: Db, libraryIds: number[]) {
  const isWavPack = sql`(${mediaFiles.path} like '%.wv')`
  return db
    .select({
      albumId: tracks.albumId,
      codec: tracks.codec,
      bitDepth: tracks.bitDepth,
      sampleRate: tracks.sampleRate,
      bitrate: sql<null>`null`,
      path: sql<string>`min(${mediaFiles.path})`,
      count: sql<number>`count(*)`,
      sizeBytes: sql<number>`sum(${mediaFiles.size})`,
      durationMs: sql<number>`coalesce(sum(${tracks.durationMs}), 0)`,
    })
    .from(tracks)
    .innerJoin(mediaFiles, eq(mediaFiles.id, tracks.mediaFileId))
    .where(and(inArray(tracks.libraryId, libraryIds), isNull(tracks.copyOf), ne(mediaFiles.status, 'ignored')))
    .groupBy(tracks.albumId, tracks.codec, tracks.bitDepth, tracks.sampleRate, isWavPack)
    .all()
}

function sumOf<T>(items: readonly T[], amount: (item: T) => number): number {
  return items.reduce((sum, item) => sum + amount(item), 0)
}
