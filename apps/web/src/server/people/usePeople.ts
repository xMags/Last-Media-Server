import { useRef, useState } from 'react'
import { errorText, send } from '../../api/client'
import type { Library, User } from '../../api/types'
import { accessAfter } from '../../library/people'
import { useAnswer } from '../../state/useAnswer'

/** Everyone on the server, and what each of them sees. */
export function usePeople(libraries: Library[]) {
  const { data: users, problem, reload, show } = useAnswer<User[]>('/users')
  const [refusal, setRefusal] = useState<string | null>(null)
  const waiting = useRef(0)
  const lastChange = useRef(Promise.resolve())

  const save = async (id: string, access: object) => {
    try {
      await send('PATCH', `/users/${id}`, access)
    } catch (error) {
      setRefusal(errorText(error))
    }
    waiting.current -= 1
    // What was ticked meanwhile isn't in the server's answer yet.
    if (waiting.current === 0) await reload()
  }

  /** Shown at once, and saved after the changes made before it, so quick clicks can't cross. */
  const setAccess = (user: User, library: Library, isOn: boolean) => {
    const access = accessAfter(user, libraries, library.id, isOn)
    show((users ?? []).map((other) => (other.id === user.id ? { ...other, ...access } : other)))
    setRefusal(null)
    waiting.current += 1
    lastChange.current = lastChange.current.then(() => save(user.id, access))
  }
  return { users, problem: refusal ?? (users ? null : problem), reload, setAccess }
}
