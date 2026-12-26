import { desc, eq, sql } from 'drizzle-orm'
import type { Db } from '../db/client.js'
import { lmpLikes, lmpPlays } from '../db/schema.js'
import { isBroadcast } from '../links/musicAddress.js'
import type { ProviderTrack } from '../links/schemas.js'
import { plain, songName } from '../links/songNames.js'
import { type TrackRow, allTracks, tracksByIds } from '../music/catalog.js'
import { keptLinkedSongs } from './linkedSongs.js'

/** What a person's likes and plays in Last Music Player say about them. */

export interface KnownSong {
  title: string
  artist: string
  /** Where a linked service has it; a song of this server's own goes by its name. */
  linkedAddress?: string
}

export interface FavouriteArtist {
  name: string
  /** Their page at a linked service, when a song of theirs came from there. */
  pageId?: string
}

export interface ListenerTaste {
  /** The songs played last, the latest first and each once. */
  recent: KnownSong[]
  /** What they liked, the newest first, or what they play most while they like nothing. */
  songs: KnownSong[]
  /** The best loved first. */
  artists: FavouriteArtist[]
  /** The names (songNames.ts) of every song they have. */
  ownedSongs: () => Set<string>
}

const SONGS_WEIGHED = 200
const RECENT_PLAYS = 20
const FAVOURITE_ARTISTS = 5

interface HeardSong extends KnownSong {
  artistPageId?: string
}

export function readTaste(db: Db, userId: number, libIds: number[]): ListenerTaste {
  const likes = db.select({ id: lmpLikes.trackId }).from(lmpLikes).where(eq(lmpLikes.userId, userId)).orderBy(desc(lmpLikes.likedAt)).limit(SONGS_WEIGHED).all()
  const plays = db.select({ id: lmpPlays.trackId }).from(lmpPlays).where(eq(lmpPlays.userId, userId))
  const lastPlays = plays.orderBy(desc(lmpPlays.playedAt), desc(lmpPlays.id)).limit(RECENT_PLAYS).all()
  const recent = [...new Map(lastPlays.map((play) => [play.id, play])).values()]
  const mostPlayed = db
    .select({ id: lmpPlays.trackId })
    .from(lmpPlays)
    .where(eq(lmpPlays.userId, userId))
    .groupBy(lmpPlays.trackId)
    .orderBy(desc(sql`count(*)`), desc(sql`max(${lmpPlays.playedAt})`))
    .limit(SONGS_WEIGHED)
    .all()

  const kept = keptLinkedSongs(db, userId)
  const ids = [...new Set([...likes, ...recent, ...mostPlayed].map(({ id }) => id))]
  const own = new Map(tracksByIds(db, libIds, ids).map((track) => [track.id, track]))
  const songsOf = (rows: Array<{ id: string }>): HeardSong[] => rows.flatMap(({ id }) => heardSong(own.get(id), kept.get(id)))

  const liked = songsOf(likes)
  const played = songsOf(mostPlayed)
  return {
    recent: songsOf(recent),
    songs: liked.length ? liked : played,
    artists: favouriteArtists(liked, played),
    ownedSongs: () => new Set([...allTracks(db, libIds).map((t) => songName(t.title, t.artistName)), ...[...kept.values()].map((s) => songName(s.title, s.artist))]),
  }
}

/** The song under one id; none for an episode or a station, which say little about somebody's music. */
function heardSong(own: TrackRow | undefined, linked: ProviderTrack | undefined): HeardSong[] {
  if (own) return [{ title: own.title, artist: own.artistName }]
  if (!linked?.title || !linked.artist || isBroadcast(linked.sourceUrl)) return []
  return [{ title: linked.title, artist: linked.artist, linkedAddress: linked.sourceUrl, artistPageId: linked.artistCatalogId }]
}

/** Artists of liked songs, then of played ones, each time those with the most songs first. */
function favouriteArtists(liked: HeardSong[], played: HeardSong[]): FavouriteArtist[] {
  const favourites = new Map([...artistsByCount(liked), ...artistsByCount(played)].map((artist) => [artist.pageId ?? plain(artist.name), artist]))
  return [...favourites.values()].slice(0, FAVOURITE_ARTISTS)
}

function artistsByCount(songs: HeardSong[]): FavouriteArtist[] {
  const counted = new Map<string, { artist: FavouriteArtist; songs: number }>()
  for (const { artist, artistPageId } of songs) {
    const name = withoutGuests(artist)
    const key = artistPageId ?? plain(name)
    const known = counted.get(key) ?? { artist: { name, pageId: artistPageId }, songs: 0 }
    counted.set(key, { ...known, songs: known.songs + 1 })
  }
  return [...counted.values()].sort((one, other) => other.songs - one.songs).map(({ artist }) => artist)
}

const GUESTS = /(;|\s[([]?(feat|ft|featuring)\b).*$/i

function withoutGuests(artist: string): string {
  return artist.replace(GUESTS, '').trim()
}
