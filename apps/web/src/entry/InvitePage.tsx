import { useEffect, useState } from 'react'
import { ApiError, errorText, get, send } from '../api/client'
import type { InviteInfo } from '../api/types'
import { Button } from '../controls/buttons'
import { useSaving } from '../controls/Dialog'
import { EntryForm, EntryPage } from './EntryForm'
import { NewPassword, passwordProblem } from './NewPassword'

const USED_UP = 'It has expired or was already used. Ask the owner for a new one.'

/** Where an invite link leads: someone chooses the password of their account, and is signed in. */
export function InvitePage({ token }: { token: string }) {
  const { invite, problem, isUsedUp, retry } = useInvite(token)
  if (invite) return <ChoosePassword token={token} invite={invite} />
  if (isUsedUp) return <EntryPage title="This link can't be used" text={USED_UP} />
  if (!problem) return null
  return (
    <EntryPage title="The link couldn't be opened" text={problem} status="No connection">
      <div className="actions">
        <Button look="main" onClick={retry}>
          Try again
        </Button>
      </div>
    </EntryPage>
  )
}

function ChoosePassword({ token, invite }: { token: string; invite: InviteInfo }) {
  const [password, setPassword] = useState('')
  const [again, setAgain] = useState('')
  const { isBusy, problem, setProblem, run } = useSaving()

  const { serverName, name, hasPassword } = invite
  const deed = hasPassword ? 'resets the password for' : 'invites you as'
  const text = `${serverName} ${deed} ${name}. You sign in with this name and your password, here and in Halo.`

  const submit = () => {
    const wrong = passwordProblem(password, again)
    if (wrong) return setProblem(wrong)
    void run(async () => {
      await send('POST', `/invite/${token}`, { password })
      // Loaded afresh, since this browser may have been signed in as someone else.
      window.location.replace('/')
    })
  }
  return (
    <EntryPage title={hasPassword ? 'Choose a new password' : "You're invited"} text={text} isBusy={isBusy}>
      <EntryForm action="Set password" isBusy={isBusy} problem={problem} onSubmit={submit}>
        {/* Tells password managers whose password this is. */}
        <input type="text" autoComplete="username" value={name} readOnly hidden />
        <div className="pair">
          <NewPassword
            password={password}
            again={again}
            onPassword={setPassword}
            onAgain={setAgain}
            autoFocus
          />
        </div>
      </EntryForm>
    </EntryPage>
  )
}

function useInvite(token: string) {
  const [invite, setInvite] = useState<InviteInfo | null>(null)
  const [error, setError] = useState<unknown>(null)
  const [attempt, setAttempt] = useState(0)

  useEffect(() => {
    let isCurrent = true
    get<InviteInfo>(`/invite/${token}`).then(
      (answer) => isCurrent && setInvite(answer),
      (reason) => isCurrent && setError(reason),
    )
    return () => {
      isCurrent = false
    }
  }, [token, attempt])

  const retry = () => {
    setError(null)
    setAttempt(attempt + 1)
  }
  return {
    invite,
    problem: error ? errorText(error) : null,
    isUsedUp: error instanceof ApiError && error.status === 404,
    retry,
  }
}
