import { useCallback, useEffect, useState } from 'react'
import { errorText, get } from '../api/client'
import { channelOf } from './answerChannel'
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

/**
 * What the server says at one address, asked for again along with the library. Every place that
 * shows the same address changes together.
 */
export function useAnswer<T>(path: string, { everyMs = null }: Options = {}): Answer<T> {
  const refresh = useRefreshes()
  const isAway = useIsAway()
  const channel = channelOf(path)
  const [data, setData] = useState<T | null>(null)
  const [problem, setProblem] = useState<string | null>(null)

  useEffect(
    () =>
      channel.listen((news) => {
        // Every use of an address names the same type for it.
        if ('data' in news) setData(news.data as T)
        setProblem('problem' in news ? news.problem : null)
      }),
    [channel],
  )

  const show = useCallback((answer: T) => channel.answer(channel.begin(), { data: answer }), [channel])

  const reload = useCallback(async () => {
    const request = channel.begin()
    try {
      channel.answer(request, { data: await get<T>(path) })
    } catch (error) {
      channel.answer(request, { problem: errorText(error) })
    }
  }, [channel, path])

  useEffect(() => {
    if (!isAway) void reload()
  }, [reload, refresh, isAway])

  useEffect(() => {
    if (everyMs === null || isAway) return
    const asking = setInterval(() => {
      if (!document.hidden) void reload()
    }, everyMs)
    return () => clearInterval(asking)
  }, [everyMs, isAway, reload])

  return { data, problem, reload, show }
}
