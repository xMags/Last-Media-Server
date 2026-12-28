import { useEffect } from 'react'
import { type Route, pathOf } from '../library/routes'
import { SHELVES, type Shelf } from '../library/titles'
import { setSearch } from '../state/search'
import { goBack, navigate } from './router'

export const SEARCH_FIELD = 'search'

const STARTS_SEARCH = /^[\p{L}\p{N}]$/u
const TAKES_TEXT = 'input:not([type=checkbox], [type=range]), textarea, [contenteditable], [role=listbox]'
/** Ctrl with 1 for the first shelf, 2 for the second, and so on. */
const SHELF_KEYS = new Map<string, Shelf>(SHELVES.map((shelf, index) => [String(index + 1), shelf]))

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
  const shelf = SHELF_KEYS.get(event.key)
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
  if (route.page === 'wrongTitle') return pathOf({ page: 'title', shelf: route.shelf, id: route.filmId })
  if (route.page === 'addon') return pathOf({ page: 'server', section: 'addons' })
  return '/films'
}

function searchField(): HTMLInputElement | null {
  return document.querySelector<HTMLInputElement>(`#${SEARCH_FIELD}`)
}
