import { z } from 'zod'
import { LinkError, type LinkRequest } from './http.js'
import { Id, decoded } from './musicAddress.js'
import { songsOf } from './musicAddonItems.js'
import { type ProviderTrack, Text, each, maybe } from './schemas.js'

/**
 * Music add-ons: servers that speak Last Music Player's playback addon contract
 * (docs/PLAYBACK_ADDONS.md in that project) and give out one link holding their address
 * and a key. Their calls differ from a music provider's, so they are translated here and
 * the rest of this server sees one kind of linked music.
 */

const CONTRACT_VERSION = 1
/** The longest text an add-on has to accept in a search. */
export const MAX_QUERY_LENGTH = 300
/** A playlist of a few thousand songs. */
const MAX_IMPORT_BYTES = 8 * 1024 * 1024

export const MusicAddonManifest = z.object({
  id: Id,
  name: Text(256),
  version: Text(64).optional().catch(undefined),
  contract: z.number().int(),
  capabilities: z.array(Text(64)).max(100),
  /** A whole address, or a path on the add-on's own. */
  logo: Text(2048).optional().catch(undefined),
})
export type MusicAddonManifest = z.infer<typeof MusicAddonManifest>

/** Takes an add-on's link, without its /manifest.json, apart: <address>/<key>. */
export function readMusicAddonLink(link: string, manifest: MusicAddonManifest): { address: string; key: string } {
  if (manifest.contract !== CONTRACT_VERSION) throw new LinkError('That add-on needs a newer version of this server.')
  if (!manifest.capabilities.includes('search')) throw new LinkError("That add-on can't be searched, so its songs can't be passed on.")

  const { origin, pathname } = new URL(link)
  const slash = pathname.lastIndexOf('/')
  const key = decoded(pathname.slice(slash + 1))
  if (!key) throw new LinkError('That link has no key in it. Copy the whole link the add-on gave you.')
  return { address: `${origin}${pathname.slice(0, slash)}`, key }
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

export function searchCall(manifest: MusicAddonManifest, query: string): MusicAddonCall<SongResults> {
  const parameters = new URLSearchParams({ q: query.slice(0, MAX_QUERY_LENGTH), kind: 'songs' })
  return { path: `/v1/search?${parameters}`, request: {}, read: (answer) => songResults(manifest, answer) }
}

/** What to find similar songs for: a song or artist of the add-on's own, or any other song by its name. */
export type RadioSeed = { songId: string } | { artistId: string } | { title: string; artists: string[] }

/** Songs that go with the seed; null when the add-on doesn't offer this. */
export function radioCall(manifest: MusicAddonManifest, seed: RadioSeed): MusicAddonCall<SongResults> | null {
  if (!manifest.capabilities.includes('radio')) return null
  return { path: '/v1/radio', request: { method: 'POST', body: seed }, read: (answer) => songResults(manifest, answer) }
}

/** The songs behind a playlist's or album's address; null when the add-on doesn't offer this. */
export function importCall(manifest: MusicAddonManifest, url: string): MusicAddonCall<SongResults> | null {
  if (!manifest.capabilities.includes('import')) return null
  return {
    path: '/v1/import',
    request: { method: 'POST', body: { url }, maxBytes: MAX_IMPORT_BYTES },
    read: (answer) => songResults(manifest, answer),
  }
}

const Titled = z.object({ title: maybe(Text(1024)), songs: z.unknown() })

function songResults(manifest: MusicAddonManifest, answer: unknown): SongResults {
  const list = Titled.safeParse(answer).data
  return { results: songsOf(manifest.id, list?.songs), title: list?.title }
}

/**
 * A song's lyrics, for what the Player says about it; null when the add-on doesn't offer this.
 * `songId` is left out for a song the add-on doesn't know, which it then looks for by name.
 */
export function lyricsCall(manifest: MusicAddonManifest, songId: string | undefined, about: URLSearchParams): MusicAddonCall<object> | null {
  if (!manifest.capabilities.includes('lyrics')) return null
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
  if (!manifest.capabilities.includes('skips')) return null
  return {
    path: `/v1/skips/${songId}`,
    request: {},
    read: (answer) => each(Skip, Skips.safeParse(answer).data?.skips, MAX_SKIPS).filter((skip) => skip.endMs > skip.startMs),
  }
}

const Lyrics = z.object({ text: Text(200_000).min(1), source: Text(1024).optional() })

function providerLyrics(answer: unknown): object {
  const lyrics = Lyrics.safeParse(answer)
  if (!lyrics.success) return { found: false }

  const { text, source } = lyrics.data
  // An add-on's source has to be shown below its lyrics, and the Player shows only the text.
  return { found: true, source, plain: source ? `${text}\n\n${source}` : text }
}
