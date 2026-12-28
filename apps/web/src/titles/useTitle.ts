import { cssColour, filmPage } from '../library/colour'
import type { Shelf, Title } from '../library/titles'
import { useCatalogue } from '../state/catalogue'
import { usePageLook } from '../state/theme'
import { useArtworkColour } from './colours'

/** What the list already knows about a title, so its page has something to show at once. */
export function useListed(shelf: Shelf, id: string): Title | null {
  return useCatalogue().shelves[shelf].find((title) => title.id === id) ?? null
}

/** Film and show pages are dark in both themes, on the colour of the poster. */
export function useDarkPage(poster: string | null, backdrop: string | null): void {
  const colour = useArtworkColour(poster)
  usePageLook({ theme: 'dark', ground: colour && cssColour(filmPage(colour)), backdrop })
}
