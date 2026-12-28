import { eq } from 'drizzle-orm'
import type { Db } from '../db/client.js'
import { artistPictures } from '../db/schema.js'
import type { LinkedMusic } from '../links/linkedMusic.js'
import type { LinkedArtist } from '../links/musicAddonItems.js'
import { plain } from '../links/songNames.js'
import { pictureOf } from './linkedShapes.js'

const DAY_MS = 24 * 60 * 60 * 1000
const FOUND_LASTS_MS = 60 * DAY_MS
/** An add-on may learn of an artist later. */
const MISSING_LASTS_MS = 7 * DAY_MS
/** Between two lookups. What an add-on gets its answers from may refuse them all when it is asked too often. */
const PAUSE_MS = 60_000
/** After a lookup without an answer. */
const REST_MS = 15 * 60_000
/** The rest is looked up when it is shown again. */
const MAX_WAITING = 100

/**
 * Photos of the artists in this server's own music, whose files hold album covers only. A
 * linked music add-on is asked for each artist once, by name and in the background; what it
 * said is kept in the database.
 */
export class ArtistPictures {
  private readonly waiting = new Map<string, string>()
  private isLooking = false
  private restsUntil = 0

  constructor(
    private readonly db: Db,
    private readonly music: LinkedMusic,
    private readonly now: () => Date,
    private readonly pauseMs = PAUSE_MS,
  ) {}

  /** The artist's photo, or none while it isn't known. */
  photoOf(name: string): string | undefined {
    if (!this.music.hasAddon('search')) return undefined

    const nameKey = plain(name)
    const kept = this.db.select().from(artistPictures).where(eq(artistPictures.nameKey, nameKey)).get()
    if (!kept || this.isOld(kept)) this.lookUp(nameKey, name)
    return kept?.url ?? undefined
  }

  private isOld({ url, lookedUpAt }: typeof artistPictures.$inferSelect): boolean {
    return this.now().getTime() - lookedUpAt.getTime() > (url ? FOUND_LASTS_MS : MISSING_LASTS_MS)
  }

  private lookUp(nameKey: string, name: string): void {
    if (this.waiting.size >= MAX_WAITING || this.now().getTime() < this.restsUntil) return
    this.waiting.set(nameKey, name)
    if (!this.isLooking) void this.lookUpWaiting()
  }

  private async lookUpWaiting(): Promise<void> {
    this.isLooking = true
    for (const [nameKey, name] of this.waiting) {
      await this.find(nameKey, name).catch(() => this.rest())
      this.waiting.delete(nameKey)
      await pause(this.pauseMs)
    }
    this.isLooking = false
  }

  private async find(nameKey: string, name: string): Promise<void> {
    const artist = await this.music.lookUpArtist(name)
    if (artist === undefined) this.rest()
    else this.keep(nameKey, artist)
  }

  /** The artists still waiting are looked up when they are shown again. */
  private rest(): void {
    this.waiting.clear()
    this.restsUntil = this.now().getTime() + REST_MS
  }

  private keep(nameKey: string, artist: LinkedArtist | null): void {
    const url = artist ? (pictureOf(artist) ?? null) : null
    const lookedUpAt = this.now()
    this.db
      .insert(artistPictures)
      .values({ nameKey, url, lookedUpAt })
      .onConflictDoUpdate({ target: artistPictures.nameKey, set: { url, lookedUpAt } })
      .run()
  }
}

function pause(ms: number): Promise<void> {
  // It must not keep a server that stops from ending.
  return new Promise((resolve) => void setTimeout(resolve, ms).unref())
}
