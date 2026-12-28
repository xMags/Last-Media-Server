import { Store, useStore } from './store'

const SHOWN_MS = 3000

/** One short message at the bottom of the page. A new one replaces it. */
const message = new Store<string | null>(null)
let hiding: ReturnType<typeof setTimeout> | undefined

export const useMessage = () => useStore(message)

export function say(text: string): void {
  clearTimeout(hiding)
  message.set(text)
  hiding = setTimeout(() => message.set(null), SHOWN_MS)
}
