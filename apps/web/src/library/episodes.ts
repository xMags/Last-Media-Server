import type { Episode, Season } from '../api/types'
import { timeLeft } from './words'

/** One line of a season: an episode, or a gap where the owner has no files. */
export type EpisodeRow =
  | { kind: 'held'; episode: Episode; state: EpisodeState }
  | { kind: 'missing'; first: number; last: number }

/** `text` is what the row says about it, empty for an episode nobody has started. */
export interface EpisodeState {
  kind: 'unwatched' | 'next' | 'started' | 'watched'
  text: string
}

export interface NextEpisode {
  season: number
  episode: number
}

/** The lines of a season, with neighbouring episodes that have no file drawn together. */
export function episodeRows(season: Season, next: NextEpisode | null): EpisodeRow[] {
  const rows: EpisodeRow[] = []
  for (const episode of season.episodes) {
    if (episode.held) {
      const isNext = next?.season === season.number && next.episode === episode.number
      rows.push({ kind: 'held', episode, state: stateOf(episode, isNext) })
      continue
    }

    const before = rows.at(-1)
    if (before?.kind === 'missing' && before.last + 1 === episode.number) before.last = episode.number
    else rows.push({ kind: 'missing', first: episode.number, last: episode.number })
  }
  return rows
}

/** `2. Half Loop`, or which episodes the owner has no files of. */
export function rowTitle(row: EpisodeRow): string {
  if (row.kind === 'held') {
    const { number, name } = row.episode
    return name === null ? `Episode ${number}` : `${number}. ${name}`
  }
  if (row.first === row.last) return `Episode ${row.first} is not in your folders`
  return `Episodes ${row.first}–${row.last} are not in your folders`
}

export function seasonName(number: number): string {
  return number === 0 ? 'Specials' : `Season ${number}`
}

function stateOf(episode: Episode, isNext: boolean): EpisodeState {
  const left = timeLeft(episode.progress)
  if (left) return { kind: 'started', text: left }
  if (isNext) return { kind: 'next', text: 'Next' }
  if (episode.progress?.watched) return { kind: 'watched', text: 'Watched' }
  return { kind: 'unwatched', text: '' }
}
