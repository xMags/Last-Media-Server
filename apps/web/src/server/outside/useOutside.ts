import { send } from '../../api/client'
import type { OutsideCheckResult, OutsideMode, OutsideView } from '../../api/types'
import { refreshSettings } from '../../state/settings'
import { useAnswer } from '../../state/useAnswer'

/** The tunnel connects by itself, so its page looks often. */
const TUNNEL_MS = 3000

export interface Outside {
  view: OutsideView | null
  problem: string | null
  setMode: (mode: OutsideMode) => Promise<OutsideView>
  saveToken: (token: string) => Promise<void>
  removeToken: () => Promise<void>
  /** Has the server call itself at an address, and keeps the address when that works. */
  check: (address: string) => Promise<OutsideCheckResult>
  forgetAddress: () => Promise<void>
}

/** How the server is reached from outside. */
export function useOutside(): Outside {
  const { data: view, problem, show } = useAnswer<OutsideView>('/outside', { everyMs: TUNNEL_MS })

  /** Everything here answers with the new state, and may change the address in the settings. */
  const keep = (next: OutsideView) => {
    show(next)
    void refreshSettings()
    return next
  }
  return {
    view,
    problem: view ? null : problem,
    setMode: async (mode) => keep(await send<OutsideView>('PUT', '/outside/mode', { mode })),
    saveToken: async (token) => {
      keep(await send<OutsideView>('PUT', '/outside/tunnel', { token }))
    },
    removeToken: async () => {
      keep(await send<OutsideView>('DELETE', '/outside/tunnel'))
    },
    check: async (address) => {
      const path = '/outside/check'
      const answer = await send<{ result: OutsideCheckResult; view: OutsideView }>('POST', path, { address })
      keep(answer.view)
      return answer.result
    },
    forgetAddress: async () => {
      keep(await send<OutsideView>('DELETE', '/outside/address'))
    },
  }
}
