import { useState } from 'react'
import { replace } from '../app/router'
import { useSaving } from '../controls/Dialog'
import { Field } from '../controls/fields'
import { LONGEST_NAME } from '../library/limits'
import { setUp } from '../state/session'
import { EntryForm, EntryPage } from './EntryForm'
import { NewPassword, passwordProblem } from './NewPassword'

const TEXT = 'This server is new. Choose the name and password you will sign in with.'

/** The first visit to a new server, which makes this person its owner. */
export function SetUpPage() {
  const [code, setCode] = useState('')
  const [name, setName] = useState('')
  const [password, setPassword] = useState('')
  const [again, setAgain] = useState('')
  const { isBusy, problem, setProblem, run } = useSaving()

  const submit = () => {
    if (!code.trim() || !name.trim() || !password) return setProblem('Fill in all the fields.')
    const wrong = passwordProblem(password, again)
    if (wrong) return setProblem(wrong)
    void run(async () => {
      await setUp(code.trim(), name.trim(), password)
      replace('/server/libraries')
    })
  }
  return (
    <EntryPage title="Set up your server" isTitleUnseen text={TEXT} status="Not set up" isBusy={isBusy}>
      <EntryForm action="Set up" isBusy={isBusy} problem={problem} onSubmit={submit}>
        <Field
          label="Setup code from the server's log"
          placeholder="XXXX-XXXX"
          autoFocus
          value={code}
          onChange={(event) => setCode(event.target.value)}
        />
        <Field
          label="Your name"
          autoComplete="username"
          maxLength={LONGEST_NAME}
          value={name}
          onChange={(event) => setName(event.target.value)}
        />
        <div className="pair">
          <NewPassword password={password} again={again} onPassword={setPassword} onAgain={setAgain} />
        </div>
      </EntryForm>
    </EntryPage>
  )
}
