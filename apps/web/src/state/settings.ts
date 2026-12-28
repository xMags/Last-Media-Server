import { errorText, get, send } from '../api/client'
import type { Settings } from '../api/types'
import { Store, useStore } from './store'

/** The server's settings, which only the owner sees. */
export interface KnownSettings {
  /** Null until they arrived. */
  settings: Settings | null
  problem: string | null
}

/** What can be changed here. The rest has routes of its own. */
export type SettingsChange = Partial<
  Pick<Settings, 'serverName' | 'watchFolders' | 'rescanHours' | 'musicCountry' | 'behindProxy'>
>

const EMPTY: KnownSettings = { settings: null, problem: null }
const known = new Store(EMPTY)
let latestRequest = 0

export const useSettings = () => useStore(known)

export async function refreshSettings(): Promise<void> {
  const request = ++latestRequest
  try {
    const settings = await get<Settings>('/settings')
    if (request === latestRequest) known.set({ settings, problem: null })
  } catch (error) {
    if (request === latestRequest) known.set({ ...known.get(), problem: errorText(error) })
  }
}

export async function changeSettings(change: SettingsChange): Promise<void> {
  await keep(send<Settings>('PATCH', '/settings', change))
}

export async function saveTmdbKey(key: string): Promise<void> {
  await keep(send<Settings>('PUT', '/settings/tmdb-key', { key }))
}

export async function removeTmdbKey(): Promise<void> {
  await keep(send<Settings>('DELETE', '/settings/tmdb-key'))
}

export function clearSettings(): void {
  latestRequest += 1
  known.set(EMPTY)
}

/** Settings asked for before the change must not undo it on the page. */
async function keep(answer: Promise<Settings>): Promise<void> {
  const settings = await answer
  latestRequest += 1
  known.set({ settings, problem: null })
}
