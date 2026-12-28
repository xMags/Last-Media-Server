import { useState } from 'react'
import { send } from '../api/client'
import { Button } from '../controls/buttons'
import { Dialog, Problem, useSaving } from '../controls/Dialog'
import { Field } from '../controls/fields'
import { LockIcon } from '../controls/icons'
import { Setting } from '../controls/panels'
import { NewPassword, passwordProblem } from '../entry/NewPassword'
import { say } from '../state/message'
import { useIsAway } from '../state/session'

export function PasswordSetting() {
  const [isOpen, setIsOpen] = useState(false)
  const isAway = useIsAway()
  return (
    <Setting icon={<LockIcon />} label="Password">
      <Button onClick={() => setIsOpen(true)} disabled={isAway}>
        Change password
      </Button>
      {isOpen && <PasswordDialog onClose={() => setIsOpen(false)} />}
    </Setting>
  )
}

function PasswordDialog({ onClose }: { onClose: () => void }) {
  const [current, setCurrent] = useState('')
  const [next, setNext] = useState('')
  const [again, setAgain] = useState('')
  const { isBusy, problem, setProblem, run } = useSaving()

  const save = () => {
    if (!current) return setProblem('Enter your current password.')
    const wrong = passwordProblem(next, again)
    if (wrong) return setProblem(wrong)
    void run(
      () => send('POST', '/auth/password', { current, next }),
      () => {
        say('Password changed')
        onClose()
      },
    )
  }
  return (
    <Dialog
      title="Change password"
      onClose={onClose}
      isBusy={isBusy}
      onSubmit={save}
      actions={
        <>
          <Button onClick={onClose} disabled={isBusy}>
            Cancel
          </Button>
          <Button look="main" type="submit" disabled={isBusy}>
            Change password
          </Button>
        </>
      }
    >
      <p>Other browsers and apps signed in with your account are signed out.</p>
      <Field
        label="Current password"
        type="password"
        autoComplete="current-password"
        autoFocus
        value={current}
        onChange={(event) => setCurrent(event.target.value)}
      />
      <NewPassword password={next} again={again} onPassword={setNext} onAgain={setAgain} isChange />
      <Problem text={problem} />
    </Dialog>
  )
}
