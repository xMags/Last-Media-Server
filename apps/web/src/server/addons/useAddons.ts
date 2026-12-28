import { useState } from 'react'
import { errorText, send } from '../../api/client'
import type { LinkedService } from '../../api/types'
import { useAnswer } from '../../state/useAnswer'

const NOTHING: ReadonlySet<string> = new Set()

/** The add-ons in the owner's order, and what can be changed about them in the list. */
export function useAddons() {
  const { data, problem, reload, show } = useAnswer<LinkedService[]>('/links')
  const [refusal, setRefusal] = useState<string | null>(null)
  /** Their switches wait for the server, so two changes of one can't cross. */
  const [saving, setSaving] = useState(NOTHING)

  const change = async (request: Promise<unknown>) => {
    setRefusal(null)
    try {
      await request
    } catch (error) {
      setRefusal(errorText(error))
    }
    await reload()
  }

  const turn = async ({ id }: LinkedService, enabled: boolean) => {
    setSaving((others) => new Set([...others, id]))
    await change(send('PATCH', `/links/${id}`, { enabled }))
    setSaving((others) => new Set([...others].filter((other) => other !== id)))
  }

  const order = (ids: string[]) => {
    if (!data) return
    // Shown at once. The server's answer confirms it, or puts it back.
    const moved = ids.flatMap((id) => data.find((addon) => addon.id === id) ?? [])
    show([...data.filter((addon) => !ids.includes(addon.id)), ...moved])
    void change(send('PUT', '/links/order', { ids }))
  }
  return { addons: data, problem: refusal ?? (data ? null : problem), saving, turn, order, reload }
}
