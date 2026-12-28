import { useState } from 'react'
import { useSaving } from '../controls/Dialog'
import { Field } from '../controls/fields'
import { lastName, signIn } from '../state/session'
import { EntryForm, EntryPage } from './EntryForm'

/** `hasEnded` is for someone who was signed in until just now. */
export function SignInPage({ hasEnded }: { hasEnded: boolean }) {
  const [name, setName] = useState(lastName)
  const [password, setPassword] = useState('')
  const { isBusy, problem, setProblem, run } = useSaving()
  const [startsAtPassword] = useState(name !== '')

  const submit = () => {
    if (!name.trim() || !password) return setProblem('Enter your name and password.')
    void run(() => signIn(name.trim(), password))
  }
  return (
    <EntryPage
      title={hasEnded ? 'You were signed out' : 'Sign in'}
      isTitleUnseen={!hasEnded}
      text={hasEnded ? 'Sign in again to go on.' : 'Films, shows and music from your own server.'}
      isBusy={isBusy}
    >
      <EntryForm action="Sign in" isBusy={isBusy} problem={problem} onSubmit={submit}>
        <Field
          label="Name"
          autoComplete="username"
          autoFocus={!startsAtPassword}
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <Field
          label="Password"
          type="password"
          autoComplete="current-password"
          autoFocus={startsAtPassword}
          value={password}
          onChange={(event) => setPassword(event.target.value)}
        />
      </EntryForm>
    </EntryPage>
  )
}
