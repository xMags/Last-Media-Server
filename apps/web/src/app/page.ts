import { useEffect, useLayoutEffect, useSyncExternalStore } from 'react'
import { Store, useStore } from '../state/store'
import { isReturn, navigate, scrollOf, usePlace } from './router'

const APP_NAME = 'Last Media Server'
/** These are in step with the styles. */
const narrowWindow = window.matchMedia('(max-width: 819px)')
const SIDE = 32
const SIDE_NARROW = 16

/** The name of the open page, for the way back to it. */
const pageName = new Store('')

export const usePageName = () => useStore(pageName)

/** Names the page, and shows it as far down as it was when it was left. */
export function usePage(name: string): void {
  const { key } = usePlace()
  useLayoutEffect(() => {
    // Newer browsers answer with a promise, which isn't a clean-up function.
    void window.scrollTo(0, scrollOf(key))
  }, [key])
  useEffect(() => {
    pageName.set(name)
    document.title = name ? `${name} · ${APP_NAME}` : APP_NAME
  }, [name])
}

/** Opens a page that leads back to this one by its name. */
export function openFromHere(path: string): void {
  navigate(path, pageName.get())
}

/** Whether the open page has been come back to. */
export function useIsReturn(): boolean {
  return isReturn(usePlace().key)
}

/** The width between the sides of the page, without the place kept for the scrollbar. */
export function usePageWidth(): { width: number; isNarrow: boolean } {
  const width = useSyncExternalStore(onResize, () => document.body.clientWidth)
  const isNarrow = useSyncExternalStore(onResize, () => narrowWindow.matches)
  return { width: width - 2 * (isNarrow ? SIDE_NARROW : SIDE), isNarrow }
}

function onResize(listener: () => void) {
  window.addEventListener('resize', listener)
  return () => window.removeEventListener('resize', listener)
}
