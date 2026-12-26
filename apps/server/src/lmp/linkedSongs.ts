import { and, eq, notInArray } from 'drizzle-orm'
import { z } from 'zod'
import type { Db } from '../db/client.js'
import { lmpLikes, lmpLinkedSongs, lmpPlays, lmpPlaylistTracks, lmpPlaylists } from '../db/schema.js'
import { linkedSongId } from '../links/musicAddress.js'
import { Http, ProviderTrack, Text, maybe } from '../links/schemas.js'

/** The songs of linked services that people keep in Last Music Player: liked, played or put in a playlist. */

type Writer = Pick<Db, 'insert' | 'delete' | 'select'>

const MAX_ADDRESS = 2048

/** A song as the Player sends it along with a like, a play or a playlist. */
const SentSong = z.object({
  sourceUrl: Http.max(MAX_ADDRESS),
  title: Text(1024).min(1),
  artist: maybe(Text(1024)),
  album: maybe(Text(1024)),
  artworkUrl: maybe(Text(MAX_ADDRESS)),
  durationSec: maybe(z.number().finite().positive().max(1e6)),
  albumCatalogId: maybe(Text(256)),
  artistCatalogId: maybe(Text(256)),
})

/** What the Player says about a song, when that is enough to list it again later. */
export function readSentSong(sent: unknown): ProviderTrack | null {
  const song = SentSong.safeParse(sent).data
  if (!song) return null
  const { durationSec, ...details } = song
  return { ...details, durationMs: durationSec && Math.round(durationSec * 1000) }
}

/** Writes down what a song is called, for the person who keeps it. */
export function keepLinkedSong(db: Writer, userId: number, song: ProviderTrack): void {
  const value = JSON.stringify(song)
  db.insert(lmpLinkedSongs)
    .values({ userId, trackId: linkedSongId(song.sourceUrl), song: value })
    .onConflictDoUpdate({ target: [lmpLinkedSongs.userId, lmpLinkedSongs.trackId], set: { song: value } })
    .run()
}

/** Every linked song a person keeps, by its id. */
export function keptLinkedSongs(db: Writer, userId: number): Map<string, ProviderTrack> {
  const rows = db.select().from(lmpLinkedSongs).where(eq(lmpLinkedSongs.userId, userId)).all()
  return new Map(
    rows.flatMap((row) => {
      const song = readKept(row.song)
      return song ? [[row.trackId, song] as const] : []
    }),
  )
}

export function keptLinkedSong(db: Writer, userId: number, trackId: string): ProviderTrack | null {
  const row = db.select().from(lmpLinkedSongs).where(and(eq(lmpLinkedSongs.userId, userId), eq(lmpLinkedSongs.trackId, trackId))).get()
  return row ? readKept(row.song) : null
}

/** Forgets the songs a person no longer has among their likes, plays or playlists. */
export function forgetUnusedSongs(db: Writer, userId: number): void {
  const liked = db.select({ id: lmpLikes.trackId }).from(lmpLikes).where(eq(lmpLikes.userId, userId))
  const played = db.select({ id: lmpPlays.trackId }).from(lmpPlays).where(eq(lmpPlays.userId, userId))
  const listed = db
    .select({ id: lmpPlaylistTracks.trackId })
    .from(lmpPlaylistTracks)
    .innerJoin(lmpPlaylists, eq(lmpPlaylists.id, lmpPlaylistTracks.playlistId))
    .where(eq(lmpPlaylists.userId, userId))
  db.delete(lmpLinkedSongs)
    .where(and(eq(lmpLinkedSongs.userId, userId), ...[liked, played, listed].map((used) => notInArray(lmpLinkedSongs.trackId, used))))
    .run()
}

function readKept(value: string): ProviderTrack | null {
  try {
    return ProviderTrack.safeParse(JSON.parse(value)).data ?? null
  } catch {
    return null
  }
}
