import { z } from 'zod'
import { sha256Hex } from '../auth/tokens.js'
import { LinkError, type LinkRequest } from './http.js'
import { Id, decoded } from './musicAddress.js'
import { songsOf } from './musicAddonItems.js'
import { type ProviderTrack, Text, each, maybe } from './schemas.js'

/**
 * Music add-ons: servers that speak the addon protocol of Last Music Player
 * (github.com/xMags/Last-Music-Addons) and give out one link holding their address and a
 * key, or the address alone when they need no key. Their calls differ from a music
 * provider's, so they are translated here and the rest of this server sees one kind of
 * linked music.
 */

const CONTRACT_VERSION = 1
/** What this server can pass on. It finds songs in an add-on's own lists and never asks it to match one. */
const PASSED_ON = ['search', 'home', 'moods', 'podcasts', 'stations', 'radio', 'import', 'lyrics', 'skips']
/** Of no use without another ability: stations nobody can play, or moods whose playlists can't be opened. */
const NEEDED_ABILITY: Partial<Record<string, string>> = {
  prepare: 'stream',
  skips: 'stream',
  podcasts: 'stream',
  stations: 'stream',
  radio: 'stream',
  import: 'stream',
  moods: 'pages',
}
/** Said of a link and of an add-on that needs a key since it was linked. */
export const NO_KEY = 'That link has no key in it. Copy the whole link the add-on gave you.'
const DERIVED_ID_LENGTH = 24
/** The longest text an add-on has to accept in a search. */
export const MAX_QUERY_LENGTH = 300
/** A playlist of a few thousand songs. */
const MAX_IMPORT_BYTES = 8 * 1024 * 1024

/** A manifest as an add-on sends it. */
export const MusicAddonAnswer = z.object({
  /** Not part of the contract, though many name one. */
  id: maybe(Id),
  name: Text(256),
  version: Text(64).optional().catch(undefined),
  contract: z.number().int(),
  capabilities: z.array(Text(64)).max(100),
  needsKey: maybe(z.boolean()),
  /** A whole address, or a path on the add-on's own. */
  logo: Text(2048).optional().catch(undefined),
})
export type MusicAddonAnswer = z.infer<typeof MusicAddonAnswer>

/** The same as it is saved: with an id, which the addresses of its songs and pages hold. */
export const MusicAddonManifest = MusicAddonAnswer.extend({ id: Id })
export type MusicAddonManifest = z.infer<typeof MusicAddonManifest>

/** Whether an add-on has an ability, and what that one needs to be of use. */
export function offers({ capabilities }: Pick<MusicAddonManifest, 'capabilities'>, ability: string): boolean {
  const needed = NEEDED_ABILITY[ability]
  return capabilities.includes(ability) && (needed === undefined || capabilities.includes(needed))
}

/** An add-on's songs; none when it only lists them, as this server has nowhere else to play them from. */
export function playableSongs(manifest: MusicAddonManifest, list: unknown): ProviderTrack[] {
  return offers(manifest, 'stream') ? songsOf(manifest.id, list) : []
}

/** Where an add-on is, and the key it is asked with; null when there is none. */
export interface MusicAddonPlace {
  address: string
  key: string | null
}

export interface MusicAddon extends MusicAddonPlace {
  manifest: MusicAddonManifest
}

/** The add-on whose link, without its /manifest.json, answered with this manifest. */
export function musicAddonBehind(link: string, answer: MusicAddonAnswer): MusicAddon {
  return musicAddonAt(answer.needsKey === false ? placeWithoutKey(link) : placeWithKey(link), answer)
}

/** The add-on at a place, when this server can use it. */
export function musicAddonAt({ address, key }: MusicAddonPlace, answer: MusicAddonAnswer): MusicAddon {
  if (answer.contract !== CONTRACT_VERSION) throw new LinkError('That add-on needs a newer version of this server.')
  if (!PASSED_ON.some((ability) => offers(answer, ability))) throw new LinkError(nothingToPassOn(answer))

  const manifest = { ...answer, id: answer.id ?? idFromAddress(address) }
  if (answer.needsKey === false) return { address, key: null, manifest }
  if (!key) throw new LinkError(NO_KEY)
  return { address, key, manifest }
}

/** Takes a link apart: <address>/<key>. */
export function placeWithKey(link: string): MusicAddonPlace {
  const { origin, pathname } = new URL(link)
  const slash = pathname.lastIndexOf('/')
  return { address: `${origin}${pathname.slice(0, slash)}`, key: decoded(pathname.slice(slash + 1)) }
}

/** The link of an add-on without a key is its address. */
export function placeWithoutKey(link: string): MusicAddonPlace {
  const { origin, pathname } = new URL(link)
  return { address: `${origin}${pathname.replace(/\/+$/, '')}`, key: null }
}

/**
 * An id for an add-on that names none: the same each time it is read, as people's saved songs
 * hold it. It has to fit in a host name too (broadcastAddress).
 */
function idFromAddress(address: string): string {
  return `addon-${sha256Hex(address).slice(0, DERIVED_ID_LENGTH)}`
}

function nothingToPassOn({ capabilities }: MusicAddonAnswer): string {
  const lacksOnlyStream = PASSED_ON.some((ability) => capabilities.includes(ability) && NEEDED_ABILITY[ability] === 'stream')
  if (lacksOnlyStream) return "That add-on can't play what it lists, so this server can't pass it on."
  return 'That add-on has nothing of its own to pass on: no search, Home rows, podcasts, live radio, similar songs, playlist import or lyrics.'
}

export function musicAddonLogo(address: string, manifest: MusicAddonManifest): string | null {
  if (!manifest.logo) return null
  if (manifest.logo.startsWith('/')) return `${address}${manifest.logo}`
  return /^https?:\/\//i.test(manifest.logo) ? manifest.logo : null
}

// ---- Calls ------------------------------------------------------------------

/** One request to an add-on, and how to read its answer; null when that can't be used. */
export interface MusicAddonCall<T> {
  path: string
  request: Pick<LinkRequest, 'method' | 'body' | 'maxBytes'>
  read: (answer: unknown) => T | null
}

/** Songs as a music provider lists them. */
export interface SongResults {
  results: ProviderTrack[]
  /** What the list is called, when it has a name. */
  title?: string
}

/** Songs by name; null when the add-on can't be searched. */
export function searchCall(manifest: MusicAddonManifest, query: string): MusicAddonCall<SongResults> | null {
  if (!offers(manifest, 'search')) return null
  const parameters = new URLSearchParams({ q: query.slice(0, MAX_QUERY_LENGTH), kind: 'songs' })
  return { path: `/v1/search?${parameters}`, request: {}, read: (answer) => songResults(manifest, answer) }
}

/** What to find similar songs for: a song or artist of the add-on's own, or any other song by its name. */
export type RadioSeed = { songId: string } | { artistId: string } | { title: string; artists: string[] }

/** Songs that go with the seed; null when the add-on doesn't offer this. */
export function radioCall(manifest: MusicAddonManifest, seed: RadioSeed): MusicAddonCall<SongResults> | null {
  if (!offers(manifest, 'radio')) return null
  return { path: '/v1/radio', request: { method: 'POST', body: seed }, read: (answer) => songResults(manifest, answer) }
}

/** The songs behind a playlist's or album's address; null when the add-on doesn't offer this. */
export function importCall(manifest: MusicAddonManifest, url: string): MusicAddonCall<SongResults> | null {
  if (!offers(manifest, 'import')) return null
  return {
    path: '/v1/import',
    request: { method: 'POST', body: { url }, maxBytes: MAX_IMPORT_BYTES },
    read: (answer) => songResults(manifest, answer),
  }
}

const Titled = z.object({ title: maybe(Text(1024)), songs: z.unknown() })

function songResults(manifest: MusicAddonManifest, answer: unknown): SongResults {
  const list = Titled.safeParse(answer).data
  return { results: playableSongs(manifest, list?.songs), title: list?.title }
}

/**
 * A song's lyrics, for what the Player says about it; null when the add-on doesn't offer this or has none.
 * `songId` is left out for a song the add-on doesn't know, which it then looks for by name.
 */
export function lyricsCall(manifest: MusicAddonManifest, songId: string | undefined, about: URLSearchParams): MusicAddonCall<object> | null {
  if (!offers(manifest, 'lyrics')) return null
  const artist = about.get('artist')
  const body = {
    songId,
    title: about.get('title') ?? '',
    artists: artist ? [artist] : [],
    album: about.get('album') || undefined,
    durationMs: Number(about.get('durationMs')) || undefined,
  }
  return { path: '/v1/lyrics', request: { method: 'POST', body }, read: providerLyrics }
}

/** A part of a video that isn't the song, such as talking before it. */
const Skip = z.object({ startMs: z.number().int().nonnegative(), endMs: z.number().int().positive() })
export type Skip = z.infer<typeof Skip>

const MAX_SKIPS = 100
const Skips = z.object({ skips: z.unknown() })

/** What to pass over in a song; null when the add-on doesn't offer this. */
export function skipsCall(manifest: MusicAddonManifest, songId: string): MusicAddonCall<Skip[]> | null {
  if (!offers(manifest, 'skips')) return null
  return {
    path: `/v1/skips/${songId}`,
    request: {},
    read: (answer) => each(Skip, Skips.safeParse(answer).data?.skips, MAX_SKIPS).filter((skip) => skip.endMs > skip.startMs),
  }
}

const Lyrics = z.object({ text: Text(200_000).min(1), source: Text(1024).optional() })

function providerLyrics(answer: unknown): object | null {
  const lyrics = Lyrics.safeParse(answer)
  if (!lyrics.success) return null

  const { text, source } = lyrics.data
  // An add-on's source has to be shown below its lyrics, and the Player shows only the text.
  return { found: true, source, plain: source ? `${text}\n\n${source}` : text }
}
