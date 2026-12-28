import { useCallback, useEffect, useRef, useState } from 'react'
import { errorText, get } from '../api/client'
import { useRefreshes } from './catalogue'
import { useIsAway } from './session'

export interface Answer<T> {
  /** Null until it arrived. */
  data: T | null
  problem: string | null
  reload: () => Promise<void>
  /** Shows what a change was answered with. Requests still on their way are ignored then. */
  show: (data: T) => void
}

interface Options {
  /** For something that changes by itself while it is looked at. */
  everyMs?: number | null
}

/** What the server says at one address, asked for again along with the library. */
export function useAnswer<T>(path: string, { everyMs = null }: Options = {}): Answer<T> {
  const refresh = useRefreshes()
  const isAway = useIsAway()
  const latestRequest = useRef(0)
  const [data, setData] = useState<T | null>(null)
  const [problem, setProblem] = useState<string | null>(null)

  const show = useCallback((answer: T) => {
    latestRequest.current += 1
    setData(answer)
    setProblem(null)
  }, [])

  const reload = useCallback(async () => {
    const request = ++latestRequest.current
    try {
      const answer = await get<T>(path)
      if (request === latestRequest.current) show(answer)
    } catch (error) {
      if (request === latestRequest.current) setProblem(errorText(error))
    }
  }, [path, show])

  useEffect(() => {
    if (!isAway) void reload()
  }, [reload, refresh, isAway])

  // An answer that arrives after the page is gone is dropped.
  useEffect(() => () => void (latestRequest.current += 1), [])

  useEffect(() => {
    if (everyMs === null || isAway) return
    const asking = setInterval(() => {
      if (!document.hidden) void reload()
    }, everyMs)
    return () => clearInterval(asking)
  }, [everyMs, isAway, reload])

  return { data, problem, reload, show }
}
