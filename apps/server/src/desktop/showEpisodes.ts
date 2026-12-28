import { type EpisodeFile, episodesIn } from '../surfaces/nextEpisode.js'
import type { EpisodeCount } from './answers.js'

/** Season 0 holds the specials: listed last, and left out of counts and gaps. */
const SPECIALS = 0

export interface EpisodeSource extends EpisodeFile {
  publicId: string
  size: number
  durationSec: number | null
}

export interface KnownEpisode {
  season: number
  episode: number
  released: string | null
}

export interface ShowEpisode {
  season: number
  episode: number
  held: boolean
  /** Its largest file; null without one. */
  fileId: string | null
  durationSec: number | null
}

/** A show's episodes in viewing order: the ones with a file, and the aired ones without. */
export function showEpisodes(files: readonly EpisodeSource[], known: readonly KnownEpisode[], now: Date): ShowEpisode[] {
  const episodes = heldEpisodes(files)
  for (const missing of airedEpisodes(known, episodes, now)) {
    const key = episodeKey(missing)
    if (!episodes.has(key)) episodes.set(key, { season: missing.season, episode: missing.episode, held: false, fileId: null, durationSec: null })
  }
  return [...episodes.values()].sort(byViewingOrder)
}

/** Specials count only for a show that has nothing else. */
export function countEpisodes(episodes: readonly ShowEpisode[]): EpisodeCount {
  const regular = episodes.filter((e) => e.season !== SPECIALS)
  const counted = regular.length ? regular : episodes
  return { held: counted.filter((e) => e.held).length, aired: counted.length }
}

export const episodeKey = (e: { season: number; episode: number }) => `${e.season}:${e.episode}`

/** A file with several episodes shares its length out evenly; of several copies the longest length counts. */
function heldEpisodes(files: readonly EpisodeSource[]): Map<string, ShowEpisode> {
  const held = new Map<string, ShowEpisode>()
  for (const file of [...files].sort((a, b) => b.size - a.size)) {
    const numbers = episodesIn(file)
    const share = file.durationSec === null ? null : Math.round(file.durationSec / numbers.length)
    for (const episode of numbers) {
      const entry = { season: file.season!, episode, held: true, fileId: file.publicId, durationSec: share }
      const larger = held.get(episodeKey(entry))
      if (!larger) held.set(episodeKey(entry), entry)
      else if ((share ?? 0) > (larger.durationSec ?? 0)) larger.durationSec = share
    }
  }
  return held
}

/**
 * Catalogues often leave an episode's date out. One without a date has aired when a later
 * one has, by its own date or because there is a file of it.
 */
function airedEpisodes(known: readonly KnownEpisode[], held: ReadonlyMap<string, ShowEpisode>, now: Date): KnownEpisode[] {
  const aired: KnownEpisode[] = []
  let laterAired = false
  const newestFirst = known.filter((e) => e.season !== SPECIALS).sort((a, b) => byViewingOrder(b, a))
  for (const episode of newestFirst) {
    const date = episode.released ? Date.parse(episode.released) : NaN
    const isAired: boolean = Number.isNaN(date) ? laterAired : date <= now.getTime()
    if (isAired) aired.push(episode)
    laterAired ||= isAired || held.has(episodeKey(episode))
  }
  return aired
}

function byViewingOrder(a: { season: number; episode: number }, b: { season: number; episode: number }): number {
  if (a.season === b.season) return a.episode - b.episode
  if (a.season === SPECIALS) return 1
  if (b.season === SPECIALS) return -1
  return a.season - b.season
}
