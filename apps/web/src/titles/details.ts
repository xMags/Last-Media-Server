import { useEffect, useState } from 'react'
import { errorText, get } from '../api/client'
import { useRefreshes } from '../state/catalogue'

interface Known {
  page: unknown
  /** Counted as in the catalogue, to know whether it is still up to date. */
  refresh: number
}

/** Pages seen before, so that going back shows them at once. */
const known = new Map<string, Known>()
const loading = new Map<string, Promise<unknown>>()

export interface Details<T> {
  page: T | null
  problem: string | null
}

/** The details of a title, asked for again whenever the library may have changed. */
export function useDetails<T>(path: string): Details<T> {
  const refresh = useRefreshes()
  const [answer, setAnswer] = useState<{ path: string; problem: string | null }>()

  useEffect(() => {
    if (known.get(path)?.refresh === refresh) return
    let isCurrent = true
    const show = (problem: string | null) => {
      if (isCurrent) setAnswer({ path, problem })
    }
    load(path, refresh).then(
      () => show(null),
      (error) => show(errorText(error)),
    )
    return () => {
      isCurrent = false
    }
  }, [path, refresh])

  const page = (known.get(path)?.page as T | undefined) ?? null
  // A page that is already shown stays when asking again fails.
  return { page, problem: page || answer?.path !== path ? null : answer.problem }
}

/** Fetches a page that is about to be opened. */
export async function prepareDetails(path: string, refresh: number): Promise<void> {
  try {
    await load(path, refresh)
  } catch {
    // The page itself asks again and says what is wrong.
  }
}

export function clearDetails(): void {
  known.clear()
  loading.clear()
}

async function load(path: string, refresh: number): Promise<void> {
  const request = loading.get(path) ?? get<unknown>(path)
  loading.set(path, request)
  try {
    const page = await request
    // Signing out empties both lists, also for what is still on its way.
    if (loading.get(path) === request) known.set(path, { page, refresh })
  } finally {
    if (loading.get(path) === request) loading.delete(path)
  }
}
