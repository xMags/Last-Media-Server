import { z } from 'zod'
import { sha256Hex } from '../auth/tokens.js'

/**
 * Music add-ons know their songs and pages by ids, while Last Music Player knows a song by
 * its address and a page by one id. Both are made here. They name the add-on by its own id,
 * to stay the same when the add-on is linked again.
 */

/** Goes into addresses as it is, so it may hold nothing that has a meaning there. */
const ID_PATTERN = '[\\w:~-][\\w.:~-]{0,255}'
export const Id = z.string().regex(new RegExp(`^${ID_PATTERN}$`))

// ---- Songs ------------------------------------------------------------------

/** Under the reserved `.invalid` name, which never resolves. */
const SONG_ADDRESS = new RegExp(`^https://addon\\.invalid/(${ID_PATTERN})/(${ID_PATTERN})$`)

/** The Player tells an episode or a live station from a song by an address of this form. */
const BROADCAST_ADDRESS = /^https:\/\/([a-z0-9-]{1,63})\.addon\.invalid\/(episodes|stations)\/([^/?#]+)$/
const HOST_NAME_PART = /^[a-z0-9-]{1,63}$/

export type BroadcastKind = 'episodes' | 'stations'

export interface AddonSong {
  addonId: string
  songId: string
  isStation: boolean
}

export function songAddress(addonId: string, songId: string): string {
  return `https://addon.invalid/${addonId}/${songId}`
}

/** Null when the add-on's id can't be part of a host name. */
export function broadcastAddress(addonId: string, kind: BroadcastKind, id: string): string | null {
  if (!HOST_NAME_PART.test(addonId)) return null
  return `https://${addonId}.addon.invalid/${kind}/${encodeURIComponent(id)}`
}

export function parseSongAddress(address: string): AddonSong | null {
  const [, addonId, songId] = SONG_ADDRESS.exec(address) ?? []
  if (addonId && songId) return { addonId, songId, isStation: false }

  const [, broadcaster, kind, encodedId] = BROADCAST_ADDRESS.exec(address) ?? []
  const id = Id.safeParse(decoded(encodedId ?? ''))
  if (!broadcaster || !id.success) return null
  return { addonId: broadcaster, songId: id.data, isStation: kind === 'stations' }
}

export function decoded(part: string): string | null {
  try {
    return decodeURIComponent(part)
  } catch {
    return null
  }
}

/** Whether an address is that of an episode or a live station, and not of a song. */
export function isBroadcast(address: string): boolean {
  return BROADCAST_ADDRESS.test(address)
}

/** The Player's own source of live radio. It finds and plays these stations without this server. */
const PLAYER_RADIO_ID = 'radiometa'

/** Whether an address is that of a live station the Player plays by itself. */
export function isPlayerStation(address: string): boolean {
  const station = parseSongAddress(address)
  return station?.addonId === PLAYER_RADIO_ID && station.isStation
}

const SONG_ID_LENGTH = 32

/** The Player drops a song without an id. This one leads nowhere, and is the same each time for one address. */
export function linkedSongId(address: string): string {
  return `x-${sha256Hex(address).slice(0, SONG_ID_LENGTH)}`
}

// ---- Pages ------------------------------------------------------------------

const PAGE_KINDS = ['album', 'artist', 'playlist', 'podcast', 'mood', 'country'] as const
export type PageKind = (typeof PAGE_KINDS)[number]

export interface AddonPage {
  addonId: string
  kind: PageKind
  id: string
}

/** Unlike any id of this server's own music, which has no `!`. */
const PAGE_ID = new RegExp(`^x!(${ID_PATTERN})!(${PAGE_KINDS.join('|')})!(${ID_PATTERN})$`)

export function pageId(page: AddonPage): string {
  return `x!${page.addonId}!${page.kind}!${page.id}`
}

export function parsePageId(id: string | undefined): AddonPage | null {
  const [, addonId, kind, ownId] = PAGE_ID.exec(id ?? '') ?? []
  if (!addonId || !kind || !ownId) return null
  // The pattern lets no other kind through.
  return { addonId, kind: kind as PageKind, id: ownId }
}
