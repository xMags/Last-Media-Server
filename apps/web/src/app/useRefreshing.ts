import { useEffect } from 'react'
import { clearCatalogue, refreshCatalogue } from '../state/catalogue'
import { clearLibraries, isAnyScanning, refreshLibraries, useLibraries } from '../state/libraries'
import { setSearch } from '../state/search'
import { useIsAway, useMe } from '../state/session'
import { clearSettings, refreshSettings } from '../state/settings'
import { clearUnnamed, refreshUnnamed } from '../state/unnamed'
import { clearColours } from '../titles/colours'
import { clearDetails } from '../titles/details'

/** How often the server is asked for new titles while the page is visible. */
const REFRESH_MS = 30_000
/** How often it is asked how far a scan is. */
const SCAN_MS = 2500

/** Keeps what the server knows up to date while someone is signed in. */
export function useRefreshing(): void {
  const isOwner = useMe().role === 'owner'
  const isAway = useIsAway()
  const isScanning = isAnyScanning(useLibraries().list)

  useEffect(() => {
    if (isAway) return
    const refresh = () => {
      if (document.hidden) return
      void refreshCatalogue()
      if (!isOwner) return
      void refreshUnnamed()
      void refreshLibraries()
      void refreshSettings()
    }
    refresh()
    const refreshing = setInterval(refresh, REFRESH_MS)
    document.addEventListener('visibilitychange', refresh)
    return () => {
      clearInterval(refreshing)
      document.removeEventListener('visibilitychange', refresh)
    }
  }, [isOwner, isAway])

  useEffect(() => {
    if (!isScanning || isAway) return
    const watching = setInterval(() => {
      if (!document.hidden) void refreshLibraries()
    }, SCAN_MS)
    return () => clearInterval(watching)
  }, [isScanning, isAway])

  // The next person to sign in must not see what this one could.
  useEffect(() => forgetEverything, [])
}

function forgetEverything() {
  clearCatalogue()
  clearUnnamed()
  clearLibraries()
  clearSettings()
  clearDetails()
  clearColours()
  setSearch('')
}
