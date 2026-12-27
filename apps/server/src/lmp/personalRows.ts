import { sha256Hex } from '../auth/tokens.js'
import type { LinkedMusic } from '../links/linkedMusic.js'
import type { LinkedArtistPage, LinkedPlaylistPage, LinkedRow } from '../links/musicAddonCatalog.js'
import type { LinkedAlbum } from '../links/musicAddonItems.js'
import { RefreshingCache } from '../links/refreshingCache.js'
import type { ProviderTrack } from '../links/schemas.js'
import { songName, takingTurns } from '../links/songNames.js'
import type { FavouriteArtist, KnownSong, ListenerTaste } from './listenerTaste.js'
import { shortSongName } from './shortSongName.js'

const HOUR_MS = 60 * 60 * 1000
const DAY_MS = 24 * HOUR_MS
/** What is chosen for a day is looked up again meanwhile, so a part that failed doesn't stay away until tomorrow. */
const DAILY_FRESH_MS = 6 * HOUR_MS
/** Home shows its rows only when all have come. */
const HOME_WAIT_MS = 6_000
const MAX_LISTENERS = 200

/** An add-on may not know the last song, or nothing that goes with it; the ones before it are next. */
const SIMILAR_TO_RECENT = 3
const MIXED_ARTISTS = 4
const ARTIST_MIX_SONGS = 25
/** Songs the discovery mix sets out from. */
const DISCOVERY_SEEDS = 3
const DISCOVERY_SONGS = 50
const RELEASES_PER_ARTIST = 3
/** Early in the year, last year's releases still count as new. */
const NEW_FOR_MONTHS = 3

const MIX_ID = 'mix!'
const MIX_ID_LENGTH = 24

export function isMixId(id: string): boolean {
  return id.startsWith(MIX_ID)
}

export interface Listener {
  userId: number
  taste: ListenerTaste
  /** As countryFrom gives it. */
  country?: string
}

/** What is chosen once a day. */
interface Daily {
  releases: LinkedAlbum[]
  mixes: LinkedPlaylistPage[]
}

/**
 * Home rows chosen for one person: songs like the last one they played, what their favourite
 * artists brought out lately, a mix for each of those artists and one of songs that are new to
 * them. The choosing happens here. An add-on is asked about one song or one artist at a time,
 * and never told whose music it is.
 */
export class PersonalRows {
  private readonly similar = new RefreshingCache<LinkedRow>({ freshMs: DAY_MS, waitMs: HOME_WAIT_MS, maxEntries: MAX_LISTENERS })
  private readonly daily = new RefreshingCache<Daily>({ freshMs: DAILY_FRESH_MS, waitMs: HOME_WAIT_MS, maxEntries: MAX_LISTENERS })

  constructor(
    private readonly music: LinkedMusic,
    private readonly now: () => Date,
  ) {}

  async rows(listener: Listener): Promise<LinkedRow[]> {
    const [similar, today] = await Promise.all([this.similarSongs(listener), this.today(listener)])
    const rows: Array<LinkedRow | null> = [
      similar,
      today && { id: 'personal-releases', title: 'New from artists you love', kind: 'album', items: today.releases },
      today && { id: 'personal-mixes', title: 'More mixes for you', kind: 'playlist', items: today.mixes.map((mix) => mix.playlist) },
    ]
    return rows.filter((row) => row !== null).filter((row) => row.items.length > 0)
  }

  /** One of the mixes in full; null when `id` names none of this person's. */
  async mix(listener: Listener, id: string): Promise<LinkedPlaylistPage | null> {
    const today = await this.today(listener)
    return today?.mixes.find((mix) => mix.playlist.pageId === id) ?? null
  }

  // ---- Songs like the last one ----------------------------------------------

  private async similarSongs({ userId, taste }: Listener): Promise<LinkedRow | null> {
    const sources = this.music.personalSources()
    const recent = taste.recent.slice(0, SIMILAR_TO_RECENT)
    const [last] = recent
    if (!sources || !last) return null

    const load = async (): Promise<LinkedRow | null> => {
      for (const song of recent) {
        const items = await this.songsLike(song)
        if (items.length) return { id: 'personal-similar', title: `More like ${shortSongName(song.title, song.artist)}`, kind: 'song', items }
      }
      return null
    }
    return this.similar.get(`${userId} ${sources}`, load, songName(last.title, last.artist))
  }

  private songsLike({ title, artist, linkedAddress }: KnownSong): Promise<ProviderTrack[]> {
    return linkedAddress ? this.music.related(linkedAddress) : this.music.radio(title, artist)
  }

  // ---- What is chosen once a day --------------------------------------------

  private async today({ userId, taste, country }: Listener): Promise<Daily | null> {
    const sources = this.music.personalSources()
    if (!sources || !taste.songs.length) return null

    const load = async (): Promise<Daily | null> => {
      const [ofArtists, discovery] = await Promise.all([this.fromArtists(taste.artists, this.music.forCountry(country)), this.discoveryMix(taste)])
      const mixes = [...discovery, ...ofArtists.mixes]
      return mixes.length || ofArtists.releases.length ? { releases: ofArtists.releases, mixes } : null
    }
    // A new like or play is no reason to choose again; a new day is.
    return this.daily.get(`${userId} ${sources}`, load, String(this.dayNumber()))
  }

  private dayNumber(): number {
    return Math.floor(this.now().getTime() / DAY_MS)
  }

  private async fromArtists(favourites: FavouriteArtist[], music: LinkedMusic): Promise<Daily> {
    const found = await Promise.all(favourites.map(({ name, pageId }) => (pageId ? music.artist(pageId) : music.artistPageNamed(name))))
    // An artist of this server's own songs may be the same as one of a linked service's.
    const pages = [...new Map(found.flatMap((page) => (page ? [[page.artist.pageId, page] as const] : []))).values()]
    const mixes = await Promise.all(pages.slice(0, MIXED_ARTISTS).map((page) => this.artistMix(page)))
    return { releases: pages.flatMap((page) => this.newReleases(page)), mixes: mixes.flat() }
  }

  private newReleases({ albums, singles }: LinkedArtistPage): LinkedAlbum[] {
    const since = new Date(this.now())
    since.setUTCMonth(since.getUTCMonth() - NEW_FOR_MONTHS)
    return [...albums, ...singles].filter(({ year }) => year !== undefined && year >= since.getUTCFullYear()).slice(0, RELEASES_PER_ARTIST)
  }

  private async artistMix({ artist }: LinkedArtistPage): Promise<LinkedPlaylistPage[]> {
    const songs = (await this.music.radioOfArtist(artist.pageId)).slice(0, ARTIST_MIX_SONGS)
    return mixOf(songs, {
      id: sha256Hex(artist.pageId).slice(0, MIX_ID_LENGTH),
      title: `${artist.name} Mix`,
      description: `Songs by ${artist.name} and similar artists.`,
      artworkUrl: artist.artworkUrl,
    })
  }

  private async discoveryMix({ songs, ownedSongs }: ListenerTaste): Promise<LinkedPlaylistPage[]> {
    // Another part of the songs every day.
    const start = this.dayNumber() * DISCOVERY_SEEDS
    const seeds = Array.from({ length: Math.min(DISCOVERY_SEEDS, songs.length) }, (_, seed) => songs[(start + seed) % songs.length]!)
    const found = takingTurns(await Promise.all(seeds.map((seed) => this.songsLike(seed))))

    const owned = ownedSongs()
    const unheard = found.filter((song) => !owned.has(songName(song.title, song.artist))).slice(0, DISCOVERY_SONGS)
    return mixOf(unheard, { id: 'discovery', title: 'Discovery Mix', description: "Songs you don't have yet, different every day." })
  }
}

/** A mix as a playlist; none without songs. */
function mixOf(songs: ProviderTrack[], about: { id: string; title: string; description: string; artworkUrl?: string }): LinkedPlaylistPage[] {
  if (!songs.length) return []
  const { id, title, description, artworkUrl = songs[0]?.artworkUrl } = about
  return [{ playlist: { pageId: `${MIX_ID}${id}`, title, artworkUrl, trackCount: songs.length }, description, songs }]
}
