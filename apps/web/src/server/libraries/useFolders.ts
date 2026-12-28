import { useEffect, useState } from 'react'
import { errorText, get } from '../../api/client'
import type { Browse } from '../../api/types'

interface Folders {
  /** The folder shown last, also while the next one is read. */
  browse: Browse | null
  isLoading: boolean
  problem: string | null
  /** Null for the place where picking starts. */
  open: (path: string | null) => void
}

/** Moves through the folders the server offers. */
export function useFolders(): Folders {
  // An object, so that opening the same folder again asks again.
  const [asked, setAsked] = useState<{ path: string | null }>({ path: null })
  const [browse, setBrowse] = useState<Browse | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [problem, setProblem] = useState<string | null>(null)

  useEffect(() => {
    let isCurrent = true
    setIsLoading(true)
    setProblem(null)
    get<Browse>(asked.path ? `/browse?path=${encodeURIComponent(asked.path)}` : '/browse')
      .then(
        (answer) => isCurrent && setBrowse(answer),
        (error) => isCurrent && setProblem(errorText(error)),
      )
      .finally(() => isCurrent && setIsLoading(false))
    return () => {
      isCurrent = false
    }
  }, [asked])

  return { browse, isLoading, problem, open: (path) => setAsked({ path }) }
}
