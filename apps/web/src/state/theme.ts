import { useLayoutEffect } from 'react'
import { Store, useStore } from './store'

/**
 * Light or dark. The choice belongs to this browser, not to the server. "System" follows the
 * device and changes with it. index.html applies the same rule before the first paint, so
 * there is no flash of the wrong theme; keep the two in step.
 */
export type ThemeChoice = 'system' | 'light' | 'dark'
export type Theme = 'light' | 'dark'

/** What a page changes about the whole window while it is open. */
export interface PageLook {
  /** Null for the theme chosen by the person. */
  theme: Theme | null
  ground: string | null
  /** The wide picture behind the top of the page. */
  backdrop: string | null
}

const KEY = 'lms-theme'
const PLAIN: PageLook = { theme: null, ground: null, backdrop: null }
const deviceIsLight = window.matchMedia('(prefers-color-scheme: light)')

const choice = new Store<ThemeChoice>(readChoice())
const theme = new Store<Theme>(themeFor(choice.get()))
const look = new Store(PLAIN)

export const useThemeChoice = () => useStore(choice)
export const useTheme = () => useStore(theme)
export const useBackdrop = () => useStore(look).backdrop

/** Follows the device and the open page. Call once at the start. */
export function startTheme(): void {
  deviceIsLight.addEventListener('change', () => theme.set(themeFor(choice.get())))
  theme.subscribe(apply)
  look.subscribe(apply)
  apply()
}

export function chooseTheme(next: ThemeChoice): void {
  try {
    if (next === 'system') localStorage.removeItem(KEY)
    else localStorage.setItem(KEY, next)
  } catch {
    // Storage is blocked: the choice lasts until the page is loaded again.
  }
  choice.set(next)
  theme.set(themeFor(next))
}

export function usePageLook({ theme, ground, backdrop }: PageLook): void {
  useLayoutEffect(() => {
    look.set({ theme, ground, backdrop })
    return () => look.set(PLAIN)
  }, [theme, ground, backdrop])
}

function apply() {
  const { dataset, style } = document.documentElement
  const { theme: pageTheme, ground } = look.get()
  dataset.theme = pageTheme ?? theme.get()
  if (ground) style.setProperty('--ground', ground)
  else style.removeProperty('--ground')
}

function themeFor(chosen: ThemeChoice): Theme {
  if (chosen !== 'system') return chosen
  return deviceIsLight.matches ? 'light' : 'dark'
}

function readChoice(): ThemeChoice {
  try {
    const stored = localStorage.getItem(KEY)
    return stored === 'light' || stored === 'dark' ? stored : 'system'
  } catch {
    return 'system'
  }
}
