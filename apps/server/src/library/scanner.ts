import fs from 'node:fs/promises'
import path from 'node:path'
import { and, eq, inArray, isNotNull, isNull, lt, ne, not, notExists, or, sql } from 'drizzle-orm'
import { newPublicId } from '../auth/tokens.js'
import type { Db } from '../db/client.js'
import { episodes, libraries, libraryFolders, mediaFiles, subtitles, titles } from '../db/schema.js'
import type { Logger } from '../log.js'
import type { ArtworkCache } from '../metadata/artwork.js'
import { stillSources, type VideoStills } from '../media/stills.js'
import { pickCandidate } from '../metadata/cinemeta.js'
import { type MetaDetail, type MetadataProvider, MetadataUnavailable } from '../metadata/provider.js'
import { type FolderAccess, isOpen, unlimitedAccess } from './folderAccess.js'
import { joinFilmsToTheirShows, moveEpisodesToShows } from './episodesInFilms.js'
import {
  type EpisodeGuess,
  SUBTITLE_EXTENSIONS,
  VIDEO_EXTENSIONS,
  isVideoSize,
  matchKey,
  normalizeTitle,
  parseEpisode,
  parseEpisodeAmongFilms,
  parseMovie,
  parseSubtitleTags,
  showInFileName,
} from './parse.js'
import { type Prober, isCurrentProbe } from './probe.js'
import { Refusals } from './refusals.js'
import { guessTitle, isVideo, isVideoRow, videoKey, videoName } from './videos.js'
import { walkFiles } from './walk.js'

export const NO_MATCH = 'No match found'
const RECHECK_MS = 7 * 24 * 60 * 60 * 1000
/** How many shows of one name are compared by their episodes. */
const MOST_NAMESAKES = 5

type LibraryRow = typeof libraries.$inferSelect
type TitleRow = typeof titles.$inferSelect
type TitleType = 'movie' | 'show'
type WantedTitle = Pick<TitleRow, 'name' | 'year'>

export interface ScanProgress {
  libraryId: string
  libraryName: string
  phase: 'files' | 'metadata'
  done: number
  total: number | null
  startedAt: string
}

/** Extra work a library kind does during a scan (music adds its own in a later step). */
export interface KindScanner {
  /** Called when a scan of the library starts, before any file. */
  start?(lib: LibraryRow): void
  /** Called for every file that is not a video or subtitle. */
  onFile?(lib: LibraryRow, file: string, gen: number): Promise<void>
  /** Called after the walk finished cleanly. */
  finish?(lib: LibraryRow, gen: number, okFolders: string[]): Promise<void>
}

export interface ScannerDeps {
  db: Db
  log: Logger
  prober: Prober
  metadata: MetadataProvider
  now: () => Date
  music?: KindScanner
  /** Saves posters and backgrounds locally after lookups. */
  artwork?: ArtworkCache
  /** Pictures from the video itself for titles without catalogue artwork. */
  stills?: VideoStills
  /** Which folders the server gets to see; all of them when left out. */
  folderAccess?: FolderAccess
}

interface DirEntry {
  videos: Array<{ base: string; fileId: number }>
  subs: string[]
}

/**
 * Scans one library at a time, in the order asked. Scans run in the
 * background; every database write is a single synchronous statement, so
 * requests served while a scan runs see consistent rows.
 */
export class Scanner {
  private queue: number[] = []
  private running: { libraryId: number; abort: AbortController; progress: ScanProgress } | null = null
  private idle: Promise<void> = Promise.resolve()
  /** Libraries asked for again while being scanned: the running scan may have read the old folders, so they go again. */
  private again = new Set<number>()

  constructor(private readonly deps: ScannerDeps) {}

  progress(): { running: ScanProgress | null; queued: string[] } {
    const { db } = this.deps
    const queued = this.queue.length
      ? db.select({ publicId: libraries.publicId }).from(libraries).where(inArray(libraries.id, this.queue)).all().map((r) => r.publicId)
      : []
    return { running: this.running ? { ...this.running.progress } : null, queued }
  }

  isBusy(libraryId: number): boolean {
    return this.running?.libraryId === libraryId || this.queue.includes(libraryId)
  }

  enqueue(libraryId: number): void {
    if (this.queue.includes(libraryId)) return
    if (this.running?.libraryId === libraryId) {
      this.again.add(libraryId)
      return
    }
    this.queue.push(libraryId)
    if (!this.running) this.idle = this.pump()
  }

  /** Stops a running scan or removes a queued one. A stopped scan removes nothing. */
  stop(libraryId: number): void {
    this.queue = this.queue.filter((id) => id !== libraryId)
    this.again.delete(libraryId)
    if (this.running?.libraryId === libraryId) this.running.abort.abort()
  }

  /** Resolves when the queue is empty. */
  async whenIdle(): Promise<void> {
    while (this.running || this.queue.length) await this.idle
  }

  private async pump(): Promise<void> {
    while (this.queue.length) {
      const libraryId = this.queue.shift()!
      const lib = this.deps.db.select().from(libraries).where(eq(libraries.id, libraryId)).get()
      if (!lib) continue
      const abort = new AbortController()
      this.running = {
        libraryId,
        abort,
        progress: { libraryId: lib.publicId, libraryName: lib.name, phase: 'files', done: 0, total: null, startedAt: this.deps.now().toISOString() },
      }
      try {
        await this.scanLibrary(lib, abort.signal)
      } catch (err) {
        this.deps.log.error('Scan failed', { library: lib.name, error: (err as Error).stack ?? String(err) })
        // The attempt counts as a scan, so the schedule waits its normal gap instead of retrying every few minutes.
        this.deps.db.update(libraries).set({ lastScanAt: this.deps.now(), lastScanError: 'The scan stopped with an error. See the server log.' }).where(eq(libraries.id, lib.id)).run()
      } finally {
        this.running = null
      }
      if (this.again.delete(libraryId) && !this.queue.includes(libraryId)) this.queue.push(libraryId)
    }
  }

  private async scanLibrary(lib: LibraryRow, signal: AbortSignal): Promise<void> {
    const { db, log } = this.deps
    const gen = Date.now()
    const folders = db.select().from(libraryFolders).where(eq(libraryFolders.libraryId, lib.id)).all()
    const okFolders: string[] = []
    const missing: string[] = []
    const access = this.deps.folderAccess ?? unlimitedAccess
    const refusals = new Refusals(access)
    /** Files Windows keeps from the server even in an open folder. */
    let refused = 0
    const dirs = new Map<string, DirEntry>()
    /** Sub-folders that failed to open (a network share hiccup): what is under them is kept as it was. */
    const unread: string[] = []
    const progress = this.running!.progress
    log.info('Scan started', { library: lib.name })
    if (lib.kind === 'music') this.deps.music?.start?.(lib)

    for (const folder of folders) {
      // Waits for the owner, who is asked in the app. What is known of it stays.
      if (!isOpen(access, folder.path)) continue
      const ok = await fs.stat(folder.path).then((s) => s.isDirectory(), () => false)
      if (!ok) {
        missing.push(folder.path)
        continue
      }
      try {
        const openFolder = (dir: string) => refusals.openFolder(dir, folder.path)
        for await (const file of walkFiles(folder.path, signal, unread, folders.map((f) => f.path), openFolder)) {
          if (signal.aborted) break
          if (!(await refusals.canRead(file, folder.path))) refused += 1
          const ext = path.extname(file).toLowerCase()
          if (lib.kind !== 'music' && VIDEO_EXTENSIONS.has(ext)) {
            const fileId = await this.scanVideo(lib, folder.path, file, gen, signal)
            if (fileId !== null) dirEntry(dirs, path.dirname(file)).videos.push({ base: path.parse(file).name, fileId })
          } else if (lib.kind !== 'music' && SUBTITLE_EXTENSIONS.has(ext)) {
            dirEntry(dirs, path.dirname(file)).subs.push(file)
          } else if (lib.kind === 'music') {
            await this.deps.music?.onFile?.(lib, file, gen)
          }
          progress.done += 1
        }
        okFolders.push(folder.path)
      } catch (err) {
        log.warn('Folder could not be read', { folder: folder.path, error: (err as Error).message })
        missing.push(folder.path)
      }
    }

    if (signal.aborted) {
      log.info('Scan stopped', { library: lib.name })
      return
    }

    this.attachSubtitles(dirs, gen)
    if (unread.length) log.warn('Some folders could not be read; their files are kept as they were', { library: lib.name, folders: unread.slice(0, 10) })
    if (refused) log.warn('Windows keeps some files from the server', { library: lib.name, files: refused })
    this.removeGone(lib, gen, okFolders, folders.map((f) => f.path), unread)
    if (lib.kind === 'music') await this.deps.music?.finish?.(lib, gen, okFolders)
    else {
      if (lib.kind !== 'videos') await this.lookUpTitles(lib, signal)
      this.refreshArtwork(lib.id)
      this.refreshStills(lib.id)
    }

    db.update(libraries)
      .set({
        lastScanAt: this.deps.now(),
        lastScanError: missing.length ? `Folder missing: ${missing.join(', ')}` : null,
      })
      .where(eq(libraries.id, lib.id))
      .run()
    log.info('Scan finished', { library: lib.name, missingFolders: missing.length })
  }

  /** Adds or updates one video file. Returns its row id, or null if it vanished mid-scan or isn't a video. */
  private async scanVideo(lib: LibraryRow, folderRoot: string, file: string, gen: number, signal: AbortSignal): Promise<number | null> {
    const { db } = this.deps
    const st = await fs.stat(file).catch(() => null)
    if (!st) return null
    // Skipped files are never marked seen, so one added by an older scan is removed.
    if (!isVideoSize(path.extname(file).toLowerCase(), st.size)) return null
    const existing = db.select().from(mediaFiles).where(eq(mediaFiles.path, file)).get()
    const unchanged = existing && existing.libraryId === lib.id && existing.size === st.size && existing.mtimeMs === Math.floor(st.mtimeMs)
    if (unchanged) {
      const probe = await this.currentProbe(file, existing.probe)
      const kept = db.update(mediaFiles).set({ seenAt: gen, probe }).where(eq(mediaFiles.id, existing.id)).run()
      return kept.changes ? existing.id : null
    }

    const probe = await this.deps.prober(file)
    // Stopped meanwhile, perhaps because the library now holds something else: the next scan matches this file.
    if (signal.aborted) return null
    // Read again after the wait: the owner may have fixed or ignored this file meanwhile, and that wins.
    const fresh = existing ? db.select().from(mediaFiles).where(eq(mediaFiles.id, existing.id)).get() : undefined
    if (existing && !fresh) return null
    if (fresh && fresh.manual && !existing!.manual) {
      db.update(mediaFiles).set({ size: st.size, mtimeMs: Math.floor(st.mtimeMs), probe: probe ? JSON.stringify(probe) : null, seenAt: gen }).where(eq(mediaFiles.id, fresh.id)).run()
      return fresh.id
    }
    const match = this.matchVideo(lib, folderRoot, file, existing?.addedAt)
    const values = {
      libraryId: lib.id,
      size: st.size,
      mtimeMs: Math.floor(st.mtimeMs),
      titleId: match.titleId,
      season: match.season,
      episode: match.episode,
      episodeEnd: match.episodeEnd,
      status: match.problem ? ('unmatched' as const) : ('matched' as const),
      problem: match.problem,
      manual: false,
      probe: probe ? JSON.stringify(probe) : null,
      seenAt: gen,
    }
    if (existing) {
      // A changed file is matched again from its name; an earlier hand-made fix no longer applies.
      const status = (fresh ?? existing).status === 'ignored' ? ('ignored' as const) : values.status
      db.update(mediaFiles).set({ ...values, status }).where(eq(mediaFiles.id, existing.id)).run()
      return existing.id
    }
    const row = db
      .insert(mediaFiles)
      .values({ ...values, publicId: newPublicId(), path: file, addedAt: this.deps.now() })
      .returning({ id: mediaFiles.id })
      .get()
    return row.id
  }

  /** What is stored about an unchanged file, read again when an older version of the server read less from it. */
  private async currentProbe(file: string, stored: string | null): Promise<string | null> {
    if (isCurrentProbe(stored)) return stored
    const probe = await this.deps.prober(file)
    return probe ? JSON.stringify(probe) : stored
  }

  private matchVideo(lib: LibraryRow, folderRoot: string, file: string, addedAt?: Date) {
    const none = { titleId: null, season: null, episode: null, episodeEnd: null }
    // A changed file still has the name that said nothing, so it stays the video it is.
    const video = this.findVideo(lib.id, file)
    if (video !== null) return { ...none, titleId: video, problem: null }
    if (lib.kind === 'videos') return { ...none, titleId: this.addVideo(lib.id, file, addedAt), problem: null }
    const relativePath = path.relative(folderRoot, file)
    if (lib.kind === 'movies') {
      const inFilms = parseEpisodeAmongFilms(relativePath)
      if (inFilms) return this.matchEpisode(lib.id, inFilms)
      const g = parseMovie(file)
      if (!g.title) return { ...none, problem: 'Title not recognised' }
      return { ...none, titleId: this.findOrCreateTitle(lib.id, 'movie', g.title, g.year), problem: null }
    }
    return this.matchEpisode(lib.id, parseEpisode(relativePath))
  }

  private matchEpisode(libraryId: number, g: EpisodeGuess) {
    const none = { titleId: null, season: null, episode: null, episodeEnd: null }
    if (!g.show) return { ...none, problem: 'Title not recognised' }
    const titleId = this.findOrCreateTitle(libraryId, 'show', g.show, g.year)
    if (g.episode === null) return { ...none, titleId, problem: 'Episode number missing' }
    return { titleId, season: g.season ?? 1, episode: g.episode, episodeEnd: g.episodeEnd ?? g.episode, problem: null }
  }

  findOrCreateTitle(libraryId: number, type: TitleType, name: string, year: number | null): number {
    const { db } = this.deps
    const key = matchKey(name, year)
    const found = db
      .select({ id: titles.id })
      .from(titles)
      .where(and(eq(titles.libraryId, libraryId), eq(titles.type, type), eq(titles.matchKey, key)))
      .get()
    if (found) return found.id
    return db
      .insert(titles)
      .values({ publicId: newPublicId(), libraryId, type, matchKey: key, name, year, addedAt: this.deps.now() })
      .returning({ id: titles.id })
      .get().id
  }

  private findVideo(libraryId: number, file: string): number | null {
    const found = this.deps.db
      .select({ id: titles.id })
      .from(titles)
      .where(and(eq(titles.libraryId, libraryId), eq(titles.type, 'movie'), eq(titles.matchKey, videoKey(file))))
      .get()
    return found?.id ?? null
  }

  /** Every file is a video of its own, called what its owner called it: two of one name are not copies. */
  private addVideo(libraryId: number, file: string, addedAt = this.deps.now(), metaCheckedAt: Date | null = null): number {
    return this.deps.db
      .insert(titles)
      .values({ publicId: newPublicId(), libraryId, type: 'movie', matchKey: videoKey(file), name: videoName(file), addedAt, metaCheckedAt })
      .returning({ id: titles.id })
      .get().id
  }

  /** Links sidecar subtitles to the video whose name they start with (the longest such name wins). */
  private attachSubtitles(dirs: Map<string, DirEntry>, gen: number): void {
    const { db } = this.deps
    for (const { videos, subs } of dirs.values()) {
      if (!videos.length) continue
      const byLength = [...videos].sort((a, b) => b.base.length - a.base.length)
      for (const sub of subs) {
        for (const v of byLength) {
          const tags = parseSubtitleTags(v.base, sub)
          if (!tags) continue
          const format = path.extname(sub).slice(1).toLowerCase() as 'srt' | 'vtt' | 'ass' | 'ssa'
          db.insert(subtitles)
            .values({ publicId: newPublicId(), mediaFileId: v.fileId, path: sub, lang: tags.lang, format, forced: tags.forced, seenAt: gen })
            .onConflictDoUpdate({ target: subtitles.path, set: { mediaFileId: v.fileId, lang: tags.lang, format, forced: tags.forced, seenAt: gen } })
            .run()
          break
        }
      }
    }
  }

  /**
   * Removes rows for files that are gone, but only under folders that were read
   * completely: an unplugged drive must not empty the library.
   */
  private removeGone(lib: LibraryRow, gen: number, okFolders: string[], allFolders: string[], unread: string[] = []): void {
    const { db } = this.deps
    const rows = db
      .select({ id: mediaFiles.id, path: mediaFiles.path, seenAt: mediaFiles.seenAt })
      .from(mediaFiles)
      .where(eq(mediaFiles.libraryId, lib.id))
      .all()
    const under = (p: string, roots: string[]) => roots.some((r) => p.startsWith(r.endsWith(path.sep) ? r : r + path.sep))
    /** Read completely in this scan: under a folder that opened, and not under a sub-folder that failed to. */
    const read = (p: string) => under(p, okFolders) && !under(p, unread)
    const gone = rows.filter((r) => (r.seenAt < gen && read(r.path)) || !under(r.path, allFolders)).map((r) => r.id)
    for (let i = 0; i < gone.length; i += 500) {
      db.delete(mediaFiles).where(inArray(mediaFiles.id, gone.slice(i, i + 500))).run()
    }
    // Subtitles that disappeared next to a video that is still there; only where the folder was
    // read, so the subtitles of an unplugged drive keep their links.
    const fileIds = db.select({ id: mediaFiles.id }).from(mediaFiles).where(eq(mediaFiles.libraryId, lib.id))
    const staleSubs = db
      .select({ id: subtitles.id, path: subtitles.path })
      .from(subtitles)
      .where(and(inArray(subtitles.mediaFileId, fileIds), lt(subtitles.seenAt, gen)))
      .all()
      .filter((s) => read(s.path))
      .map((s) => s.id)
    for (let i = 0; i < staleSubs.length; i += 500) {
      db.delete(subtitles).where(inArray(subtitles.id, staleSubs.slice(i, i + 500))).run()
    }
    this.removeEmptyTitles(lib.id)
  }

  /** Titles with no files left. */
  removeEmptyTitles(libraryId: number): void {
    const { db } = this.deps
    const files = db.select({ x: sql`1` }).from(mediaFiles).where(eq(mediaFiles.titleId, titles.id))
    db.delete(titles).where(and(eq(titles.libraryId, libraryId), notExists(files))).run()
  }

  private async lookUpTitles(lib: LibraryRow, signal: AbortSignal): Promise<void> {
    const progress = this.running!.progress
    progress.phase = 'metadata'
    progress.done = 0
    progress.total = null
    moveEpisodesToShows(this.deps.db, lib, this)
    await this.fetchMetadata(lib, signal)
    joinFilmsToTheirShows(this.deps.db, lib, this)
    this.refreshStatuses(lib.id)
  }

  private async fetchMetadata(lib: LibraryRow, signal: AbortSignal): Promise<void> {
    const { db } = this.deps
    const cutoff = new Date(this.deps.now().getTime() - RECHECK_MS)
    const due = db
      .select()
      .from(titles)
      .where(
        and(
          eq(titles.libraryId, lib.id),
          // Without an episode number a file can't become part of a show by itself.
          lib.kind === 'shows' ? not(isVideoRow) : undefined,
          or(isNull(titles.metaCheckedAt), and(lt(titles.metaCheckedAt, cutoff), or(eq(titles.type, 'show'), isNull(titles.imdbId)))),
        ),
      )
      .all()
    const progress = this.running!.progress
    progress.total = due.length
    for (const t of due) {
      if (signal.aborted) return
      let detail: MetaDetail | null = null
      try {
        if (t.imdbId) {
          detail = await this.deps.metadata.get(t.type, t.imdbId)
        } else if (!t.manual) {
          detail = t.type === 'show' ? await this.findShow(t) : await this.findInCatalogue(t.type, isVideo(t) ? this.guessOf(lib, t) : t)
        }
      } catch (err) {
        if (!(err instanceof MetadataUnavailable)) throw err
        // The catalogue is down: nothing is recorded, so these titles are looked up on the next scan.
        this.deps.log.warn('Catalogue unavailable; details will be fetched on the next scan', { library: lib.name, left: due.length - progress.done })
        return
      }
      // The owner may have fixed or merged this title while the lookup ran: their change wins.
      const now = db.select({ imdbId: titles.imdbId, manual: titles.manual }).from(titles).where(eq(titles.id, t.id)).get()
      if (!now || now.imdbId !== t.imdbId || now.manual !== t.manual) {
        progress.done += 1
        continue
      }
      const titleId = detail && isVideo(t) ? this.nameVideo(lib, t, detail) : t.id
      if (detail) this.applyDetail(titleId, detail, t.manual)
      db.update(titles).set({ metaCheckedAt: this.deps.now() }).where(eq(titles.id, titleId)).run()
      progress.done += 1
    }
  }

  private async findInCatalogue(type: TitleType, wanted: WantedTitle | null): Promise<MetaDetail | null> {
    if (!wanted) return null
    const candidates = await this.deps.metadata.search(type, wanted.name)
    const pick = pickCandidate(candidates, normalizeTitle(wanted.name), wanted.year, normalizeTitle)
    return pick ? this.deps.metadata.get(type, pick.imdbId) : null
  }

  private async findShow(show: TitleRow): Promise<MetaDetail | null> {
    for (const name of [show, this.otherShowName(show)]) {
      const found = (await this.findInCatalogue('show', name)) ?? (await this.findByEpisodes(show, name))
      if (found) return found
    }
    return null
  }

  /** Of several shows with the same name, the only one that has all the episodes held here. */
  private async findByEpisodes(show: TitleRow, wanted: WantedTitle | null): Promise<MetaDetail | null> {
    if (!wanted || wanted.year !== null) return null
    const { db, metadata } = this.deps
    const held = db
      .select({ season: mediaFiles.season, episode: mediaFiles.episode })
      .from(mediaFiles)
      .where(and(eq(mediaFiles.titleId, show.id), isNotNull(mediaFiles.episode)))
      .all()
    if (!held.length) return null

    const name = normalizeTitle(wanted.name)
    const namesakes = (await metadata.search('show', wanted.name)).filter((c) => normalizeTitle(c.name) === name)
    const fitting: MetaDetail[] = []
    for (const { imdbId } of namesakes.slice(0, MOST_NAMESAKES)) {
      const detail = await metadata.get('show', imdbId)
      const hasAll = held.every((file) => detail?.episodes.some((e) => e.season === file.season && e.episode === file.episode))
      if (detail && hasAll) fitting.push(detail)
    }
    return fitting.length === 1 ? fitting[0]! : null
  }

  /** What a file of the show calls it, when that isn't what its folder does. */
  private otherShowName(show: TitleRow): WantedTitle | null {
    const file = this.fileOf(show)
    const named = file ? showInFileName(file) : null
    return named && matchKey(named.title, named.year) !== show.matchKey ? { name: named.title, year: named.year } : null
  }

  private guessOf(lib: LibraryRow, video: TitleRow) {
    const file = this.fileOf(video)
    return file ? guessTitle(this.deps.db, lib, file) : null
  }

  private fileOf(title: TitleRow): string | undefined {
    return this.deps.db.select({ path: mediaFiles.path }).from(mediaFiles).where(eq(mediaFiles.titleId, title.id)).get()?.path
  }

  /**
   * Makes a video the film or show it turned out to be, and returns the title it belongs to
   * from now on: the library's own one of that name, or itself, so that links to it still work.
   */
  nameVideo(lib: LibraryRow, video: TitleRow, { type, imdbId }: Pick<MetaDetail, 'type' | 'imdbId'>): number {
    const { db } = this.deps
    const ofType = and(eq(titles.libraryId, lib.id), eq(titles.type, type))
    const known = db.select({ id: titles.id }).from(titles).where(and(ofType, eq(titles.imdbId, imdbId))).get()
    if (known) {
      db.transaction((tx) => {
        tx.update(mediaFiles).set({ titleId: known.id }).where(eq(mediaFiles.titleId, video.id)).run()
        tx.delete(titles).where(eq(titles.id, video.id)).run()
      })
      return known.id
    }

    // The key later scans look for, unless a title that is something else has it.
    const guess = this.guessOf(lib, video)
    const guessed = guess && matchKey(guess.name, guess.year)
    const isTaken = guessed && db.select({ id: titles.id }).from(titles).where(and(ofType, eq(titles.matchKey, guessed))).get()
    const key = guessed && !isTaken ? guessed : `imdb:${imdbId}`
    db.update(titles).set({ type, matchKey: key }).where(eq(titles.id, video.id)).run()
    return video.id
  }

  /** Stores looked-up details on a title and replaces its episode list. */
  applyDetail(titleId: number, d: MetaDetail, keepName = false): void {
    const { db } = this.deps
    db.transaction((tx) => {
      tx.update(titles)
        .set({
          imdbId: d.imdbId,
          ...(keepName ? {} : { name: d.name }),
          year: d.year,
          overview: d.overview,
          poster: d.poster,
          background: d.background,
          genres: JSON.stringify(d.genres),
          releaseInfo: d.releaseInfo,
        })
        .where(eq(titles.id, titleId))
        .run()
      if (d.episodes.length) {
        tx.delete(episodes).where(eq(episodes.titleId, titleId)).run()
        for (let i = 0; i < d.episodes.length; i += 200) {
          tx.insert(episodes)
            .values(d.episodes.slice(i, i + 200).map((e) => ({ titleId, ...e })))
            .onConflictDoNothing()
            .run()
        }
      }
    })
  }

  /**
   * Starts saving this library's posters and backgrounds (episode stills are
   * saved when first asked for), then removes saved files nothing uses.
   * Runs in the background; a failed picture is just fetched later.
   */
  refreshArtwork(libraryId: number): void {
    const cache = this.deps.artwork
    if (!cache) return
    const { db } = this.deps
    const rows = db.select({ poster: titles.poster, background: titles.background }).from(titles).where(eq(titles.libraryId, libraryId)).all()
    const wanted = rows.flatMap((r) => [r.poster, r.background]).filter((u): u is string => !!u)
    void cache.warm(wanted).then(() => {
      const all = db.select({ poster: titles.poster, background: titles.background }).from(titles).all()
      const stills = db.select({ t: episodes.thumbnail }).from(episodes).where(isNotNull(episodes.thumbnail)).all()
      const inUse = [...all.flatMap((r) => [r.poster, r.background]), ...stills.map((s) => s.t)].filter((u): u is string => !!u)
      const removed = cache.prune(inUse)
      if (removed) this.deps.log.info('Removed unused artwork', { files: removed })
    }).catch((err: unknown) => this.deps.log.debug('Artwork cleanup skipped', { error: (err as Error).message }))
  }

  /**
   * Starts making pictures for this library's titles without a catalogue
   * poster, then removes pictures nothing uses. Runs in the background.
   */
  refreshStills(libraryId: number): void {
    const stills = this.deps.stills
    if (!stills) return
    void stills.warm(stillSources(this.deps.db, libraryId)).then(() => {
      const removed = stills.prune(stillSources(this.deps.db))
      if (removed) this.deps.log.info('Removed unused video stills', { files: removed })
    }).catch((err: unknown) => this.deps.log.debug('Video stills skipped', { error: (err as Error).message }))
  }

  /** Files whose title got a match need nothing more; those without one become videos or need attention. */
  refreshStatuses(libraryId: number): void {
    const { db } = this.deps
    const withImdb = db.select({ id: titles.id }).from(titles).where(isNotNull(titles.imdbId))
    // Only titles actually looked up: one the catalogue couldn't be asked about isn't "no match" yet.
    const withoutImdb = db.select({ id: titles.id }).from(titles).where(and(isNull(titles.imdbId), isNotNull(titles.metaCheckedAt), not(isVideoRow)))
    db.update(mediaFiles)
      .set({ status: 'matched', problem: null })
      .where(and(eq(mediaFiles.libraryId, libraryId), ne(mediaFiles.status, 'ignored'), eq(mediaFiles.problem, NO_MATCH), inArray(mediaFiles.titleId, withImdb)))
      .run()
    db.update(mediaFiles)
      .set({ status: 'unmatched', problem: NO_MATCH })
      .where(and(eq(mediaFiles.libraryId, libraryId), ne(mediaFiles.status, 'ignored'), isNull(mediaFiles.problem), inArray(mediaFiles.titleId, withoutImdb)))
      .run()
    this.makeVideos(libraryId)
  }

  /**
   * Turns files that are neither a known film nor part of a show into videos. An episode with
   * its number stays with its show, even one the catalogue doesn't know.
   */
  private makeVideos(libraryId: number): void {
    const { db } = this.deps
    const isUnknown = or(isNull(mediaFiles.titleId), and(isNull(titles.imdbId), isNotNull(titles.metaCheckedAt), not(isVideoRow)))
    const unknown = db
      .select({ file: mediaFiles, title: titles })
      .from(mediaFiles)
      .leftJoin(titles, eq(titles.id, mediaFiles.titleId))
      .where(and(eq(mediaFiles.libraryId, libraryId), eq(mediaFiles.manual, false), isNull(mediaFiles.episode), isUnknown))
      .orderBy(mediaFiles.id)
      .all()
    if (!unknown.length) return

    db.transaction(() => {
      const kept = new Set<number>()
      for (const { file, title } of unknown) {
        // The first file of a film keeps its title, and with it what was watched of it.
        const keepsTitle = title?.type === 'movie' && !kept.has(title.id)
        if (keepsTitle) {
          kept.add(title.id)
          db.update(titles).set({ matchKey: videoKey(file.path), name: videoName(file.path), year: null }).where(eq(titles.id, title.id)).run()
        }
        const titleId = keepsTitle ? title.id : this.addVideo(libraryId, file.path, file.addedAt, title?.metaCheckedAt ?? null)
        const status = file.status === 'ignored' ? ('ignored' as const) : ('matched' as const)
        db.update(mediaFiles).set({ titleId, season: null, status, problem: null }).where(eq(mediaFiles.id, file.id)).run()
      }
      this.removeEmptyTitles(libraryId)
    })
  }
}

function dirEntry(map: Map<string, DirEntry>, dir: string): DirEntry {
  let e = map.get(dir)
  if (!e) {
    e = { videos: [], subs: [] }
    map.set(dir, e)
  }
  return e
}
