import type { AttentionItem, FilmPage } from '../api/types'
import { type Shelf, shelfOf } from './titles'

/** An IMDb ID: its `tt` and the digits after it. */
const IMDB_ID = /^tt[0-9]{5,10}$/
const WHOLE_NUMBER = /^[0-9]+$/
/** The highest numbers the server takes. */
const LAST_SEASON = 999
const LAST_EPISODE = 9999

/** A file on its way to getting its title. */
export interface FileToName {
  id: string
  name: string
  folder: string | null
  sizeBytes: number
  kind: 'movie' | 'show'
  /** What to search for before anything is typed. */
  firstSearch: string
  season: number | null
  episode: number | null
  /** Set when only the episode number is missing. */
  knownTitle: { imdbId: string; name: string } | null
}

/** `id` names one title, so there is nothing to search. */
export type TitleSearch = { id: string } | { words: string }

/** Where a file will be once it has a name. A library of films may hold episodes too. */
export function shelfOfFile({ guess, library }: AttentionItem): Shelf {
  return guess?.kind === 'show' ? 'shows' : shelfOf(library.kind)
}

export function waitingFile(file: AttentionItem): FileToName {
  const { folder, name } = splitPath(file.path)
  const { guess } = file
  const isShow = shelfOfFile(file) === 'shows'
  const isKnown = isShow && !!guess?.imdbId && guess.episode === null
  return {
    id: file.id,
    name,
    folder,
    sizeBytes: file.sizeBytes,
    kind: isShow ? 'show' : 'movie',
    firstSearch: guess?.name ?? wordsOf(name),
    season: guess?.season ?? null,
    episode: guess?.episode ?? null,
    knownTitle: isKnown ? { imdbId: guess.imdbId!, name: guess.name } : null,
  }
}

/**
 * The file of a film that has the wrong title, or of a video that may be a film or an episode.
 * Its other files follow it.
 */
export function fileOfFilm(film: FilmPage): FileToName | null {
  const file = film.files[0]
  if (!file) return null
  return {
    id: file.id,
    name: file.name,
    folder: file.folder,
    sizeBytes: file.sizeBytes,
    kind: film.findAs?.kind === 'show' ? 'show' : 'movie',
    firstSearch: film.findAs?.name ?? film.name,
    season: film.findAs?.season ?? null,
    episode: null,
    knownTitle: null,
  }
}

/** What to look for in the catalogue. `first` is used until something is typed. */
export function titleSearch(typed: string, first: string): TitleSearch {
  const text = typed.trim()
  if (IMDB_ID.test(text)) return { id: text }
  return { words: text || first }
}

/** The numbers as typed, when both are ones an episode can have. */
export function episodeNumber(
  season: string,
  episode: string,
): { season: number; episode: number } | null {
  const numbers = { season: wholeNumber(season, LAST_SEASON), episode: wholeNumber(episode, LAST_EPISODE) }
  if (numbers.season === null || numbers.episode === null) return null
  return { season: numbers.season, episode: numbers.episode }
}

function splitPath(path: string): { folder: string | null; name: string } {
  const end = Math.max(path.lastIndexOf('/'), path.lastIndexOf('\\'))
  if (end < 0) return { folder: null, name: path }
  return { folder: path.slice(0, end), name: path.slice(end + 1) }
}

/** A file name without its ending, with spaces where files often have other signs. */
function wordsOf(fileName: string): string {
  const end = fileName.lastIndexOf('.')
  const stem = end < 0 ? fileName : fileName.slice(0, end)
  return stem.split(/[._\s]+/).filter(Boolean).join(' ')
}

function wholeNumber(text: string, last: number): number | null {
  const digits = text.trim()
  if (!WHOLE_NUMBER.test(digits)) return null
  const number = Number(digits)
  return number <= last ? number : null
}
