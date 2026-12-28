import { useEffect } from 'react'
import { replace } from '../app/router'
import { cssColour, filmPage } from '../library/colour'
import { pathOf } from '../library/routes'
import { SHELVES, type Shelf, type Title } from '../library/titles'
import { useCatalogue } from '../state/catalogue'
import { usePageLook } from '../state/theme'
import { useArtworkColour } from './colours'

/** What the list already knows about a title, so its page has something to show at once. */
export function useListed(shelf: Shelf, id: string): Title | null {
  return useCatalogue().shelves[shelf].find((title) => title.id === id) ?? null
}

/** Follows a title to its shelf: a video becomes a film or a show once it is known what it is. */
export function useMovedTitle(shelf: Shelf, id: string): void {
  const { shelves } = useCatalogue()
  const holder = SHELVES.find((other) => shelves[other].some((title) => title.id === id))
  useEffect(() => {
    if (holder && holder !== shelf) replace(pathOf({ page: 'title', shelf: holder, id }))
  }, [holder, shelf, id])
}

/** Film and show pages are dark in both themes, on the colour of the poster. */
export function useDarkPage(poster: string | null, backdrop: string | null): void {
  const colour = useArtworkColour(poster)
  usePageLook({ theme: 'dark', ground: colour && cssColour(filmPage(colour)), backdrop })
}
