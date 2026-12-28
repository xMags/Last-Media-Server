import { matches } from './search'
import type { Shelf, Title } from './titles'

/** The orders of a wall or list, by the names they are remembered under. */
export const SORTS = ['added', 'title', 'year', 'size'] as const
export type Sort = (typeof SORTS)[number]

export const SORT_LABELS: Record<Sort, string> = {
  added: 'Recently added',
  title: 'Title',
  year: 'Year',
  size: 'Size',
}

/** The orders that mean something on a shelf: a clip has no year. */
export function sortsOn(shelf: Shelf): readonly Sort[] {
  return shelf === 'videos' ? SORTS.filter((sort) => sort !== 'year') : SORTS
}

export function isSort(value: unknown): value is Sort {
  return SORTS.includes(value as Sort)
}

export function isDescending(sort: Sort): boolean {
  return sort === 'added' || sort === 'size'
}

/** The titles that match, in this order. */
export function arrange(titles: Title[], sort: Sort, words: string[]): Title[] {
  const found = words.length === 0 ? [...titles] : titles.filter((title) => matches(title.search, words))
  return found.sort((a, b) => compareBy(sort, a, b) || compareNames(a, b))
}

function compareBy(sort: Sort, a: Title, b: Title): number {
  switch (sort) {
    case 'added':
      return compare(b.addedAt, a.addedAt)
    case 'title':
      return 0
    case 'year':
      // An unknown year goes last.
      return compare(a.year ?? Infinity, b.year ?? Infinity)
    case 'size':
      return b.sizeBytes - a.sizeBytes
  }
}

/** Titles that are equal so far follow by name, so the order never depends on the server's. */
function compareNames(a: Title, b: Title): number {
  return (
    compare(a.sortName, b.sortName) ||
    compare(a.year ?? -Infinity, b.year ?? -Infinity) ||
    compare(a.id, b.id)
  )
}

function compare<T extends string | number>(a: T, b: T): number {
  if (a === b) return 0
  return a < b ? -1 : 1
}
