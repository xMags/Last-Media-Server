import type { EpisodeCount, FilmPage, Overview, Progress, ShowPage, WatchingItem } from '../api/types'

const SEPARATOR = ' · '
const NUMBER_FORMAT = new Intl.NumberFormat('en-US')

/** The parts that are known, with a dot between them. */
export function joined(parts: Array<string | null | undefined>): string {
  return parts.filter(Boolean).join(SEPARATOR)
}

/** What a whole row tells a screen reader, for a row that is one button: the parts that are known. */
export function spokenLine(parts: Array<string | null | undefined>): string {
  return parts.filter(Boolean).join(', ')
}

/** `61.2 GB`, `678 GB`, `1.4 TB`. In steps of 1000. */
export function size(bytes: number): string {
  if (bytes === 0) return '0'
  if (bytes < 1e6) return `${Math.ceil(bytes / 1000)} KB`
  if (bytes < 1e9) return `${Math.round(bytes / 1e6)} MB`
  const [amount, unit] = bytes < 1e12 ? [bytes / 1e9, 'GB'] : [bytes / 1e12, 'TB']
  return `${amount.toFixed(amount >= 100 ? 0 : 1)} ${unit}`
}

/** `2 h 33 min`, or `51 min`. Never less than a minute. */
export function length(seconds: number): string {
  const total = Math.max(1, Math.round(seconds / 60))
  const [hours, minutes] = [Math.floor(total / 60), total % 60]
  if (hours === 0) return `${minutes} min`
  return minutes === 0 ? `${hours} h` : `${hours} h ${minutes} min`
}

/** `3:05`, as songs and clips are written. */
export function clipLength(seconds: number): string {
  const two = (number: number) => String(number).padStart(2, '0')
  const [hours, minutes] = [Math.floor(seconds / 3600), Math.floor(seconds / 60) % 60]
  const rest = two(Math.floor(seconds) % 60)
  return hours > 0 ? `${hours}:${two(minutes)}:${rest}` : `${minutes}:${rest}`
}

/** `12,480`. */
export function count(number: number): string {
  return NUMBER_FORMAT.format(number)
}

/** `3 files`, `1 file`. */
export function counted(number: number, one: string, several = `${one}s`): string {
  return `${count(number)} ${number === 1 ? one : several}`
}

/** `184 films · 12 shows · 640 episodes · 4.2 TB`, leaving out what there is none of. */
export function holdings(totals: Overview['totals']): string {
  const { films, shows, episodes, videos, albums, tracks, bytes } = totals
  const kinds: Array<[number, string]> = [
    [films, 'film'],
    [shows, 'show'],
    [episodes, 'episode'],
    [videos, 'video'],
    [albums, 'album'],
    [tracks, 'song'],
  ]
  const held = kinds.map(([number, name]) => (number > 0 ? counted(number, name) : null))
  return joined([...held, bytes > 0 ? size(bytes) : null])
}

/** `8 of 12 episodes`, or `10 episodes` when none is missing. */
export function episodeCount({ held, aired }: EpisodeCount): string {
  if (aired > held) return `${held} of ${aired} episodes`
  return `${held} ${held === 1 ? 'episode' : 'episodes'}`
}

/** `3 files need a name`. */
export function filesNeedAName(files: number): string {
  return `${count(files)} ${files === 1 ? 'file needs' : 'files need'} a name`
}

/** `41 min left` for something stopped halfway, else nothing. */
export function timeLeft(progress: Progress | null): string | null {
  if (!progress || progress.watched || progress.positionSec <= 0) return null
  return `${length(Math.max(0, progress.durationSec - progress.positionSec))} left`
}

/** How much has been watched, from 0 to 1, for something stopped halfway. */
export function watchingShare(progress: Progress | null): number | null {
  if (!progress || progress.watched || progress.positionSec <= 0) return null
  return Math.min(1, progress.positionSec / progress.durationSec)
}

/** The line under a title of Continue watching. */
export function watchingLine(item: WatchingItem): string {
  const left = timeLeft(item.progress)
  if (!item.episode) return left ?? ''
  const { season, number, name, severalSeasons } = item.episode
  return joined([episodeLabel(season, number, severalSeasons), left ?? name])
}

/** `Episode 4`, or `S2 E4` for a show with several seasons. */
export function episodeLabel(season: number, number: number, severalSeasons: boolean): string {
  return severalSeasons ? `S${season} E${number}` : `Episode ${number}`
}

/** The second line of a film page. */
export function filmLine(film: Pick<FilmPage, 'year' | 'durationSec' | 'genres'>): string {
  const lasts = film.durationSec === null ? null : length(film.durationSec)
  return joined([film.year?.toString(), lasts, film.genres.join(', ')])
}

/** The second line of a show page. */
export function showLine(show: Pick<ShowPage, 'year' | 'genres' | 'episodes'>): string {
  return joined([show.year?.toString(), show.genres.join(', '), episodeCount(show.episodes)])
}
