import { errorText, getFresh } from '../api/client'
import type { LibraryAnswer, WatchingItem } from '../api/types'
import { NO_SHELVES, type Shelf, type Shelves, shelvesOf } from '../library/titles'
import { Store, useStore } from './store'

/**
 * The full list of films, shows, videos and albums, and what is being watched. Sorting and
 * searching happen here in the browser, so typing never waits for the network.
 */
export interface Catalogue {
  isLoaded: boolean
  serverName: string
  shelves: Shelves
  watching: Record<Shelf, WatchingItem[]>
  /** Why there is no list, while there is none. */
  problem: string | null
}

const EMPTY: Catalogue = {
  isLoaded: false,
  serverName: '',
  shelves: NO_SHELVES,
  watching: { films: [], shows: [], videos: [], music: [] },
  problem: null,
}

const catalogue = new Store(EMPTY)
/** Grows with every answer, so open pages know when to ask for their own details again. */
export const refreshes = new Store(0)

let libraryTag: string | null = null
let watchingTag: string | null = null
let latestRequest = 0

export const useCatalogue = () => useStore(catalogue)
export const useRefreshes = () => useStore(refreshes)

/** Asks for anything new. The server answers in a word when there is nothing. */
export async function refreshCatalogue(): Promise<void> {
  const request = ++latestRequest
  const [library, watching] = await Promise.allSettled([
    getFresh<LibraryAnswer>('/library', libraryTag),
    getFresh<WatchingItem[]>('/library/watching', watchingTag),
  ])
  // An older answer must not replace a newer one.
  if (request !== latestRequest) return

  let next = catalogue.get()
  if (library.status === 'rejected') {
    next = { ...next, problem: errorText(library.reason) }
  } else if (library.value.isSame) {
    next = next.problem ? { ...next, problem: null } : next
  } else {
    const { answer, tag } = library.value
    libraryTag = tag
    next = {
      ...next,
      isLoaded: true,
      serverName: answer.serverName,
      shelves: shelvesOf(answer),
      problem: null,
    }
  }
  // Without it the library still works, so a failure here only leaves the row as it was.
  if (watching.status === 'fulfilled' && !watching.value.isSame) {
    watchingTag = watching.value.tag
    next = { ...next, watching: watchingOn(watching.value.answer) }
  }

  catalogue.set(next)
  refreshes.set(refreshes.get() + 1)
}

export function clearCatalogue(): void {
  latestRequest += 1
  libraryTag = null
  watchingTag = null
  catalogue.set(EMPTY)
}

function watchingOn(items: WatchingItem[]): Catalogue['watching'] {
  const films = items.filter((item) => item.kind === 'film')
  return {
    films: films.filter((item) => !item.isVideo),
    shows: items.filter((item) => item.kind === 'show'),
    videos: films.filter((item) => item.isVideo),
    music: [],
  }
}
