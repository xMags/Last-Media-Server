import type { AlbumItem, FilmItem, LibraryAnswer, LibraryKind, ShowItem, VideoItem } from '../api/types'
import { matches, searchText } from './search'
import { clipLength, episodeCount, joined } from './words'

/** Fewer than this and a film page leaves out its row of related films. */
const FEWEST_RELATED = 6
/** Numbers in names are filled up to this many digits for sorting. */
const SORT_DIGITS = 6

/** The parts of the library. */
export const SHELVES = ['films', 'shows', 'videos', 'music'] as const
export type Shelf = (typeof SHELVES)[number]

export const SHELF_NAMES: Record<Shelf, string> = {
  films: 'Films',
  shows: 'Shows',
  videos: 'Videos',
  music: 'Music',
}

/** What a shelf holds, in the plural. */
export const SHELF_HOLDS: Record<Shelf, string> = {
  films: 'films',
  shows: 'shows',
  videos: 'videos',
  music: 'albums',
}

/** A film, show, video or album as walls and lists show it. */
export interface Title {
  id: string
  shelf: Shelf
  name: string
  year: number | null
  /** Genres, or the artist of an album. */
  by: string
  genres: string[]
  addedAt: string
  sizeBytes: number
  durationSec: number | null
  /** Picture quality, or the sound format of an album. */
  format: string | null
  /** The line under the name. */
  caption: string
  picture: string | null
  /** The width of a video's picture by its height, where that is known. */
  aspect: number | null
  /** Everything it is found by, prepared for searching. */
  search: string
  /** What it is sorted by when sorted by name. */
  sortName: string
}

export type Shelves = Record<Shelf, Title[]>

export const NO_SHELVES: Shelves = { films: [], shows: [], videos: [], music: [] }

export function shelvesOf(library: LibraryAnswer): Shelves {
  return {
    films: library.films.map(titleOfFilm),
    shows: library.shows.map(titleOfShow),
    videos: library.videos.map(titleOfVideo),
    music: library.albums.map(titleOfAlbum),
  }
}

/** Where the titles of a library of the server are. */
export function shelfOf(kind: LibraryKind): Shelf {
  return kind === 'movies' ? 'films' : kind
}

/** How many titles match, for the number beside each tab. */
export function countMatches(titles: Title[], words: string[]): number {
  return titles.filter((title) => matches(title.search, words)).length
}

/** The genre of `film` that most other films share, with those films, when there are enough. */
export function moreInGenre(films: Title[], film: Title): { genre: string; others: Title[] } | null {
  let most: { genre: string; others: Title[] } | null = null
  for (const genre of film.genres) {
    const others = films.filter((other) => other.id !== film.id && other.genres.includes(genre))
    if (others.length >= (most?.others.length ?? FEWEST_RELATED)) most = { genre, others }
  }
  return most
}

export function titleOfFilm(film: FilmItem): Title {
  const caption = joined([film.year?.toString(), film.quality])
  return prepared({
    ...common(film),
    shelf: 'films',
    by: film.genres.join(', '),
    genres: film.genres,
    durationSec: film.durationSec,
    format: film.quality,
    caption,
    picture: film.poster,
    aspect: null,
  })
}

function titleOfShow(show: ShowItem): Title {
  return prepared({
    ...common(show),
    shelf: 'shows',
    by: show.genres.join(', '),
    genres: show.genres,
    durationSec: show.durationSec,
    format: show.quality,
    caption: episodeCount(show.episodes),
    picture: show.poster,
    aspect: null,
  })
}

export function titleOfVideo(video: VideoItem): Title {
  const length = video.durationSec === null ? null : clipLength(video.durationSec)
  return prepared({
    ...common(video),
    shelf: 'videos',
    by: '',
    genres: [],
    durationSec: video.durationSec,
    format: video.quality,
    caption: joined([length, video.quality]),
    picture: video.picture,
    aspect: video.aspect,
  })
}

function titleOfAlbum(album: AlbumItem): Title {
  return prepared({
    ...common(album),
    shelf: 'music',
    by: album.artist,
    genres: album.genre ? [album.genre] : [],
    durationSec: album.durationSec,
    format: album.format,
    caption: album.artist,
    picture: album.cover,
    aspect: null,
  })
}

function common(item: FilmItem | ShowItem | AlbumItem) {
  const { id, name, year, addedAt, sizeBytes } = item
  return { id, name, year, addedAt, sizeBytes }
}

function prepared(title: Omit<Title, 'search' | 'sortName'>): Title {
  const { name, year, by, genres } = title
  return {
    ...title,
    search: searchText(`${name} ${year ?? ''} ${by} ${genres.join(' ')}`),
    sortName: searchText(withEvenNumbers(withoutArticle(name))),
  }
}

/** `The General` is looked for under G. */
export function withoutArticle(name: string): string {
  return name.replace(/^(the|a|an) \s*/i, '')
}

/** Fills numbers up with zeros, so that part 10 comes after part 2. */
function withEvenNumbers(name: string): string {
  return name.replace(/[0-9]+/g, (number) => number.padStart(SORT_DIGITS, '0'))
}
