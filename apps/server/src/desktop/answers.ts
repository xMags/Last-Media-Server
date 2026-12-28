/**
 * What the desktop app is sent. The app is installed apart from the server, so these shapes
 * are a promise: add fields, never rename or remove one. `test/desktop-examples` holds an
 * example of each answer, which both this server's tests and the app's tests read.
 *
 * Picture addresses are paths on this server and need the same sign-in as everything here.
 */

type LibraryKind = 'movies' | 'shows' | 'videos' | 'music'

export interface LibraryAnswer {
  serverName: string
  libraries: Array<{ id: string; name: string; kind: LibraryKind }>
  films: FilmItem[]
  shows: ShowItem[]
  videos: VideoItem[]
  albums: AlbumItem[]
}

interface TitleItem {
  id: string
  libraryId: string
  name: string
  year: number | null
  genres: string[]
  addedAt: string
  sizeBytes: number
  /** All of its video together; null when no file could be read. */
  durationSec: number | null
  /** `1080p`, `2160p HDR10`, from the largest file. */
  quality: string | null
  poster: string | null
}

export type FilmItem = TitleItem

/** A clip or recording, called what its file is called. Its page is asked for as a film's. */
export interface VideoItem extends TitleItem {
  /** From the video itself, in its own shape. */
  picture: string | null
  /** The width of the picture by its height; null when the file could not be read. */
  aspect: number | null
}

export interface ShowItem extends TitleItem {
  episodes: EpisodeCount
}

export interface EpisodeCount {
  /** Episodes with a file. */
  held: number
  /** Those, and the ones already aired that have no file. */
  aired: number
}

export interface AlbumItem {
  id: string
  libraryId: string
  name: string
  artist: string
  year: number | null
  genre: string | null
  addedAt: string
  sizeBytes: number
  durationSec: number
  trackCount: number
  /** `FLAC 24/96`, `MP3`, or `Mixed`. */
  format: string | null
  cover: string | null
}

export interface FilmPage {
  id: string
  /** The id Halo knows the film by. */
  playId: string
  name: string
  year: number | null
  genres: string[]
  overview: string | null
  durationSec: number | null
  poster: string | null
  backdrop: string | null
  progress: Progress | null
  files: FileDetails[]
  /** For the owner, of a video among films or shows: what to look for if it is one of them after all. */
  findAs: FindAs | null
}

export interface FindAs {
  kind: 'film' | 'show'
  /** Read from the name of the file or its folder. */
  name: string
  season: number | null
}

export interface Progress {
  positionSec: number
  durationSec: number
  watched: boolean
}

export interface FileDetails {
  id: string
  name: string
  /** Where the file is, for the owner only. */
  folder: string | null
  sizeBytes: number
  durationSec: number | null
  picture: string | null
  sound: string[]
  subtitles: string[]
}

export interface ShowPage {
  id: string
  playId: string
  name: string
  year: number | null
  genres: string[]
  overview: string | null
  poster: string | null
  backdrop: string | null
  episodes: EpisodeCount
  /** In order, specials (season 0) last. */
  seasons: Season[]
  /** The episode Play starts: the one under way, the one after the last watched, or the first. */
  next: { season: number; episode: number } | null
}

export interface Season {
  number: number
  episodes: Episode[]
}

export interface Episode {
  number: number
  playId: string
  name: string | null
  overview: string | null
  durationSec: number | null
  picture: string | null
  /** False for an aired episode without a file. */
  held: boolean
  /** The file Play starts, the largest one of the episode; null without a file. */
  fileId: string | null
  progress: Progress | null
}

export interface AlbumPage {
  id: string
  name: string
  artist: string
  year: number | null
  genre: string | null
  durationSec: number
  format: string | null
  cover: string | null
  discs: Array<{ number: number; tracks: Track[] }>
}

export interface Track {
  id: string
  number: number | null
  name: string
  /** Only when it differs from the album's artist. */
  artist: string | null
  durationSec: number | null
}

export interface WatchingItem {
  kind: 'film' | 'show'
  /** A clip or recording rather than a film. Its `kind` is `film`. */
  isVideo: boolean
  /** The film or show it belongs to. */
  titleId: string
  /** What Play starts. */
  playId: string
  /** The largest file of it. */
  fileId: string | null
  name: string
  /** Null for a film. */
  episode: { season: number; number: number; name: string | null; severalSeasons: boolean } | null
  /** Null when it is the next episode and hasn't been started. */
  progress: Progress | null
  picture: string | null
}
