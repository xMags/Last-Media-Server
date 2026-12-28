import type { Library } from '../api/types'
import { count } from './words'

/** `Scanning Films, 48 of 132 files`, or null when no scan is running. */
export function scanLine({ name, scan }: Pick<Library, 'name' | 'scan'>): string | null {
  if (!scan || scan === 'queued') return null
  return `${scan.phase === 'files' ? 'Scanning' : 'Fetching details for'} ${name}, ${progressOf(scan)}`
}

/** What a scan is doing: `Scanning`, and below it `48 of 132 files`. */
interface ScanState {
  doing: string
  soFar: string | null
}

/** The same in the row of its library, where the name is already said. */
export function scanState({ scan }: Pick<Library, 'scan'>): ScanState | null {
  if (!scan) return null
  if (scan === 'queued') return { doing: 'Waiting', soFar: null }
  return { doing: scan.phase === 'files' ? 'Scanning' : 'Fetching details', soFar: progressOf(scan) }
}

function progressOf(scan: Exclude<Library['scan'], 'queued' | null>): string {
  const unit = scan.phase === 'files' ? ' files' : ''
  if (scan.total === null) return `${count(scan.done)}${unit}`
  return `${count(scan.done)} of ${count(scan.total)}${unit}`
}
