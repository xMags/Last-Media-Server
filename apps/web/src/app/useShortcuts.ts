import { useEffect } from 'react'
import { type Route, pathOf } from '../library/routes'
import { SHELVES, type Shelf } from '../library/titles'
import { setSearch } from '../state/search'
import { goBack, navigate } from './router'

export const SEARCH_FIELD = 'search'

const STARTS_SEARCH = /^[\p{L}\p{N}]$/u
const TAKES_TEXT = 'input:not([type=checkbox], [type=range]), textarea, [contenteditable], [role=listbox]'
const SHELF_KEYS: Record<string, Shelf | undefined> = { 1: SHELVES[0], 2: SHELVES[1], 3: SHELVES[2] }

/** The keys that work everywhere. Those that move between tiles are in useTileKeys. */
export function useShortcuts(route: Route | { moveTo: string }): void {
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      // A dialog keeps the keyboard to itself.
      if (event.defaultPrevented || document.querySelector('dialog[open]')) return
      if (event.key === 'Escape') return escape(route)
      if (event.altKey || event.metaKey) return
      if (event.ctrlKey) return withControl(event)
      if (event.target instanceof Element && event.target.closest(TAKES_TEXT)) return

      if (event.key === '/') {
        event.preventDefault()
        searchField()?.select()
      } else if (STARTS_SEARCH.test(event.key)) {
        // The letter itself still arrives, now in the field.
        searchField()?.focus()
      }
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [route])
}

function withControl(event: KeyboardEvent) {
  const shelf = SHELF_KEYS[event.key]
  if (event.key.toLowerCase() !== 'f' && !shelf) return
  event.preventDefault()
  if (shelf) navigate(pathOf({ page: 'shelf', shelf }))
  else searchField()?.select()
}

/** Goes back from a page, or clears the search on a shelf. */
function escape(route: Route | { moveTo: string }) {
  if ('moveTo' in route) return
  if (route.page !== 'shelf') return goBack(parentOf(route))
  setSearch('')
  searchField()?.blur()
}

function parentOf(route: Route): string {
  if (route.page === 'title') return pathOf({ page: 'shelf', shelf: route.shelf })
  if (route.page === 'wrongTitle') return pathOf({ page: 'title', shelf: 'films', id: route.filmId })
  if (route.page === 'addon') return pathOf({ page: 'server', section: 'addons' })
  return '/films'
}

function searchField(): HTMLInputElement | null {
  return document.querySelector<HTMLInputElement>(`#${SEARCH_FIELD}`)
}
