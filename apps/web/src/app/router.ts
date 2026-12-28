import { Store, useStore } from '../state/store'

/** One place in the browser's history. */
export interface Place {
  path: string
  query: string
  /** Names this place in the history, also after going back to it. */
  key: string
  /** How many pages of ours are before this one. */
  depth: number
  /** The page it was opened from, for the way back. */
  from: string | null
}

type Stored = Pick<Place, 'key' | 'depth' | 'from'>

const place = new Store(readPlace())
/** How far each place was scrolled. */
const scrolled = new Map<string, number>()

export const usePlace = () => useStore(place)
export const currentPlace = place.get

/** Follows the back and forward buttons. Call once at the start. */
export function startRouter(): void {
  window.history.scrollRestoration = 'manual'
  window.history.replaceState(storedOf(place.get()), '')
  window.addEventListener('popstate', () => {
    keepScroll()
    place.set(readPlace())
  })
}

export function navigate(to: string, from: string | null = null): void {
  if (to === place.get().path) return
  keepScroll()
  const stored = { key: newKey(), depth: place.get().depth + 1, from }
  window.history.pushState(stored, '', to)
  place.set(readPlace())
}

/** Goes elsewhere without leaving this place in the history. */
export function replace(to: string): void {
  const { depth, from } = place.get()
  window.history.replaceState({ key: newKey(), depth, from }, '', to)
  place.set(readPlace())
}

/** Goes to the page before this one, or to `parent` when this one was opened directly. */
export function goBack(parent: string): void {
  if (place.get().depth > 0) window.history.back()
  else replace(parent)
}

/** How far this place was scrolled when it was left, or 0 for a new one. */
export function scrollOf(key: string): number {
  return scrolled.get(key) ?? 0
}

/** Whether this place has been left before, so it was come back to. */
export function isReturn(key: string): boolean {
  return scrolled.has(key)
}

function keepScroll() {
  scrolled.set(place.get().key, window.scrollY)
}

function readPlace(): Place {
  const stored = window.history.state as Stored | null
  return {
    path: window.location.pathname,
    query: window.location.search,
    key: stored?.key ?? newKey(),
    depth: stored?.depth ?? 0,
    from: stored?.from ?? null,
  }
}

function storedOf({ key, depth, from }: Place): Stored {
  return { key, depth, from }
}

function newKey(): string {
  return `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`
}
