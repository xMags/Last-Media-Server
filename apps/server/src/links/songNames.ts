import type { ProviderTrack } from './schemas.js'

/** Telling songs and artists apart by what they are called, across services that write names differently. */

const ACCENTS = /[\u0300-\u036f]/g
const PUNCTUATION = /[^\p{L}\p{M}\p{N}]/gu

/** A name without what services write differently: case, accents, spaces and punctuation. */
export function plain(name: string): string {
  const lowered = name.normalize('NFKD').replace(ACCENTS, '').trim().toLowerCase()
  // Some names are nothing but punctuation.
  return lowered.replace(PUNCTUATION, '') || lowered
}

export function isSameName(one: string, other: string): boolean {
  return plain(one) === plain(other)
}

/** The same for one song, whichever service it comes from. Not every service names all of its artists. */
export function songName(title = '', artist = ''): string {
  const [firstArtist = ''] = artist.split(/[,;]/)
  return `${plain(title)}\n${plain(firstArtist)}`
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
