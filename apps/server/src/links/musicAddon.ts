import { z } from 'zod'
import { LinkError, type LinkRequest } from './http.js'

/**
 * Music add-ons: servers that speak Last Music Player's playback addon contract
 * (docs/PLAYBACK_ADDONS.md in that project) and give out one link holding their address
 * and a key. Their calls differ from a music provider's, so they are translated here and
 * the rest of this server sees one kind of linked music.
 */

const CONTRACT_VERSION = 1
/** The longest text an add-on has to accept in a search. */
const MAX_QUERY_LENGTH = 300
/** A playlist of a few thousand songs. */
const MAX_IMPORT_BYTES = 8 * 1024 * 1024

const Text = (max: number) => z.string().max(max)
/** Goes into addresses as it is, so it may hold nothing that has a meaning there. */
const ID_PATTERN = '[\\w:~-][\\w.:~-]{0,255}'
const Id = z.string().regex(new RegExp(`^${ID_PATTERN}$`))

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
  const key = decodedPart(pathname.slice(slash + 1))
  if (!key) throw new LinkError('That link has no key in it. Copy the whole link the add-on gave you.')
  return { address: `${origin}${pathname.slice(0, slash)}`, key }
}

function decodedPart(part: string): string | null {
  try {
    return decodeURIComponent(part)
  } catch {
    return null
  }
}

export function musicAddonLogo(address: string, manifest: MusicAddonManifest): string | null {
  if (!manifest.logo) return null
  if (manifest.logo.startsWith('/')) return `${address}${manifest.logo}`
  return /^https?:\/\//i.test(manifest.logo) ? manifest.logo : null
}

// ---- Songs ------------------------------------------------------------------

/**
 * An add-on's songs have ids, not addresses, while the Player knows a linked song by its
 * address. So each gets one under the reserved `.invalid` name, which never resolves. It
 * names the add-on by its own id, to stay the same when the add-on is linked again.
 */
const SONG_ADDRESS = new RegExp(`^https://addon\\.invalid/(${ID_PATTERN})/(${ID_PATTERN})$`)

export interface AddonSong {
  addonId: string
  songId: string
}

const songAddress = (song: AddonSong) => `https://addon.invalid/${song.addonId}/${song.songId}`

export function parseSongAddress(address: string): AddonSong | null {
  const [, addonId, songId] = SONG_ADDRESS.exec(address) ?? []
  return addonId && songId ? { addonId, songId } : null
}

const Song = z.object({
  id: Id,
  title: Text(1024),
  artists: z.array(Text(1024)).max(50).nullish(),
  album: Text(1024).optional(),
  durationMs: z.number().nonnegative().optional(),
  artworkUrl: Text(16_384).optional(),
})

/** The songs of an answer, as a provider would list them; one bad entry doesn't sink the rest. */
function songResults(manifest: MusicAddonManifest, answer: unknown): { results: object[] } {
  const songs = (answer as { songs?: unknown } | null)?.songs
  if (!Array.isArray(songs)) return { results: [] }

  const results = songs.flatMap((entry) => {
    const song = Song.safeParse(entry)
    if (!song.success) return []
    const { id, artists, ...details } = song.data
    return [{ ...details, artist: artists?.join(', ') || undefined, sourceUrl: songAddress({ addonId: manifest.id, songId: id }) }]
  })
  return { results }
}

// ---- Calls ------------------------------------------------------------------

/** One request to an add-on, and how to read its answer as a provider's. */
export interface MusicAddonCall {
  path: string
  request: Pick<LinkRequest, 'method' | 'body' | 'maxBytes'>
  read: (answer: unknown) => unknown
}

export function searchCall(manifest: MusicAddonManifest, query: string): MusicAddonCall {
  const parameters = new URLSearchParams({ q: query.slice(0, MAX_QUERY_LENGTH), kind: 'songs' })
  return { path: `/v1/search?${parameters}`, request: {}, read: (answer) => songResults(manifest, answer) }
}

/** Songs that go with one; null when the add-on doesn't offer this. */
export function radioCall(manifest: MusicAddonManifest, songId: string): MusicAddonCall | null {
  if (!manifest.capabilities.includes('radio')) return null
  return { path: '/v1/radio', request: { method: 'POST', body: { songId } }, read: (answer) => songResults(manifest, answer) }
}

/** The songs behind a playlist's or album's address; null when the add-on doesn't offer this. */
export function importCall(manifest: MusicAddonManifest, url: string): MusicAddonCall | null {
  if (!manifest.capabilities.includes('import')) return null
  return {
    path: '/v1/import',
    request: { method: 'POST', body: { url }, maxBytes: MAX_IMPORT_BYTES },
    read: (answer) => songResults(manifest, answer),
  }
}

/** A song's lyrics, for what the Player says about it; null when the add-on doesn't offer this. */
export function lyricsCall(manifest: MusicAddonManifest, songId: string, about: URLSearchParams): MusicAddonCall | null {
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

const Lyrics = z.object({ text: Text(200_000).min(1), source: Text(1024).optional() })

function providerLyrics(answer: unknown): object {
  const lyrics = Lyrics.safeParse(answer)
  if (!lyrics.success) return { found: false }

  const { text, source } = lyrics.data
  // An add-on's source has to be shown below its lyrics, and the Player shows only the text.
  return { found: true, source, plain: source ? `${text}\n\n${source}` : text }
}
