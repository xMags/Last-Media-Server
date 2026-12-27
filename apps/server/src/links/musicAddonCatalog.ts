import { z } from 'zod'
import { sha256Hex } from '../auth/tokens.js'
import { MAX_QUERY_LENGTH, type MusicAddonCall, type MusicAddonManifest } from './musicAddon.js'
import {
  Album,
  Artist,
  CountryCode,
  type LinkedAlbum,
  type LinkedArtist,
  type LinkedPlaylist,
  Playlist,
  Podcast,
  albumOf,
  albumsOf,
  artistOf,
  artistsOf,
  countriesOf,
  countryOf,
  episodesOf,
  moodsOf,
  playlistOf,
  playlistsOf,
  podcastOf,
  podcastsOf,
  songsOf,
  stationsOf,
} from './musicAddonItems.js'
import { type ProviderTrack, Text, each, maybe } from './schemas.js'

/** The calls for a music add-on's catalogue: searching everything, its pages, and the rows it has for Home. */

const Description = maybe(Text(20_000))
/** Read entry by entry later on (musicAddonItems.ts), and often left out: a Home row holds only one of its lists. */
const List = z.unknown().optional()

/** The country whose charts and listeners an answer is for: two capital letters, or none for the whole world. */
export type Country = string

function withCountry(path: string, country: Country, parameters: Record<string, string> = {}): string {
  const query = new URLSearchParams({ ...parameters, ...(country && { country }) }).toString()
  return query ? `${path}?${query}` : path
}

// ---- Search -----------------------------------------------------------------

export interface LinkedSearch {
  songs: ProviderTrack[]
  /** Some music, live recordings above all, exists only as a video. */
  videos: ProviderTrack[]
  albums: LinkedAlbum[]
  artists: LinkedArtist[]
  playlists: LinkedPlaylist[]
  podcasts: LinkedPlaylist[]
  /** The list whose first entry matches best of all, when one stands out. */
  top?: 'songs' | 'albums' | 'artists' | 'playlists'
}

const SearchAnswer = z.object({
  top: maybe(z.enum(['songs', 'albums', 'artists', 'playlists'])),
  songs: List,
  videos: List,
  albums: List,
  artists: List,
  playlists: List,
  podcasts: List,
})

export function findCall({ id }: MusicAddonManifest, query: string, country: Country): MusicAddonCall<LinkedSearch> {
  return {
    path: withCountry('/v1/search', country, { q: query.slice(0, MAX_QUERY_LENGTH) }),
    request: {},
    read: (answer) => {
      const found = SearchAnswer.safeParse(answer).data
      if (!found) return null
      return {
        songs: songsOf(id, found.songs),
        videos: songsOf(id, found.videos),
        albums: albumsOf(id, found.albums),
        artists: artistsOf(id, found.artists),
        playlists: playlistsOf(id, found.playlists),
        podcasts: podcastsOf(id, found.podcasts),
        top: found.top,
      }
    },
  }
}

// ---- Pages ------------------------------------------------------------------

export interface LinkedAlbumPage {
  album: LinkedAlbum
  description?: string
  songs: ProviderTrack[]
}

export interface LinkedPlaylistPage {
  playlist: LinkedPlaylist
  description?: string
  songs: ProviderTrack[]
}

export interface LinkedArtistPage {
  artist: LinkedArtist
  description?: string
  songs: ProviderTrack[]
  albums: LinkedAlbum[]
  singles: LinkedAlbum[]
  videos: ProviderTrack[]
  playlists: LinkedPlaylist[]
  similarArtists: LinkedArtist[]
}

const AlbumAnswer = Album.extend({ description: Description, songs: List })

export function albumCall(manifest: MusicAddonManifest, id: string, country: Country): MusicAddonCall<LinkedAlbumPage> | null {
  if (!manifest.capabilities.includes('pages')) return null
  return {
    path: withCountry(`/v1/albums/${id}`, country),
    request: {},
    read: (answer) => {
      const page = AlbumAnswer.safeParse(answer).data
      if (!page) return null
      return { album: albumOf(manifest.id, page), description: page.description, songs: songsOf(manifest.id, page.songs) }
    },
  }
}

const PlaylistAnswer = Playlist.extend({ description: Description, songs: List })

export function playlistCall(manifest: MusicAddonManifest, id: string, country: Country): MusicAddonCall<LinkedPlaylistPage> | null {
  if (!manifest.capabilities.includes('pages')) return null
  return {
    path: withCountry(`/v1/playlists/${id}`, country),
    request: {},
    read: (answer) => {
      const page = PlaylistAnswer.safeParse(answer).data
      if (!page) return null
      return { playlist: playlistOf(manifest.id, page), description: page.description, songs: songsOf(manifest.id, page.songs) }
    },
  }
}

const ArtistAnswer = Artist.extend({
  description: Description,
  songs: List,
  albums: List,
  singles: List,
  videos: List,
  playlists: List,
  similarArtists: List,
})

export function artistCall(manifest: MusicAddonManifest, id: string, country: Country): MusicAddonCall<LinkedArtistPage> | null {
  if (!manifest.capabilities.includes('pages')) return null
  return {
    path: withCountry(`/v1/artists/${id}`, country),
    request: {},
    read: (answer) => {
      const page = ArtistAnswer.safeParse(answer).data
      if (!page) return null
      return {
        artist: artistOf(manifest.id, page),
        description: page.description,
        songs: songsOf(manifest.id, page.songs),
        albums: albumsOf(manifest.id, page.albums),
        singles: albumsOf(manifest.id, page.singles),
        videos: songsOf(manifest.id, page.videos),
        playlists: playlistsOf(manifest.id, page.playlists),
        similarArtists: artistsOf(manifest.id, page.similarArtists),
      }
    },
  }
}

const PodcastAnswer = Podcast.extend({ description: Description, episodes: List })

/** A show, with its episodes as songs. */
export function podcastCall(manifest: MusicAddonManifest, id: string, country: Country): MusicAddonCall<LinkedPlaylistPage> | null {
  if (!manifest.capabilities.includes('podcasts')) return null
  return {
    path: withCountry(`/v1/podcasts/${id}`, country),
    request: {},
    read: (answer) => {
      const page = PodcastAnswer.safeParse(answer).data
      if (!page) return null
      return { playlist: podcastOf(manifest.id, page), description: page.description, songs: episodesOf(manifest.id, page.episodes) }
    },
  }
}

/** What is behind a mood, genre or decade. */
export interface LinkedMood {
  title: string
  playlists: LinkedPlaylist[]
}

const MAX_ROWS = 50
const MoodRow = z.object({ playlists: List })
const MoodAnswer = z.object({ title: Text(1024), rows: List })

export function moodCall(manifest: MusicAddonManifest, id: string, country: Country): MusicAddonCall<LinkedMood> | null {
  if (!offersMoods(manifest)) return null
  return {
    path: withCountry(`/v1/moods/${id}`, country),
    request: {},
    read: (answer) => {
      const mood = MoodAnswer.safeParse(answer).data
      if (!mood) return null
      const rows = each(MoodRow, mood.rows, MAX_ROWS)
      return { title: mood.title, playlists: rows.flatMap((row) => playlistsOf(manifest.id, row.playlists)) }
    },
  }
}

/** A mood leads to playlists, so it is of no use without their pages. */
function offersMoods({ capabilities }: MusicAddonManifest): boolean {
  return capabilities.includes('moods') && capabilities.includes('pages')
}

// ---- Rows for Home ----------------------------------------------------------

type RowItems =
  | { kind: 'song'; items: ProviderTrack[] }
  | { kind: 'album'; items: LinkedAlbum[] }
  | { kind: 'artist'; items: LinkedArtist[] }
  | { kind: 'playlist'; items: LinkedPlaylist[] }

export type LinkedRow = RowItems & {
  /** Letters, digits and dashes, and the same from one answer to the next. */
  id: string
  title: string
  /** What the row is, to show each kind once when several add-ons have it. */
  category?: string
  /** Whose list it is, when it isn't the whole world's. */
  country?: string
}

export const TOP_SONGS = 'top-songs'

/** Everything an add-on has for Home, a call for each part so that a slow one doesn't hold up the others. */
export function homeCalls(manifest: MusicAddonManifest, country: Country): Array<MusicAddonCall<LinkedRow[]>> {
  const offers = (capability: string) => manifest.capabilities.includes(capability)
  const calls = [
    offers('home') && homeCall(manifest, country),
    offersMoods(manifest) && moodsCall(manifest, country),
    offers('podcasts') && podcastsCall(manifest, country),
    offers('stations') && stationsCall(manifest, country),
  ]
  return calls.filter((call) => call !== false)
}

const HomeRow = z.object({
  id: Text(256),
  title: Text(256),
  category: maybe(Text(64)),
  language: maybe(Text(16)),
  country: maybe(CountryCode),
  songs: List,
  albums: List,
  artists: List,
  playlists: List,
  countries: List,
})
const HomeAnswer = z.object({ rows: List })

function homeCall({ id: addonId }: MusicAddonManifest, country: Country): MusicAddonCall<LinkedRow[]> {
  return {
    path: withCountry('/v1/home', country),
    request: {},
    read: (answer) => {
      const rows = each(HomeRow, HomeAnswer.safeParse(answer).data?.rows, MAX_ROWS)
      return withItems(
        rows.map((row) => ({
          id: rowId(addonId, row.id),
          title: row.title,
          category: row.category && [row.category, row.language].filter(Boolean).join(' '),
          country: row.country,
          ...rowItems(addonId, row),
        })),
      )
    },
  }
}

/** The one list a row holds. */
function rowItems(addonId: string, row: z.infer<typeof HomeRow>): RowItems {
  if (row.songs) return { kind: 'song', items: songsOf(addonId, row.songs) }
  if (row.albums) return { kind: 'album', items: albumsOf(addonId, row.albums) }
  if (row.artists) return { kind: 'artist', items: artistsOf(addonId, row.artists) }
  if (row.countries) return { kind: 'playlist', items: countriesOf(addonId, row.countries) }
  return { kind: 'playlist', items: playlistsOf(addonId, row.playlists) }
}

/** A country opens as the songs at the top there: what Home would show its listeners. */
export function countryCall(manifest: MusicAddonManifest, code: string): MusicAddonCall<LinkedPlaylistPage> | null {
  if (!manifest.capabilities.includes('home')) return null
  return {
    path: withCountry('/v1/home', code),
    request: {},
    read: (answer) => {
      const rows = each(HomeRow, HomeAnswer.safeParse(answer).data?.rows, MAX_ROWS)
      const top = rows.find((row) => row.songs && row.category === TOP_SONGS) ?? rows.find((row) => row.songs)
      const songs = songsOf(manifest.id, top?.songs)
      if (!songs.length) return null
      return {
        playlist: { ...countryOf(manifest.id, code), trackCount: songs.length },
        description: 'What people there listen to most now.',
        songs,
      }
    },
  }
}

const MoodsAnswer = z.object({ moods: List, genres: List, decades: List })

function moodsCall({ id }: MusicAddonManifest, country: Country): MusicAddonCall<LinkedRow[]> {
  return {
    path: withCountry('/v1/moods', country),
    request: {},
    read: (answer) => {
      const tiles = MoodsAnswer.safeParse(answer).data
      return withItems([
        playlistRow(id, 'moods', 'Moods', moodsOf(id, tiles?.moods)),
        playlistRow(id, 'genres', 'Genres', moodsOf(id, tiles?.genres)),
        playlistRow(id, 'decades', 'Decades', moodsOf(id, tiles?.decades)),
      ])
    },
  }
}

const PodcastsAnswer = z.object({ podcasts: List })

export function podcastsCall({ id }: MusicAddonManifest, country: Country): MusicAddonCall<LinkedRow[]> {
  return {
    path: withCountry('/v1/podcasts', country),
    request: {},
    read: (answer) => withItems([playlistRow(id, 'podcasts', 'Podcasts', podcastsOf(id, PodcastsAnswer.safeParse(answer).data?.podcasts))]),
  }
}

const StationsAnswer = z.object({ stations: List })

export function stationsCall({ id }: MusicAddonManifest, country: Country): MusicAddonCall<LinkedRow[]> {
  return {
    path: withCountry('/v1/stations', country),
    request: {},
    read: (answer) => {
      const items = stationsOf(id, StationsAnswer.safeParse(answer).data?.stations)
      return withItems([{ id: rowId(id, 'stations'), title: 'Live radio', category: 'stations', kind: 'song', items }])
    },
  }
}

/** Stations by name, whatever country they are in. */
export function stationsNamedCall({ id }: MusicAddonManifest, name: string): MusicAddonCall<ProviderTrack[]> {
  return {
    path: `/v1/stations?${new URLSearchParams({ q: name.slice(0, MAX_QUERY_LENGTH) })}`,
    request: {},
    read: (answer) => stationsOf(id, StationsAnswer.safeParse(answer).data?.stations),
  }
}

function playlistRow(addonId: string, category: string, title: string, items: LinkedPlaylist[]): LinkedRow {
  return { id: rowId(addonId, category), title, category, kind: 'playlist', items }
}

const ROW_ID_LENGTH = 24

function rowId(addonId: string, ownId: string): string {
  return `x-${sha256Hex(`${addonId}\n${ownId}`).slice(0, ROW_ID_LENGTH)}`
}

function withItems(rows: LinkedRow[]): LinkedRow[] {
  return rows.filter((row) => row.items.length > 0)
}
