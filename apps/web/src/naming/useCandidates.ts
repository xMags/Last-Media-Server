import { useEffect, useState } from 'react'
import { errorText, get } from '../api/client'
import type { MetaCandidate } from '../api/types'
import { type FileToName, titleSearch } from '../library/naming'

/** Searching waits for a pause in the typing. */
const PAUSE_MS = 400

export type Results =
  | { kind: 'searching' }
  /** An ID names one title, so there is nothing to choose from. */
  | { kind: 'id'; id: string }
  | { kind: 'found'; words: string; candidates: MetaCandidate[] }
  | { kind: 'failed'; problem: string }

/** What the file could be, going by what is typed. */
export function useCandidates(file: FileToName, typed: string) {
  const [answer, setAnswer] = useState<{ key: string; results: Results }>()
  const [attempt, setAttempt] = useState(0)
  const search = titleSearch(typed, file.firstSearch)
  const id = 'id' in search ? search.id : null
  const words = 'words' in search ? search.words : null
  const isTyped = typed.trim() !== ''

  useEffect(() => {
    if (words === null) return
    let isCurrent = true
    const show = (results: Results) => {
      if (isCurrent) setAnswer({ key: file.id, results })
    }
    const ask = () => {
      const query = new URLSearchParams({ type: file.kind, q: words })
      get<MetaCandidate[]>(`/metadata/search?${query}`).then(
        (candidates) => show({ kind: 'found', words, candidates }),
        (error) => show({ kind: 'failed', problem: errorText(error) }),
      )
    }
    const waiting = setTimeout(ask, isTyped ? PAUSE_MS : 0)
    return () => {
      isCurrent = false
      clearTimeout(waiting)
    }
  }, [file.id, file.kind, words, isTyped, attempt])

  // While typing, the older results stay until new ones arrive, but not for another file.
  const found: Results = answer?.key === file.id ? answer.results : { kind: 'searching' }
  const results: Results = id ? { kind: 'id', id } : found
  return { results, retry: () => setAttempt(attempt + 1) }
}
