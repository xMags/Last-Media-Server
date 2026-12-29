import type { Library, LinkedService, OutsideView } from '../api/types'
import { domainOf } from './outside'
import { counted, filesNeedAName, joined } from './words'

/** The line below each name in the list of the Server pages. */
export interface ServerStatus {
  text: string
  /** Waiting is for the owner to do something, or for something to finish. */
  tone: 'plain' | 'waiting' | 'failing'
}

const plain = (text: string): ServerStatus => ({ text, tone: 'plain' })
const waiting = (text: string): ServerStatus => ({ text, tone: 'waiting' })
const failing = (text: string): ServerStatus => ({ text, tone: 'failing' })

const NEEDS_PERMISSION = 'Needs your permission'

type LibraryFacts = Pick<Library, 'scan' | 'closedFolders' | 'lastScanError' | 'titles'>

export function librariesStatus(libraries: LibraryFacts[], unnamedFiles: number): ServerStatus {
  if (libraries.length === 0) return plain('None yet')
  if (libraries.some((library) => library.scan)) return plain('Scanning')
  if (libraries.some((library) => library.closedFolders.length > 0)) return waiting(NEEDS_PERMISSION)
  if (libraries.some((library) => library.lastScanError)) return failing('Last scan failed')
  if (unnamedFiles > 0) return waiting(filesNeedAName(unnamedFiles))
  const titles = libraries.reduce((sum, library) => sum + library.titles, 0)
  return plain(counted(titles, 'title'))
}

export function peopleStatus(people: number, apps: number): ServerStatus {
  return plain(joined([counted(people, 'person', 'people'), apps > 0 ? counted(apps, 'app') : null]))
}

export function addonsStatus(addons: Array<Pick<LinkedService, 'enabled' | 'status'>>): ServerStatus {
  if (addons.length === 0) return plain('None yet')
  const inUse = addons.filter((addon) => addon.enabled)
  if (inUse.length === 0) return plain('All off')
  const failures = inUse.filter((addon) => addon.status === 'error').length
  return failures > 0 ? failing(`${failures} not responding`) : plain(`${inUse.length} on`)
}

export function settingsStatus(version: string): ServerStatus {
  return plain(`Version ${version}`)
}

export function outsideStatus({ mode, outsideUrl, tunnel }: OutsideView): ServerStatus {
  if (mode === 'off') return plain('Home network only')
  if (mode === 'tunnel' && tunnel.tokenSet) {
    if (!tunnel.isAllowed) return waiting(NEEDS_PERMISSION)
    if (tunnel.state === 'starting') return waiting('Connecting')
    if (tunnel.state === 'retrying') return failing('Not connected')
    if (tunnel.state === 'failed') return failing("Can't start")
  }
  return outsideUrl ? plain(domainOf(outsideUrl)) : waiting('Not set up yet')
}
