import path from 'node:path'
import { and, count, eq, sum } from 'drizzle-orm'
import { Hono } from 'hono'
import { z } from 'zod'
import { newPublicId } from '../auth/tokens.js'
import type { AppDeps, AppEnv } from '../context.js'
import type { Db } from '../db/client.js'
import { LIBRARY_KINDS, type LibraryKind, albums, libraries, libraryFolders, mediaFiles, titles } from '../db/schema.js'
import { ApiError } from '../http/errors.js'
import { readJson } from '../http/validate.js'
import { listDrives } from '../library/drives.js'
import { isOpen } from '../library/folderAccess.js'
import { type FolderSummary, folderName, isWithin, listSubfolders, resolveMediaFolder, summarizeFolder } from '../library/folders.js'
import { AUDIO_EXTENSIONS } from '../library/music.js'
import { VIDEO_EXTENSIONS } from '../library/parse.js'
import { isVideoRow } from '../library/videos.js'
import { requireOwner } from './middleware.js'

const Folders = z.array(z.string().min(1).max(1024)).min(1).max(20)

const CreateBody = z.object({
  name: z.string().trim().min(1).max(64),
  kind: z.enum(LIBRARY_KINDS),
  folders: Folders,
})

const UpdateBody = z.object({
  name: z.string().trim().min(1).max(64).optional(),
  folders: Folders.optional(),
  kind: z.enum(LIBRARY_KINDS).optional(),
})

type LibraryRow = typeof libraries.$inferSelect

export function libraryRoutes(deps: AppDeps) {
  const { db } = deps
  const app = new Hono<AppEnv>()
  app.use('*', requireOwner(deps))

  const find = (publicId: string): LibraryRow => {
    const lib = db.select().from(libraries).where(eq(libraries.publicId, publicId)).get()
    if (!lib) throw new ApiError(404, 'not_found', "That library doesn't exist.")
    return lib
  }

  /** Resolves folders to real paths inside the media root. Folders the library already has are kept as stored, so an unplugged drive doesn't block an edit. */
  const resolveAll = async (input: string[], keep: string[] = []) => {
    const folders = [...new Set(await Promise.all(input.map((f) => (keep.includes(f) ? f : resolveMediaFolder(deps.env.mediaRoot, f, deps.folderAccess.openFolders())))))]
    for (const f of folders) {
      if (folders.some((g) => g !== f && isWithin(g, f))) throw new ApiError(400, 'folder_nested', `${folderName(f)} is inside another folder you picked.`)
    }
    return folders
  }

  /** Other libraries with a folder that is, holds, or sits inside one of these: their files would be scanned twice. */
  const overlapping = (dbx: Pick<typeof db, 'select'>, folders: string[], exceptLibraryId?: number) =>
    dbx
      .select({ path: libraryFolders.path, libraryId: libraryFolders.libraryId, name: libraries.name })
      .from(libraryFolders)
      .innerJoin(libraries, eq(libraries.id, libraryFolders.libraryId))
      .all()
      .filter((o) => o.libraryId !== exceptLibraryId && folders.some((f) => isWithin(o.path, f) || isWithin(f, o.path)))

  /**
   * Checks run inside the write transaction: better-sqlite3 runs it
   * synchronously, so a second request can't add the same folder or name
   * between the check and the write.
   */
  const assertFree = (tx: Pick<typeof db, 'select'>, opts: { folders?: string[]; name?: string; exceptLibraryId?: number }) => {
    if (opts.folders) {
      const clash = overlapping(tx, opts.folders, opts.exceptLibraryId)[0]
      if (clash) throw new ApiError(409, 'folder_in_use', `${folderName(clash.path)} overlaps a folder of ${clash.name}.`)
    }
    if (opts.name) {
      const wanted = opts.name.toLowerCase()
      const taken = tx.select({ id: libraries.id, name: libraries.name }).from(libraries).all()
        .find((l) => l.id !== opts.exceptLibraryId && l.name.toLowerCase() === wanted)
      if (taken) throw new ApiError(409, 'name_taken', `There is already a library called ${taken.name}.`)
    }
  }

  /** The room each kind of media takes up: a library of films may hold shows and videos too. */
  const bytesByKind = (lib: LibraryRow): Record<LibraryKind, number> => {
    const rows = db
      .select({ type: titles.type, isVideo: isVideoRow, bytes: sum(mediaFiles.size) })
      .from(mediaFiles)
      .leftJoin(titles, eq(titles.id, mediaFiles.titleId))
      .where(eq(mediaFiles.libraryId, lib.id))
      .groupBy(titles.type, isVideoRow)
      .all()
    const bytes = { movies: 0, shows: 0, videos: 0, music: 0 }
    for (const row of rows) bytes[kindOf(row, lib)] += Number(row.bytes)
    return bytes
  }

  const toDto = (lib: LibraryRow) => {
    const folders = db.select({ path: libraryFolders.path }).from(libraryFolders).where(eq(libraryFolders.libraryId, lib.id)).all()
    const files = db
      .select({ n: count(), bytes: sum(mediaFiles.size) })
      .from(mediaFiles)
      .where(eq(mediaFiles.libraryId, lib.id))
      .get()
    const unmatched = db
      .select({ n: count() })
      .from(mediaFiles)
      .where(and(eq(mediaFiles.libraryId, lib.id), eq(mediaFiles.status, 'unmatched')))
      .get()
    // Music counts albums; the others count titles.
    const titleCount = lib.kind === 'music'
      ? db.select({ n: count() }).from(albums).where(eq(albums.libraryId, lib.id)).get()
      : db.select({ n: count() }).from(titles).where(eq(titles.libraryId, lib.id)).get()
    const progress = deps.scanner.progress()
    return {
      id: lib.publicId,
      name: lib.name,
      kind: lib.kind,
      folders: folders.map((f) => f.path),
      /** Those the owner still has to open to the server, in the app on the PC it runs on. */
      closedFolders: folders.map((f) => f.path).filter((f) => !isOpen(deps.folderAccess, f)),
      files: files?.n ?? 0,
      bytes: Number(files?.bytes ?? 0),
      bytesByKind: bytesByKind(lib),
      titles: titleCount?.n ?? 0,
      unmatched: unmatched?.n ?? 0,
      /** Other libraries sharing a folder with this one (from before overlaps were refused). */
      overlaps: [...new Set(overlapping(db, folders.map((f) => f.path), lib.id).map((o) => o.name))],
      lastScanAt: lib.lastScanAt?.toISOString() ?? null,
      lastScanError: lib.lastScanError,
      scan: progress.running?.libraryId === lib.publicId ? progress.running : progress.queued.includes(lib.publicId) ? 'queued' : null,
    }
  }

  app.get('/', (c) => c.json(db.select().from(libraries).orderBy(libraries.createdAt).all().map(toDto)))

  app.post('/', async (c) => {
    const body = await readJson(c, CreateBody)
    const folders = await resolveAll(body.folders)
    const lib = db.transaction((tx) => {
      assertFree(tx, { folders, name: body.name })
      const row = tx.insert(libraries).values({ publicId: newPublicId(), name: body.name, kind: body.kind, createdAt: deps.now() }).returning().get()
      tx.insert(libraryFolders).values(folders.map((p) => ({ libraryId: row.id, path: p }))).run()
      return row
    })
    deps.scanner.enqueue(lib.id)
    deps.onConfigChanged()
    return c.json(toDto(lib), 201)
  })

  app.patch('/:id', async (c) => {
    const body = await readJson(c, UpdateBody)
    const lib = find(c.req.param('id'))
    const current = db.select({ path: libraryFolders.path }).from(libraryFolders).where(eq(libraryFolders.libraryId, lib.id)).all().map((f) => f.path)
    const folders = body.folders ? await resolveAll(body.folders, current) : null
    const kind = body.kind && body.kind !== lib.kind ? body.kind : null
    if (kind && (kind === 'music' || lib.kind === 'music')) {
      throw new ApiError(400, 'wrong_kind', 'Music and video are read in different ways. Remove this library and add its folder again.')
    }
    db.transaction((tx) => {
      assertFree(tx, { folders: folders ?? undefined, name: body.name, exceptLibraryId: lib.id })
      if (kind) changeKind(tx, lib.id, kind)
      if (body.name) tx.update(libraries).set({ name: body.name }).where(eq(libraries.id, lib.id)).run()
      if (folders) {
        tx.delete(libraryFolders).where(eq(libraryFolders.libraryId, lib.id)).run()
        tx.insert(libraryFolders).values(folders.map((p) => ({ libraryId: lib.id, path: p }))).run()
      }
    })
    // A scan under way would go on matching files as what the library held before.
    if (kind) deps.scanner.stop(lib.id)
    if (kind || folders) {
      deps.scanner.enqueue(lib.id)
      deps.onConfigChanged()
    }
    return c.json(toDto(find(lib.publicId)))
  })

  /** Removes the library from the server. The media files on disk are not touched. */
  app.delete('/:id', (c) => {
    const lib = find(c.req.param('id'))
    deps.scanner.stop(lib.id)
    db.delete(libraries).where(eq(libraries.id, lib.id)).run()
    deps.onConfigChanged()
    return c.body(null, 204)
  })

  app.post('/:id/scan', (c) => {
    const lib = find(c.req.param('id'))
    deps.scanner.enqueue(lib.id)
    // The app asks for this after it opened a folder, which can be watched from now on.
    deps.onConfigChanged()
    return c.json(toDto(lib), 202)
  })

  app.delete('/:id/scan', (c) => {
    const lib = find(c.req.param('id'))
    deps.scanner.stop(lib.id)
    return c.body(null, 204)
  })

  return app
}

/** No file has this time, so the next scan looks at every file as if it had changed. */
const NEVER_READ = 0

/** Forgets what the files were taken for. The files keep their ids and the day they came. */
function changeKind(tx: Pick<Db, 'update' | 'delete'>, libraryId: number, kind: LibraryKind): void {
  tx.update(libraries).set({ kind }).where(eq(libraries.id, libraryId)).run()
  tx.update(mediaFiles).set({ mtimeMs: NEVER_READ, manual: false }).where(eq(mediaFiles.libraryId, libraryId)).run()
  tx.delete(titles).where(eq(titles.libraryId, libraryId)).run()
}

/** How long the picker waits for folder counts before showing what it has. */
const SUMMARY_BUDGET_MS = 2500
const SUMMARY_TTL_MS = 60_000

/** Stands for the PC itself, above its drives, where any folder may be picked. */
const THIS_PC = ''
const NOT_COUNTED: FolderSummary = { videos: 0, audio: 0, episodes: 0, bytes: 0, complete: false }

interface Place {
  name: string
  path: string
}

async function foldersIn(dir: string, openFolders: string[] | null): Promise<Place[]> {
  if (dir === THIS_PC) return (openFolders ?? (await listDrives())).map((folder) => ({ name: folderName(folder), path: folder }))
  return (await listSubfolders(dir)).map((name) => ({ name, path: path.join(dir, name) }))
}

/** The way down to a folder, starting with the place the picker opens at. */
function crumbsTo(dir: string, root: string, openFolders: string[] | null): Place[] {
  if (dir === root) return [{ name: root === THIS_PC ? 'This PC' : 'Media', path: root }]
  const isTop = path.dirname(dir) === dir || openFolders?.some((open) => open === dir)
  const above = isTop ? root : path.dirname(dir)
  return [...crumbsTo(above, root, openFolders), { name: folderName(dir), path: dir }]
}

/** Folder picker for the Add and Edit library dialogs. */
export function browseRoutes(deps: AppDeps) {
  const app = new Hono<AppEnv>()
  app.use('*', requireOwner(deps))
  // Recent counts, so going back and forth in the picker doesn't walk the same folders again.
  const cache = new Map<string, { at: number; summary: FolderSummary }>()
  const summary = async (dir: string, deadline: number): Promise<FolderSummary> => {
    const hit = cache.get(dir)
    if (hit && Date.now() - hit.at < SUMMARY_TTL_MS) return hit.summary
    const s = await summarizeFolder(dir, deadline, VIDEO_EXTENSIONS, AUDIO_EXTENSIONS)
    if (s.complete) {
      if (cache.size > 500) cache.delete(cache.keys().next().value!)
      cache.set(dir, { at: Date.now(), summary: s })
    }
    return s
  }

  app.get('/', async (c) => {
    const { mediaRoot } = deps.env
    const openFolders = deps.folderAccess.openFolders()
    const root = mediaRoot === null ? THIS_PC : await resolveMediaFolder(mediaRoot, '.')
    const asked = c.req.query('path')
    const dir = asked ? await resolveMediaFolder(mediaRoot, asked, openFolders) : root
    const folders = await foldersIn(dir, openFolders)
    const owners = deps.db
      .select({ path: libraryFolders.path, id: libraries.publicId, name: libraries.name })
      .from(libraryFolders)
      .innerJoin(libraries, eq(libraries.id, libraryFolders.libraryId))
      .all()
    /** The library a folder already belongs to (it, or a folder above it, is one of its folders). */
    const libraryOf = (p: string) => {
      const o = owners.find((x) => isWithin(x.path, p))
      return o ? { id: o.id, name: o.name } : null
    }
    /** Libraries with a folder inside this one: picking it would scan their files twice. */
    const holds = (p: string) => {
      const inside = owners.filter((o) => p === THIS_PC || (o.path !== p && isWithin(p, o.path)))
      return [...new Set(inside.map((o) => o.id))]
    }

    const deadline = Date.now() + SUMMARY_BUDGET_MS
    // A few at a time: network shares answer slowly to many parallel reads.
    const summaries: FolderSummary[] = new Array(folders.length)
    let next = 0
    const worker = async () => {
      while (next < folders.length) {
        const i = next++
        summaries[i] = await summary(folders[i]!.path, deadline)
      }
    }
    const countedHere = dir === THIS_PC ? NOT_COUNTED : summary(dir, deadline)
    const [here] = await Promise.all([countedHere, ...Array.from({ length: 4 }, worker)])
    const hasFolders = await Promise.all(folders.map(async (f) => (await listSubfolders(f.path)).length > 0))

    const crumbs = crumbsTo(dir, root, openFolders)
    return c.json({
      root,
      path: dir,
      parent: crumbs.at(-2)?.path ?? null,
      crumbs,
      here: { ...here, library: dir === THIS_PC ? null : libraryOf(dir), holds: holds(dir) },
      folders: folders.map((f, i) => ({
        ...f,
        ...summaries[i]!,
        hasFolders: hasFolders[i]!,
        library: libraryOf(f.path),
        holds: holds(f.path),
      })),
    })
  })
  return app
}

/** What a file is, by its title. One without a title, such as a song, is what its library holds. */
function kindOf(file: { type: 'movie' | 'show' | null; isVideo: unknown }, library: LibraryRow): LibraryKind {
  if (file.isVideo) return 'videos'
  if (file.type === 'show') return 'shows'
  return file.type === 'movie' ? 'movies' : library.kind
}
