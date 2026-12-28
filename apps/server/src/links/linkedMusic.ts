import { type AddonPage, type PageKind, parsePageId, parseSongAddress } from './musicAddress.js'
import { type MusicAddonCall, type MusicAddonManifest, type Skip, lyricsCall, offers, radioCall, skipsCall } from './musicAddon.js'
import {
  type Country,
  type LinkedAlbumPage,
  type LinkedArtistPage,
  type LinkedMood,
  type LinkedPlaylistPage,
  type LinkedRow,
  type LinkedSearch,
  albumCall,
  artistCall,
  countryCall,
  findCall,
  homeCalls,
  moodCall,
  playlistCall,
  podcastCall,
  podcastsCall,
  stationsCall,
  stationsNamedCall,
} from './musicAddonCatalog.js'
import type { LinkedArtist, LinkedPlaylist } from './musicAddonItems.js'
import { RefreshingCache } from './refreshingCache.js'
import type { ProviderTrack } from './schemas.js'
import { type LinkRow, type LinkedServices, musicAddonManifest } from './service.js'
import { isSameName, plain, takingTurns } from './songNames.js'

const MINUTE_MS = 60_000
/** How long an add-on may work on an answer. It goes on after the app stopped waiting, for the next time. */
const ADDON_TIMEOUT_MS = 30_000
/** The Player gives up on a page after 20 seconds, and shows Home's rows only when all have come. */
const PAGE_WAIT_MS = 15_000
const HOME_WAIT_MS = 6_000

/** A mood opens as one list, made of the songs of its first playlists. */
const MOOD_PLAYLISTS = 3
const MOOD_SONGS = 100

/** For a linked provider's own pictures: an address that stays the same wherever this server is reached. */
export const COVER_ORIGIN = 'https://lms.invalid'

interface Addon {
  link: LinkRow
  manifest: MusicAddonManifest
}

/** Answers that take a while to get, shared by everybody who asks. */
class LinkedAnswers {
  readonly rowParts = new RefreshingCache<LinkedRow[]>({ freshMs: 30 * MINUTE_MS, waitMs: HOME_WAIT_MS, maxEntries: 100 })
  readonly searches = new RefreshingCache<LinkedSearch>({ freshMs: 5 * MINUTE_MS, waitMs: PAGE_WAIT_MS, maxEntries: 200 })
  readonly stations = new RefreshingCache<ProviderTrack[]>({ freshMs: 30 * MINUTE_MS, waitMs: HOME_WAIT_MS, maxEntries: 60 })
  readonly albums = pageCache<LinkedAlbumPage>()
  readonly artists = pageCache<LinkedArtistPage>()
  readonly playlists = pageCache<LinkedPlaylistPage>()
  readonly moods = pageCache<LinkedMood>()
}

/**
 * The music of every linked music service as one catalogue: search, pages, Home rows, radio
 * and lyrics. A music provider only has songs; the rest comes from music add-ons.
 */
export class LinkedMusic {
  /** `country` is read for every request, so a change of the setting counts at once. */
  constructor(
    private readonly links: LinkedServices,
    private readonly country: () => Country,
    private readonly answers = new LinkedAnswers(),
  ) {}

  /** The same music for listeners of another country; undefined leaves it at the owner's. */
  forCountry(country: Country | undefined): LinkedMusic {
    return country === undefined ? this : new LinkedMusic(this.links, () => country, this.answers)
  }

  // ---- Search ---------------------------------------------------------------

  async search(query: string): Promise<LinkedSearch> {
    const nothing: LinkedSearch = { songs: [], videos: [], albums: [], artists: [], playlists: [], podcasts: [] }
    const answers = await Promise.all(this.servicesWith('search').map((link) => this.searchIn(link, query)))
    const found = answers.map((answer) => answer ?? nothing)
    return {
      songs: found.flatMap((part) => part.songs),
      videos: found.flatMap((part) => part.videos),
      albums: found.flatMap((part) => part.albums),
      artists: found.flatMap((part) => part.artists),
      playlists: found.flatMap((part) => part.playlists),
      podcasts: found.flatMap((part) => part.podcasts),
      top: found[0]?.top,
    }
  }

  /** What one service that can be searched finds; null when it had no answer. */
  private async searchIn(link: LinkRow, query: string): Promise<LinkedSearch | null> {
    const manifest = musicAddonManifest(link)
    if (manifest) return this.cached(this.answers.searches, link, findCall(manifest, query, this.country()))

    const songs = this.withCovers(link, await this.links.songsNamed(link, query))
    return { songs, videos: [], albums: [], artists: [], playlists: [], podcasts: [] }
  }

  async artistNamed(name: string): Promise<LinkedArtist | null> {
    const { artists } = await this.search(name)
    return artists.find((artist) => isSameName(artist.name, name)) ?? null
  }

  /** The artist as a music add-on lists them: null when none knows them, undefined when one that may had no answer. */
  async lookUpArtist(name: string): Promise<LinkedArtist | null | undefined> {
    const answers = await Promise.all(this.addonsWith('search').map(({ link }) => this.searchIn(link, name)))
    const artist = answers.flatMap((answer) => answer?.artists ?? []).find((one) => isSameName(one.name, name))
    return artist ?? (answers.includes(null) ? undefined : null)
  }

  /** The song as its add-on lists it, to learn what album it is on. */
  async songNamed(title: string, artist: string): Promise<ProviderTrack | null> {
    const { songs, videos } = await this.search(`${title} ${artist}`.trim())
    const isIt = (song: ProviderTrack) =>
      isSameName(song.title ?? '', title) && (!artist || plain(song.artist ?? '').includes(plain(artist)))
    return [...songs, ...videos].find((song) => song.albumCatalogId && isIt(song)) ?? null
  }

  /** The page of an artist known only by name. */
  async artistPageNamed(name: string): Promise<LinkedArtistPage | null> {
    return this.artist((await this.artistNamed(name))?.pageId)
  }

  // ---- Home -----------------------------------------------------------------

  /** The rows of every add-on shown on Home, in the owner's order. Of a kind several have, the first one's is shown. */
  async rows(): Promise<LinkedRow[]> {
    const rows = (await Promise.all(this.shownOnHome().map((addon) => this.rowsOf(addon)))).flat()

    const seen = new Set<string>()
    return rows.filter((row) => {
      if (!row.category) return true
      if (seen.has(row.category)) return false
      seen.add(row.category)
      return true
    })
  }

  private async rowsOf({ link, manifest }: Addon): Promise<LinkedRow[]> {
    const calls = homeCalls(manifest, this.country())
    const parts = await Promise.all(calls.map((call) => this.cached(this.answers.rowParts, link, call)))
    return parts.flatMap((part) => part ?? [])
  }

  // ---- Podcasts and live radio ----------------------------------------------

  /** Shows people follow, from the first add-on that has any. */
  async podcasts(): Promise<LinkedPlaylist[]> {
    const row = await this.firstRow('podcasts', podcastsCall)
    return row?.kind === 'playlist' ? row.items : []
  }

  /** The stations people listen to, from the first add-on that has any. */
  async stations(): Promise<ProviderTrack[]> {
    const row = await this.firstRow('stations', stationsCall)
    return row?.kind === 'song' ? row.items : []
  }

  async stationsNamed(name: string): Promise<ProviderTrack[]> {
    for (const { link, manifest } of this.addonsWith('stations')) {
      const stations = await this.cached(this.answers.stations, link, stationsNamedCall(manifest, name))
      if (stations?.length) return stations
    }
    return []
  }

  private async firstRow(
    capability: string,
    callFor: (manifest: MusicAddonManifest, country: Country) => MusicAddonCall<LinkedRow[]>,
  ): Promise<LinkedRow | null> {
    for (const { link, manifest } of this.addonsWith(capability)) {
      const [row] = (await this.cached(this.answers.rowParts, link, callFor(manifest, this.country()))) ?? []
      if (row) return row
    }
    return null
  }

  // ---- Pages ----------------------------------------------------------------

  album(id: string | undefined): Promise<LinkedAlbumPage | null> {
    return this.page(this.answers.albums, 'album', id, albumCall)
  }

  artist(id: string | undefined): Promise<LinkedArtistPage | null> {
    return this.page(this.answers.artists, 'artist', id, artistCall)
  }

  /** Anything that opens as a list of songs: a playlist, a podcast, a mood or a country. */
  async playlist(id: string | undefined): Promise<LinkedPlaylistPage | null> {
    const kind = parsePageId(id)?.kind
    if (kind === 'podcast') return this.page(this.answers.playlists, kind, id, podcastCall)
    if (kind === 'mood') return this.moodPlaylist(id)
    if (kind === 'country') return this.page(this.answers.playlists, kind, id, countryCall)
    return this.page(this.answers.playlists, 'playlist', id, playlistCall)
  }

  /** The playlists behind a mood, genre or decade. */
  mood(id: string | undefined): Promise<LinkedMood | null> {
    return this.page(this.answers.moods, 'mood', id, moodCall)
  }

  private async moodPlaylist(id: string | undefined): Promise<LinkedPlaylistPage | null> {
    const mood = await this.mood(id)
    if (!id || !mood) return null

    const lists = await Promise.all(mood.playlists.slice(0, MOOD_PLAYLISTS).map((playlist) => this.playlist(playlist.pageId)))
    const songs = takingTurns(lists.map((list) => list?.songs ?? [])).slice(0, MOOD_SONGS)
    const artworkUrl = mood.playlists[0]?.artworkUrl
    return { playlist: { pageId: id, title: mood.title, artworkUrl, trackCount: songs.length }, songs }
  }

  private async page<T>(
    cache: RefreshingCache<T>,
    kind: PageKind,
    id: string | undefined,
    callFor: (manifest: MusicAddonManifest, ownId: string, country: Country) => MusicAddonCall<T> | null,
  ): Promise<T | null> {
    const page = parsePageId(id)
    const addon = page?.kind === kind ? this.addonOf(page) : undefined
    const call = page && addon ? callFor(addon.manifest, page.id, this.country()) : null
    return addon && call ? this.cached(cache, addon.link, call) : null
  }

  // ---- What goes with a song ------------------------------------------------

  /** Songs to play after one of a linked service's. */
  async related(sourceUrl: string): Promise<ProviderTrack[]> {
    const found = await this.links.providerRelated(sourceUrl)
    return found ? this.withCovers(found.link, found.tracks) : []
  }

  /** Songs that go with an artist, theirs among them. */
  async radioOfArtist(pageId: string): Promise<ProviderTrack[]> {
    const page = parsePageId(pageId)
    const addon = page?.kind === 'artist' ? this.addonOf(page) : undefined
    const answer = page && addon && (await this.links.askMusicAddon(addon.link, radioCall(addon.manifest, { artistId: page.id })))
    return answer?.results ?? []
  }

  /** Songs to play after one that no linked service knows, by its name. */
  async radio(title: string, artist: string): Promise<ProviderTrack[]> {
    const seed = { title, artists: [artist] }
    for (const { link, manifest } of this.addons()) {
      const answer = await this.links.askMusicAddon(link, radioCall(manifest, seed))
      if (answer?.results.length) return answer.results
    }
    return []
  }

  /** Lyrics of a song by its name, as a music provider answers. `asked` is the service that was asked for them already. */
  async lyrics(about: URLSearchParams, asked: LinkRow | null = null): Promise<object | null> {
    if (!about.get('title')) return null
    for (const { link, manifest } of this.addons()) {
      if (link.id === asked?.id) continue
      const lyrics = await this.links.askMusicAddon(link, lyricsCall(manifest, undefined, about))
      if (lyrics) return lyrics
    }
    return null
  }

  /** The parts of a song that aren't music. */
  async skips(sourceUrl: string): Promise<Skip[]> {
    const song = parseSongAddress(sourceUrl)
    const link = song && this.links.owner(sourceUrl)
    const manifest = link && musicAddonManifest(link)
    if (!song || !manifest) return []
    return (await this.links.askMusicAddon(link, skipsCall(manifest, song.songId))) ?? []
  }

  /** Whether some linked service can read a playlist from its address. */
  canImport(): boolean {
    return this.servicesWith('import').length > 0
  }

  /** Whether some music add-on is on, and offers `capability` when one is named. */
  hasAddon(capability?: string): boolean {
    return (capability ? this.addonsWith(capability) : this.addons()).length > 0
  }

  async importFrom(url: string): Promise<{ songs: ProviderTrack[]; title?: string } | null> {
    const found = await this.links.providerImport(url)
    return found && { songs: this.withCovers(found.link, found.tracks), title: found.title }
  }

  // ---- Helpers --------------------------------------------------------------

  /**
   * Names the add-ons that can choose music for a person's Home, to notice when they change;
   * empty when there are none.
   */
  personalSources(): string {
    const able = this.shownOnHome().filter(({ manifest }) => offers(manifest, 'radio') || offers(manifest, 'pages'))
    return able.map(({ link }) => `${link.id} ${link.url}`).join('\n')
  }

  private shownOnHome(): Addon[] {
    return this.addons().filter((addon) => !addon.link.hideCatalogs)
  }

  private addons(): Addon[] {
    return this.links.enabled('provider').flatMap((link) => {
      const manifest = musicAddonManifest(link)
      return manifest ? [{ link, manifest }] : []
    })
  }

  private addonsWith(capability: string): Addon[] {
    return this.addons().filter(({ manifest }) => offers(manifest, capability))
  }

  /** The add-ons that offer `capability`, and every music provider: those have no manifest and can do all they are asked. */
  private servicesWith(capability: string): LinkRow[] {
    return this.links.enabled('provider').filter((link) => {
      const manifest = musicAddonManifest(link)
      return !manifest || offers(manifest, capability)
    })
  }

  private addonOf(page: AddonPage): Addon | undefined {
    return this.addons().find((addon) => addon.manifest.id === page.addonId)
  }

  private cached<T>(cache: RefreshingCache<T>, link: LinkRow, call: MusicAddonCall<T>): Promise<T | null> {
    // The address is part of the key: an add-on moved elsewhere may answer differently.
    return cache.get(`${link.id} ${link.url}${call.path}`, () => this.links.askMusicAddon(link, call, ADDON_TIMEOUT_MS))
  }

  private withCovers(link: LinkRow, songs: ProviderTrack[]): ProviderTrack[] {
    return songs.map((song) => ({ ...song, artworkUrl: this.links.artworkFor(link, song.artworkUrl, COVER_ORIGIN) }))
  }
}

function pageCache<T>(): RefreshingCache<T> {
  return new RefreshingCache<T>({ freshMs: 30 * MINUTE_MS, waitMs: PAGE_WAIT_MS, maxEntries: 60 })
}
