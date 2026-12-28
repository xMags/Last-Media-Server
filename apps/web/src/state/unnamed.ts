import { get, send } from '../api/client'
import type { AttentionItem } from '../api/types'
import { shelfOfFile } from '../library/naming'
import type { Shelf } from '../library/titles'
import { refreshCatalogue } from './catalogue'
import { Store, useStore } from './store'

/** Files the server found no title for. Only the owner is told about them. */
export interface Unnamed {
  isLoaded: boolean
  waiting: AttentionItem[]
  /** Left out of the library by the owner. */
  ignored: AttentionItem[]
}

const EMPTY: Unnamed = { isLoaded: false, waiting: [], ignored: [] }
const unnamed = new Store(EMPTY)
let latestRequest = 0

export const useUnnamed = () => useStore(unnamed)

export async function refreshUnnamed(): Promise<void> {
  const request = ++latestRequest
  try {
    const [waiting, ignored] = await Promise.all([
      get<AttentionItem[]>('/attention'),
      get<AttentionItem[]>('/attention?status=ignored'),
    ])
    if (request === latestRequest) unnamed.set({ isLoaded: true, waiting, ignored })
  } catch {
    // The lists stay as they were; the next refresh asks again.
  }
}

export function clearUnnamed(): void {
  latestRequest += 1
  unnamed.set(EMPTY)
}

export interface FileTitle {
  imdbId: string
  season?: number
  episode?: number
}

export async function nameFile(id: string, title: FileTitle): Promise<void> {
  await change(id, 'match', title)
}

export async function ignoreFile(id: string): Promise<void> {
  await change(id, 'ignore')
}

export async function bringBack(id: string): Promise<void> {
  await change(id, 'unignore')
}

export function waitingOn(shelf: Shelf, files: AttentionItem[]): AttentionItem[] {
  return files.filter((file) => shelfOfFile(file) === shelf)
}

async function change(id: string, action: string, body?: unknown): Promise<void> {
  // Lists asked for before the change would bring the file back for a moment.
  latestRequest += 1
  await send('POST', `/attention/${id}/${action}`, body)
  const { waiting, ...rest } = unnamed.get()
  unnamed.set({ ...rest, waiting: waiting.filter((file) => file.id !== id) })
  await Promise.all([refreshUnnamed(), refreshCatalogue()])
}
