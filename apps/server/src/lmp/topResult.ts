import type { LinkedSearch } from '../links/musicAddonCatalog.js'
import { plain } from '../links/songNames.js'
import { linkedPlaylistItem, linkedReleaseJson } from './linkedShapes.js'

/** Lists of a search as the Player gets them. */
interface Finds {
  songs: Array<{ title?: string }>
  artists: Array<{ name: string }>
  albums: Array<{ name: string }>
}

interface TopResult {
  kind: 'song' | 'artist' | 'album' | 'playlist'
  item: object
}

/**
 * The best match of a search, as the Player's result card takes it. Own music with exactly
 * the searched name wins, then what a linked service names. A service may also name nothing,
 * or a video, which the card can't show: then it is the first song.
 */
export function topResult(query: string, own: Finds, linked: LinkedSearch, all: Finds): TopResult | undefined {
  return ownNamed(query, own) ?? linkedTop(linked, all) ?? firstSong(all)
}

function ownNamed(query: string, { songs, artists, albums }: Finds): TopResult | undefined {
  const searched = plain(query)
  const artist = artists.find(({ name }) => plain(name) === searched)
  if (artist) return { kind: 'artist', item: artist }

  const album = albums.find(({ name }) => plain(name) === searched)
  if (album) return { kind: 'album', item: album }

  const song = songs.find(({ title }) => title !== undefined && plain(title) === searched)
  return song && { kind: 'song', item: song }
}

function linkedTop({ top, artists, albums, playlists }: LinkedSearch, all: Finds): TopResult | undefined {
  if (top === 'artists' && artists[0]) {
    // An artist who is in the own library too is listed as the own one.
    const name = plain(artists[0].name)
    const listed = all.artists.find((artist) => plain(artist.name) === name)
    return listed && { kind: 'artist', item: listed }
  }
  if (top === 'albums' && albums[0]) return { kind: 'album', item: linkedReleaseJson(albums[0]) }
  if (top === 'playlists' && playlists[0]) return { kind: 'playlist', item: linkedPlaylistItem(playlists[0]) }
  return undefined
}

function firstSong({ songs: [song] }: Finds): TopResult | undefined {
  return song && { kind: 'song', item: song }
}
