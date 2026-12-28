import { goBack, usePlace } from './router'

/** The way back: to the page this one was opened from, or to its parent. */
export function useBack(parent: string, parentName: string): { to: string; go: () => void } {
  const { depth, from } = usePlace()
  return { to: (depth > 0 && from) || parentName, go: () => goBack(parent) }
}
