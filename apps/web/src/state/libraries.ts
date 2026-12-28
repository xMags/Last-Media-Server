import { errorText, get } from '../api/client'
import type { Library } from '../api/types'
import { refreshCatalogue } from './catalogue'
import { Store, useStore } from './store'
import { refreshUnnamed } from './unnamed'

/** The libraries and their scans, which only the owner sees. */
export interface Libraries {
  /** Null until they arrived. */
  list: Library[] | null
  problem: string | null
}

const EMPTY: Libraries = { list: null, problem: null }
const libraries = new Store(EMPTY)
let latestRequest = 0

export const useLibraries = () => useStore(libraries)

export async function refreshLibraries(): Promise<void> {
  const request = ++latestRequest
  try {
    const list = await get<Library[]>('/libraries')
    if (request !== latestRequest) return
    const wasScanning = isAnyScanning(libraries.get().list)
    libraries.set({ list, problem: null })
    if (wasScanning && !isAnyScanning(list)) void refreshAfterScan()
  } catch (error) {
    if (request === latestRequest) libraries.set({ ...libraries.get(), problem: errorText(error) })
  }
}

export function clearLibraries(): void {
  latestRequest += 1
  libraries.set(EMPTY)
}

export function isAnyScanning(list: Library[] | null): boolean {
  return list?.some((library) => library.scan !== null) ?? false
}

async function refreshAfterScan(): Promise<void> {
  await Promise.all([refreshCatalogue(), refreshUnnamed()])
}
