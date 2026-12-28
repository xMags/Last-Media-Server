import type { Library, LibraryKind, User } from '../api/types'
import { isToday } from './dates'
import { SHELVES, type Shelf } from './titles'

/** The room that the libraries of one kind take up. */
export interface StoragePart {
  shelf: Shelf
  bytes: number
}

const KINDS: Record<Shelf, LibraryKind> = {
  films: 'movies',
  shows: 'shows',
  videos: 'videos',
  music: 'music',
}

/** By kind, without those that hold nothing. */
export function storage(libraries: Array<Pick<Library, 'kind' | 'bytes'>>): StoragePart[] {
  const parts = SHELVES.map((shelf) => {
    const ofKind = libraries.filter((library) => library.kind === KINDS[shelf])
    return { shelf, bytes: ofKind.reduce((sum, library) => sum + library.bytes, 0) }
  })
  return parts.filter((part) => part.bytes > 0)
}

/** Who used the server today, the last one first. */
export function hereToday<T extends Pick<User, 'lastActiveAt'>>(people: T[], now = new Date()): T[] {
  const here = people.filter((person) => isToday(person.lastActiveAt, now))
  return here.sort((one, other) => Date.parse(other.lastActiveAt!) - Date.parse(one.lastActiveAt!))
}
