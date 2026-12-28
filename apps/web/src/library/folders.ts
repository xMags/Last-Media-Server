import type { FolderCounts, FolderUse, LibraryKind } from '../api/types'
import { count, joined, size } from './words'

/** This many files that look like episodes make a folder one of shows. */
const FEWEST_EPISODES = 2
const EPISODE_SHARE = 0.3
/** A name this short is likely an abbreviation, as in `tv`. */
const ABBREVIATION_LENGTH = 3

/** What a new library most likely holds, going by its first folder. */
export function suggestedKind({ audio, videos, episodes }: FolderCounts): LibraryKind {
  if (audio > videos) return 'music'
  return episodes >= Math.max(FEWEST_EPISODES, videos * EPISODE_SHARE) ? 'shows' : 'movies'
}

/** `home_videos` becomes `Home Videos`. */
export function suggestedName(folder: string): string {
  if (folder.length <= ABBREVIATION_LENGTH) return folder.toUpperCase()
  return folder.replace(/(^|[\s_-])\p{Ll}/gu, (start) => start.toUpperCase()).replace(/_+/g, ' ')
}

/** Whether `inner` is somewhere inside `outer`, whichever separator the server uses. */
export function isInside(outer: string, inner: string): boolean {
  if (outer === inner) return false
  if (/[\\/]$/.test(outer)) return inner.startsWith(outer)
  return inner.startsWith(`${outer}/`) || inner.startsWith(`${outer}\\`)
}

/** Last part of a path. A drive keeps its name, as in `D:`. */
export function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path
}

export function haveSameFolders(a: string[], b: string[]): boolean {
  return a.length === b.length && a.every((folder) => b.includes(folder))
}

/** `212 videos`, `12 videos · 480 songs · 4.1 GB`. A plus sign means there may be more. */
export function holds({ videos, audio, bytes, complete }: FolderCounts): string {
  if (videos === 0 && audio === 0) return complete ? 'No videos or music' : 'Large folder'
  const several = (number: number, one: string) => {
    if (number === 0) return null
    if (!complete) return `${count(number)}+ ${one}s`
    return `${count(number)} ${number === 1 ? one : `${one}s`}`
  }
  return joined([several(videos, 'video'), several(audio, 'song'), size(bytes)])
}

/** Why a folder can't be part of this library, or null when it can. `libraryId` is null for a new one. */
export function takenBy({ library, holds }: FolderUse, libraryId: string | null): string | null {
  if (library && library.id !== libraryId) return `In ${library.name}`
  return holds.some((id) => id !== libraryId) ? 'Holds a library' : null
}

export function isEmptyFolder({ videos, audio, complete }: FolderCounts): boolean {
  return complete && videos === 0 && audio === 0
}

/** Adds a folder. One inside it, or around it, would be scanned twice, so the newer one wins. */
export function withFolder(folders: string[], added: string): string[] {
  const kept = folders.filter(
    (folder) => folder !== added && !isInside(added, folder) && !isInside(folder, added),
  )
  return [...kept, added]
}

/** `…/films/unsorted` for a long path, which is told apart by its end. */
export function shortPath(path: string, root: string): string {
  const separator = path.includes('\\') ? '\\' : '/'
  const inside = root && isInside(root, path) ? path.slice(root.length) : path
  const parts = inside.split(separator).filter(Boolean)
  if (parts.length > 2) return ['…', ...parts.slice(-2)].join(separator)
  return parts.join(separator) || path
}
