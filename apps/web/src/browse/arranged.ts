import { useMemo } from 'react'
import type { WatchingItem } from '../api/types'
import { searchWords } from '../library/search'
import { arrange } from '../library/sort'
import type { Shelf, Title } from '../library/titles'
import { useCatalogue } from '../state/catalogue'
import { type ShelfView, useShelfView } from '../state/preferences'
import { useSearch } from '../state/search'

/** What a shelf shows, in order. */
export interface Arranged {
  shelf: Shelf
  view: ShelfView
  /** All titles of the shelf, also those that don't match. */
  all: Title[]
  titles: Title[]
  watching: WatchingItem[]
  isSearch: boolean
}

const NOTHING: WatchingItem[] = []

export function useArranged(shelf: Shelf): Arranged {
  const { shelves, watching } = useCatalogue()
  const view = useShelfView(shelf)
  const search = useSearch()
  const all = shelves[shelf]
  const titles = useMemo(() => arrange(all, view.sort, searchWords(search)), [all, view.sort, search])
  const isSearch = search.trim() !== ''
  return { shelf, view, all, titles, watching: isSearch ? NOTHING : watching[shelf], isSearch }
}
