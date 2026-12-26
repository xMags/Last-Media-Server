import type { ProviderTrack } from './schemas.js'

/** Telling songs and artists apart by what they are called, across services that write names differently. */

/** A name without case and accents. */
export function plain(name: string): string {
  return name.normalize('NFKD').replace(/\p{M}/gu, '').trim().toLowerCase()
}

export function isSameName(one: string, other: string): boolean {
  return plain(one) === plain(other)
}

/** The same for one song, whichever service it comes from. */
export function songName(title = '', artist = ''): string {
  return `${plain(title)}\n${plain(artist)}`
}

/** The first song of each list, then the second of each, and so on, every song once. */
export function takingTurns(lists: ProviderTrack[][]): ProviderTrack[] {
  const songs = new Map<string, ProviderTrack>()
  const longest = Math.max(0, ...lists.map((list) => list.length))
  for (let turn = 0; turn < longest; turn++) {
    for (const list of lists) {
      const song = list[turn]
      if (song && !songs.has(song.sourceUrl)) songs.set(song.sourceUrl, song)
    }
  }
  return [...songs.values()]
}
