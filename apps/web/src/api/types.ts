// What the server answers. The shapes follow the server's own.

export type Role = 'owner' | 'member'

export interface Me {
  name: string
  role: Role
}

export interface ScanProgress {
  libraryId: string
  libraryName: string
  phase: 'files' | 'metadata'
  done: number
  total: number | null
  startedAt: string
}

export type LibraryKind = 'movies' | 'shows' | 'videos' | 'music'

export interface Library {
  id: string
  name: string
  kind: LibraryKind
  folders: string[]
  /** Those the server isn't allowed to read yet. */
  closedFolders: string[]
  files: number
  bytes: number
  /** By what the files are: a library of films may hold shows and videos too. */
  bytesByKind: Record<LibraryKind, number>
  titles: number
  unmatched: number
  /** Other libraries that share a folder with this one. */
  overlaps: string[]
  lastScanAt: string | null
  lastScanError: string | null
  scan: ScanProgress | 'queued' | null
}

export interface Overview {
  version: string
  totals: {
    films: number
    shows: number
    episodes: number
    videos: number
    albums: number
    tracks: number
    bytes: number
    users: number
    activeToday: number
    attention: number
  }
  scan: { running: ScanProgress | null; queued: string[] }
}

export interface AttentionItem {
  id: string
  path: string
  sizeBytes: number
  library: { id: string; name: string; kind: LibraryKind }
  problem: string | null
  guess: {
    kind: 'film' | 'show'
    name: string
    year: number | null
    imdbId: string | null
    season: number | null
    episode: number | null
  } | null
}

export interface MetaCandidate {
  imdbId: string
  type: 'movie' | 'show'
  name: string
  year: number | null
  /** The poster by way of this server; older servers don't send it. */
  picture?: string | null
}

export interface User {
  id: string
  name: string
  role: Role
  allLibraries: boolean
  libraryIds: string[]
  keyCount: number
  createdAt: string
  lastActiveAt: string | null
  /** Whether they have set a password through an invite (the owner always has one), and any open invite. */
  passwordSet: boolean
  inviteExpiresAt: string | null
}

export interface InviteInfo {
  serverName: string
  name: string
  hasPassword: boolean
}

/** A signed-in person's own page (members reach only this). */
export interface MyPage {
  name: string
  role: Role
  serverName: string
  outsideUrl: string
  keys: AccessKey[]
  keyLimit: number
}

export interface LinkedService {
  id: string
  kind: 'addon' | 'provider'
  name: string
  address: string
  hasToken: boolean
  enabled: boolean
  position: number
  /** Add-ons: catalogues kept out of apps (off Home in Halo, or in Last Music Player for music). */
  hideCatalogs: boolean
  /** Add-ons: videos and subtitles pass through this server, so apps never see the add-on's links. */
  relayed: boolean
  /** The logo to show: the owner's choice, else the add-on's own; null when there is neither. */
  logo: string | null
  customLogo: boolean
  /** Add-ons, for video or music: what the manifest says about it; null for music providers or before it was read. */
  addon: {
    version: string | null
    description: string | null
    logo: string | null
    types: string[]
    resources: string[]
    /** Music add-ons: what they can do, as they call it. */
    abilities: string[]
    catalogs: Array<{ type: string; name: string }>
    configurable: boolean
  } | null
  status: 'online' | 'error' | 'paused' | 'unknown'
  lastError: string | null
  lastCheckAt: string | null
  createdAt: string
}

/** One service on its own page: an add-on with a settings page also gets that page's address. */
export interface LinkedServiceDetail extends LinkedService {
  configureUrl: string | null
}

/** The apps a key can be made for. */
export type KeyApp = 'halo' | 'lmp' | 'subsonic' | 'any'
/** What is listed as connected: keys, and sign-ins of the desktop app, which has none. */
export type ConnectedApp = KeyApp | 'desktop'

export interface AccessKey {
  id: string
  label: string
  app: ConnectedApp
  user: { id: string; name: string }
  last4: string
  createdAt: string
  lastUsedAt: string | null
}

export interface Settings {
  serverName: string
  outsideUrl: string
  watchFolders: boolean
  rescanHours: number
  /** Two capital letters, or empty for the whole world. */
  musicCountry: string
  tmdbKey: 'none' | 'working' | 'refused'
  behindProxy: boolean
  outsideMode: OutsideMode
  port: number
  /** Null when any folder of the computer may be picked. */
  mediaRoot: string | null
  /** Missing on older servers, which all ran in a container. */
  runsIn?: 'docker' | 'windows'
  /** Whether folders are opened to the server in the app on its PC, and nowhere else. */
  opensFoldersInApp?: boolean
}

export type OutsideMode = 'off' | 'tunnel' | 'proxy'

export interface OutsideView {
  mode: OutsideMode
  outsideUrl: string
  /** The checked address each way in keeps while another one is chosen. */
  saved: { tunnel: string; proxy: string }
  tunnel: {
    state: 'off' | 'starting' | 'connected' | 'retrying' | 'failed'
    error: string | null
    since: string | null
    tokenSet: boolean
    tunnelId: string | null
    /** False while it waits for the owner's word in the app. */
    isAllowed: boolean
  }
  port: number
}

export type OutsideCheckResult =
  | { ok: true; origin: string }
  | { ok: false; origin: string | null; reason: string; message: string }

/** What a folder holds. Counts are a lower bound when `complete` is false. */
export interface FolderCounts {
  videos: number
  audio: number
  episodes: number
  bytes: number
  complete: boolean
}

export interface FolderUse {
  /** The library it already belongs to, itself or through a folder above it. */
  library: { id: string; name: string } | null
  /** Libraries with a folder inside this one. */
  holds: string[]
}

export interface BrowseFolder extends FolderCounts, FolderUse {
  name: string
  path: string
  hasFolders: boolean
}

export interface Browse {
  root: string
  /** Empty for the list of drives, which can't be picked itself. */
  path: string
  /** Null at the top. May be empty, which leads back to the list of drives. */
  parent: string | null
  crumbs: Array<{ name: string; path: string }>
  here: FolderCounts & FolderUse
  folders: BrowseFolder[]
}

// The library, as the server sends it to every way of browsing it.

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

/** A clip or recording. Its page is asked for as a film's. */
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
