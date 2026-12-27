import { z } from 'zod'
import { Id, type BroadcastKind, broadcastAddress, pageId, songAddress } from './musicAddress.js'
import { type ProviderTrack, Text, each, maybe } from './schemas.js'

/** The songs, albums, artists and lists in a music add-on's answers, as the rest of this server knows them. */

export interface LinkedAlbum {
  pageId: string
  title: string
  artist?: string
  artworkUrl?: string
  releaseType: 'album' | 'single' | 'ep'
  year?: number
}

export interface LinkedArtist {
  pageId: string
  name: string
  artworkUrl?: string
}

/** A playlist, or something else that opens as a list of songs: a podcast, a mood or a country. */
export interface LinkedPlaylist {
  pageId: string
  title: string
  curator?: string
  artworkUrl?: string
  trackCount?: number
  /** Set on a playlist that stands for a country: two capital letters. */
  countryCode?: string
}

const MAX_SONGS = 1000
const MAX_ITEMS = 200
const Name = Text(1024)
const Picture = maybe(Text(16_384))
const Artists = z.array(Name).max(50).nullish().catch(undefined)

// ---- Songs ------------------------------------------------------------------

const Song = z.object({
  id: Id,
  title: Name,
  artists: Artists,
  artistId: maybe(Id),
  album: maybe(Name),
  albumId: maybe(Id),
  durationMs: maybe(z.number().nonnegative()),
  artworkUrl: Picture,
})

export function songsOf(addonId: string, list: unknown): ProviderTrack[] {
  return each(Song, list, MAX_SONGS).map((song) => ({
    sourceUrl: songAddress(addonId, song.id),
    title: song.title,
    artist: namesOf(song.artists),
    album: song.album,
    durationMs: song.durationMs,
    artworkUrl: song.artworkUrl,
    albumCatalogId: song.albumId && pageId({ addonId, kind: 'album', id: song.albumId }),
    artistCatalogId: song.artistId && pageId({ addonId, kind: 'artist', id: song.artistId }),
  }))
}

const Episode = z.object({
  id: Id,
  title: Name,
  podcast: maybe(Name),
  podcastId: maybe(Id),
  durationMs: maybe(z.number().nonnegative()),
  artworkUrl: Picture,
})

export function episodesOf(addonId: string, list: unknown): ProviderTrack[] {
  return each(Episode, list, MAX_SONGS).flatMap((episode) =>
    broadcast(addonId, 'episodes', episode.id, {
      title: episode.title,
      artist: episode.podcast,
      album: episode.podcast,
      durationMs: episode.durationMs,
      artworkUrl: episode.artworkUrl,
      albumCatalogId: episode.podcastId && pageId({ addonId, kind: 'podcast', id: episode.podcastId }),
    }),
  )
}

/** A country's stations. The Player sorts them by language and music, so it needs many. */
const MAX_STATIONS = 400
const MAX_STATION_WORDS = 12
const MAX_TAGS_IN_LINE = 2
export const CountryCode = z.string().regex(/^[A-Za-z]{2}$/)
const countryNames = new Intl.DisplayNames(['en'], { type: 'region' })
const StationWords = maybe(z.array(Name).max(100).transform((words) => words.slice(0, MAX_STATION_WORDS)))
const Station = z.object({
  id: Id,
  name: Name,
  languages: StationWords,
  tags: StationWords,
  country: maybe(CountryCode),
  artworkUrl: Picture,
})

export function stationsOf(addonId: string, list: unknown): ProviderTrack[] {
  return each(Station, list, MAX_STATIONS).flatMap((station) =>
    broadcast(addonId, 'stations', station.id, {
      title: station.name,
      artist: aboutStation(station),
      artworkUrl: station.artworkUrl,
      languages: station.languages,
      tags: station.tags,
    }),
  )
}

/** The line under a station's name: what it plays, or else where it is from. */
function aboutStation({ name, tags, country }: z.infer<typeof Station>): string {
  if (tags?.length) return tags.slice(0, MAX_TAGS_IN_LINE).join(', ')
  return country ? countryName(country) : name
}

/** One episode or station, or none when the add-on can't have an address for it. */
function broadcast(addonId: string, kind: BroadcastKind, id: string, about: Omit<ProviderTrack, 'sourceUrl'>): ProviderTrack[] {
  const sourceUrl = broadcastAddress(addonId, kind, id)
  return sourceUrl ? [{ sourceUrl, ...about }] : []
}

// ---- Albums, artists and lists ----------------------------------------------

export const Album = z.object({
  id: Id,
  title: Name,
  artists: Artists,
  kind: z.enum(['album', 'single', 'ep']).catch('album'),
  year: maybe(z.number().int().min(1000).max(9999)),
  artworkUrl: Picture,
})

export function albumOf(addonId: string, album: z.infer<typeof Album>): LinkedAlbum {
  const { id, title, artists, kind, year, artworkUrl } = album
  return { pageId: pageId({ addonId, kind: 'album', id }), title, artist: namesOf(artists), artworkUrl, releaseType: kind, year }
}

export function albumsOf(addonId: string, list: unknown): LinkedAlbum[] {
  return each(Album, list, MAX_ITEMS).map((album) => albumOf(addonId, album))
}

export const Artist = z.object({ id: Id, name: Name, artworkUrl: Picture })

export function artistOf(addonId: string, artist: z.infer<typeof Artist>): LinkedArtist {
  return { pageId: pageId({ addonId, kind: 'artist', id: artist.id }), name: artist.name, artworkUrl: artist.artworkUrl }
}

export function artistsOf(addonId: string, list: unknown): LinkedArtist[] {
  return each(Artist, list, MAX_ITEMS).map((artist) => artistOf(addonId, artist))
}

export const Playlist = z.object({
  id: Id,
  title: Name,
  owner: maybe(Name),
  songCount: maybe(z.number().int().nonnegative()),
  artworkUrl: Picture,
})

export function playlistOf(addonId: string, playlist: z.infer<typeof Playlist>): LinkedPlaylist {
  const { id, title, owner, songCount, artworkUrl } = playlist
  return { pageId: pageId({ addonId, kind: 'playlist', id }), title, curator: owner, artworkUrl, trackCount: songCount }
}

export function playlistsOf(addonId: string, list: unknown): LinkedPlaylist[] {
  return each(Playlist, list, MAX_ITEMS).map((playlist) => playlistOf(addonId, playlist))
}

export const Podcast = z.object({ id: Id, title: Name, author: maybe(Name), artworkUrl: Picture })

export function podcastOf(addonId: string, podcast: z.infer<typeof Podcast>): LinkedPlaylist {
  const { id, title, author, artworkUrl } = podcast
  return { pageId: pageId({ addonId, kind: 'podcast', id }), title, curator: author, artworkUrl }
}

export function podcastsOf(addonId: string, list: unknown): LinkedPlaylist[] {
  return each(Podcast, list, MAX_ITEMS).map((podcast) => podcastOf(addonId, podcast))
}

const Mood = z.object({ id: Id, title: Name })

export function moodsOf(addonId: string, list: unknown): LinkedPlaylist[] {
  return each(Mood, list, MAX_ITEMS).map(({ id, title }) => ({ pageId: pageId({ addonId, kind: 'mood', id }), title }))
}

/** Countries with charts of their own, by name. */
export function countriesOf(addonId: string, list: unknown): LinkedPlaylist[] {
  return each(CountryCode, list, MAX_ITEMS)
    .map((code) => countryOf(addonId, code))
    .sort((one, other) => one.title.localeCompare(other.title))
}

export function countryOf(addonId: string, code: string): LinkedPlaylist {
  const id = code.toUpperCase()
  return { pageId: pageId({ addonId, kind: 'country', id }), title: countryName(id), countryCode: id }
}

function countryName(code: string): string {
  const id = code.toUpperCase()
  return countryNames.of(id) ?? id
}

function namesOf(artists: string[] | null | undefined): string | undefined {
  return artists?.join(', ') || undefined
}
