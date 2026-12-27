import type { LinkedAlbumPage, LinkedArtistPage, LinkedPlaylistPage, LinkedRow } from '../links/musicAddonCatalog.js'
import type { LinkedAlbum, LinkedArtist, LinkedPlaylist } from '../links/musicAddonItems.js'
import { linkedSongId, parsePageId } from '../links/musicAddress.js'
import type { ProviderTrack } from '../links/schemas.js'
import { PROVIDER } from './common.js'

/**
 * How the music of linked services is written for Last Music Player, in the same forms as
 * this server's own (common.ts), so that the Player treats both alike.
 */

const MAX_PICTURE_ADDRESS = 2048

/** The Player asks this server for every picture, and this server opens only https ones. */
function pictureOf(item: { artworkUrl?: string }): string | undefined {
  const address = item.artworkUrl ?? ''
  return address.startsWith('https://') && address.length <= MAX_PICTURE_ADDRESS ? address : undefined
}

/** A page the Player can ask this server for; a linked provider's own ids mean nothing here. */
function openableId(id: string | undefined): string | undefined {
  return parsePageId(id) ? id : undefined
}

// ---- Songs ------------------------------------------------------------------

/** The Player's portable song, as the library, search and radio carry it. */
export function linkedTrackJson(song: ProviderTrack) {
  const id = linkedSongId(song.sourceUrl)
  return {
    id,
    title: song.title,
    artist: song.artist,
    album: song.album,
    artworkUrl: pictureOf(song),
    provider: PROVIDER,
    sourceUrl: song.sourceUrl,
    catalogId: id,
    albumCatalogId: openableId(song.albumCatalogId),
    artistCatalogId: openableId(song.artistCatalogId),
    durationSec: song.durationMs ? song.durationMs / 1000 : undefined,
  }
}

/** The same song on Home and on the pages opened from there. */
export function linkedSongItem(song: ProviderTrack) {
  const { artist, album, durationSec, ...track } = linkedTrackJson(song)
  return { resourceType: 'song', ...track, artistName: artist, albumName: album, durationMs: song.durationMs }
}

// ---- Items on Home and in rows ----------------------------------------------

export function linkedAlbumItem(album: LinkedAlbum) {
  return {
    resourceType: 'album',
    catalogId: album.pageId,
    title: album.title,
    artistName: album.artist,
    artworkUrl: pictureOf(album),
    releaseType: album.releaseType,
    ...(album.year && { releaseDate: String(album.year) }),
  }
}

export function linkedArtistItem(artist: LinkedArtist) {
  return { resourceType: 'artist', catalogId: artist.pageId, title: artist.name, artworkUrl: pictureOf(artist) }
}

export function linkedPlaylistItem(playlist: LinkedPlaylist) {
  return {
    resourceType: 'playlist',
    catalogId: playlist.pageId,
    provider: PROVIDER,
    title: playlist.title,
    curatorName: playlist.curator,
    artworkUrl: pictureOf(playlist),
    trackCount: playlist.trackCount,
    countryCode: playlist.countryCode,
    // What is behind it, for a Player that can show that: /catalog/moods/<id>.
    opens: parsePageId(playlist.pageId)?.kind === 'mood' ? 'playlists' : undefined,
  }
}

export function linkedRowItems(row: LinkedRow): object[] {
  switch (row.kind) {
    case 'song':
      return row.items.map(linkedSongItem)
    case 'album':
      return row.items.map(linkedAlbumItem)
    case 'artist':
      return row.items.map(linkedArtistItem)
    case 'playlist':
      return row.items.map(linkedPlaylistItem)
  }
}

// ---- Items in search and on provider-style pages ----------------------------

export function linkedReleaseJson(album: LinkedAlbum) {
  const { resourceType, title, ...release } = linkedAlbumItem(album)
  return { ...release, name: title, provider: PROVIDER }
}

export function linkedArtistJson(artist: LinkedArtist) {
  return { catalogId: artist.pageId, name: artist.name, provider: PROVIDER, artworkUrl: pictureOf(artist) }
}

// ---- Pages ------------------------------------------------------------------

export function linkedAlbumPageJson(page: LinkedAlbumPage) {
  const songs = songsOnAlbum(page)
  return { album: { ...linkedAlbumItem(page.album), trackCount: songs.length, description: page.description }, tracks: songs.map(linkedSongItem) }
}

export function linkedPlaylistPageJson(page: LinkedPlaylistPage) {
  return { playlist: { ...linkedPlaylistItem(page.playlist), description: page.description }, tracks: page.songs.map(linkedSongItem) }
}

export function linkedArtistPageJson(page: LinkedArtistPage) {
  return {
    artist: { ...linkedArtistItem(page.artist), description: page.description },
    topSongs: page.songs.map(linkedSongItem),
    albums: page.albums.map(linkedAlbumItem),
    singles: page.singles.map(linkedAlbumItem),
    similarArtists: page.similarArtists.map(linkedArtistItem),
  }
}

export function linkedReleaseDetailJson(page: LinkedAlbumPage) {
  const songs = songsOnAlbum(page)
  return { release: { ...linkedReleaseJson(page.album), trackCount: songs.length, description: page.description }, tracks: songs.map(linkedTrackJson) }
}

export function linkedArtistDetailJson(page: LinkedArtistPage) {
  return {
    artist: { ...linkedArtistJson(page.artist), biography: page.description, genreNames: [] },
    topSongs: page.songs.map(linkedTrackJson),
    releases: [...page.albums, ...page.singles].map(linkedReleaseJson),
    relatedArtists: page.similarArtists.map(linkedArtistJson),
  }
}

/** An episode's show opens as its album. */
export function asAlbumPage({ playlist, description, songs }: LinkedPlaylistPage): LinkedAlbumPage {
  const { pageId, title, curator, artworkUrl } = playlist
  return { album: { pageId, title, artist: curator, artworkUrl, releaseType: 'album' }, description, songs }
}

/** An album's songs often come without what the page already says. */
function songsOnAlbum({ album, songs }: LinkedAlbumPage): ProviderTrack[] {
  return songs.map((song) => ({
    ...song,
    artist: song.artist ?? album.artist,
    album: song.album ?? album.title,
    albumCatalogId: song.albumCatalogId ?? album.pageId,
    artworkUrl: song.artworkUrl ?? album.artworkUrl,
  }))
}
