import { Store, useStore } from './store'

/** What is typed in the search field. It stays while moving between the shelves. */
const search = new Store('')

export const useSearch = () => useStore(search)

export function setSearch(text: string): void {
  search.set(text)
}

/** What moves the keyboard from the search field to the first result, while there is a wall. */
let goToResults: (() => void) | null = null

export function onGoToResults(go: () => void): () => void {
  goToResults = go
  return () => {
    if (goToResults === go) goToResults = null
  }
}

export function leaveSearch(): void {
  goToResults?.()
}
