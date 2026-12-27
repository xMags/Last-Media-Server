import type { LinkedArtistPage } from '../links/musicAddonCatalog.js'
import { plain, songName } from '../links/songNames.js'
import type { AlbumRow, ArtistRow, TrackRow } from '../music/catalog.js'
import { releaseType } from '../music/releaseType.js'
import type { AccountShapes } from './common.js'
import {
  linkedAlbumItem,
  linkedArtistItem,
  linkedArtistJson,
  linkedPlaylistItem,
  linkedReleaseJson,
  linkedSongItem,
  linkedTrackJson,
  pictureOf,
} from './linkedShapes.js'

/**
 * An artist's page, from this server's own music, a linked service, or both. The Player has
 * two kinds of artist page: one opened by id from Home, one by identity from search and the
 * library. They hold the same and write it differently.
 */
export interface ArtistPage {
  artist: Entry
  songs: Entry[]
  albums: Entry[]
  singles: Entry[]
  videos: Entry[]
  playlists: Entry[]
  similarArtists: Entry[]
}

interface Entry {
  /** Tells the same thing from two sources. */
  name: string
  onIdPages: object
  onIdentityPages: object
}

/** The songs a page shows of an own artist; "See all" has the rest. */
export const OWN_TOP_SONGS = 10
const MAX_GENRES = 32

interface OwnArtist {
  artist: ArtistRow
  picture: string | undefined
  songs: TrackRow[]
  releases: AlbumRow[]
}

export function ownArtistPage(shapes: AccountShapes, { artist, picture, songs, releases }: OwnArtist): ArtistPage {
  const genreNames = [...new Set(releases.flatMap((release) => release.genre ?? []))].slice(0, MAX_GENRES)
  const entriesOf = (albums: AlbumRow[]) =>
    albums.map((album) => ({ name: plain(album.name), onIdPages: shapes.albumItem(album), onIdentityPages: shapes.releaseJson(album) }))
  return {
    artist: {
      name: plain(artist.name),
      onIdPages: shapes.artistItem(artist, picture),
      onIdentityPages: { ...shapes.providerArtistJson(artist, picture), genreNames },
    },
    songs: songs.map((song) => ({ name: songName(song.title, song.artistName), onIdPages: shapes.songItem(song), onIdentityPages: shapes.trackJson(song) })),
    albums: entriesOf(releases.filter((release) => releaseType(release) === 'album')),
    singles: entriesOf(releases.filter((release) => releaseType(release) !== 'album')),
    videos: [],
    playlists: [],
    similarArtists: [],
  }
}

export function linkedArtistPage(page: LinkedArtistPage): ArtistPage {
  const songsOf = (songs: LinkedArtistPage['songs']) =>
    songs.map((song) => ({ name: songName(song.title, song.artist), onIdPages: linkedSongItem(song), onIdentityPages: linkedTrackJson(song) }))
  const albumsOf = (albums: LinkedArtistPage['albums']) =>
    albums.map((album) => ({ name: plain(album.title), onIdPages: linkedAlbumItem(album), onIdentityPages: linkedReleaseJson(album) }))
  const { artist, description } = page
  return {
    artist: {
      name: plain(artist.name),
      onIdPages: { ...linkedArtistItem(artist), description },
      onIdentityPages: { ...linkedArtistJson(artist), biography: description, genreNames: [] },
    },
    songs: songsOf(page.songs),
    albums: albumsOf(page.albums),
    singles: albumsOf(page.singles),
    videos: songsOf(page.videos),
    playlists: page.playlists.map((playlist) => ({ name: plain(playlist.title), onIdPages: linkedPlaylistItem(playlist), onIdentityPages: linkedPlaylistItem(playlist) })),
    similarArtists: page.similarArtists.map((similar) => ({ name: plain(similar.name), onIdPages: linkedArtistItem(similar), onIdentityPages: linkedArtistJson(similar) })),
  }
}

/** An own artist's page with what a linked service adds: a photo, what they did besides, and who is like them. */
export function withLinkedPage(own: ArtistPage, linked: LinkedArtistPage): ArtistPage {
  const more = linkedArtistPage(linked)
  const artworkUrl = pictureOf(linked.artist)
  const releases = [...own.albums, ...own.singles]
  return {
    artist: {
      name: own.artist.name,
      onIdPages: { ...own.artist.onIdPages, ...(artworkUrl && { artworkUrl }), description: linked.description },
      onIdentityPages: { ...own.artist.onIdentityPages, ...(artworkUrl && { artworkUrl }), biography: linked.description },
    },
    songs: [...own.songs, ...missingFrom(own.songs, more.songs)],
    albums: [...own.albums, ...missingFrom(releases, more.albums)],
    singles: [...own.singles, ...missingFrom(releases, more.singles)],
    videos: more.videos,
    playlists: more.playlists,
    similarArtists: more.similarArtists,
  }
}

function missingFrom(own: Entry[], others: Entry[]): Entry[] {
  const names = new Set(own.map((entry) => entry.name))
  return others.filter((entry) => !names.has(entry.name))
}

const onIdPages = (entry: Entry) => entry.onIdPages
const onIdentityPages = (entry: Entry) => entry.onIdentityPages

export function artistPageById(page: ArtistPage) {
  return {
    artist: page.artist.onIdPages,
    topSongs: page.songs.map(onIdPages),
    albums: page.albums.map(onIdPages),
    singles: page.singles.map(onIdPages),
    videos: page.videos.map(onIdPages),
    playlists: page.playlists.map(onIdPages),
    similarArtists: page.similarArtists.map(onIdPages),
  }
}

export function artistPageByIdentity(page: ArtistPage) {
  return {
    artist: page.artist.onIdentityPages,
    topSongs: page.songs.map(onIdentityPages),
    releases: [...page.albums, ...page.singles].map(onIdentityPages),
    videos: page.videos.map(onIdentityPages),
    playlists: page.playlists.map(onIdentityPages),
    relatedArtists: page.similarArtists.map(onIdentityPages),
  }
}

/** One section in full, for "See all"; null when there is no such section. */
export function artistSection(page: ArtistPage, name: string) {
  const section = sectionNamed(page, name)
  if (!section) return null
  const [resourceType, entries] = section
  return { resourceType, onIdPages: entries.map(onIdPages), onIdentityPages: entries.map(onIdentityPages) }
}

function sectionNamed(page: ArtistPage, name: string): [resourceType: string, entries: Entry[]] | null {
  switch (name) {
    case 'top-songs':
      return ['song', page.songs]
    // The Player names the albums differently on its two kinds of artist page.
    case 'albums':
    case 'full-albums':
      return ['album', page.albums]
    case 'singles':
      return ['album', page.singles]
    case 'similar-artists':
      return ['artist', page.similarArtists]
    default:
      return null
  }
}
