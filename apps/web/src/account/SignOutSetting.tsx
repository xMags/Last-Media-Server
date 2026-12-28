import { Button } from '../controls/buttons'
import { useSaving } from '../controls/Dialog'
import { PersonIcon } from '../controls/icons'
import { Setting } from '../controls/panels'
import { signOut, useIsAway, useMe } from '../state/session'

export function SignOutSetting() {
  const { name } = useMe()
  const { isBusy, problem, run } = useSaving()
  const isAway = useIsAway()
  return (
    <Setting icon={<PersonIcon />} label="Signed in" hint={name} problem={problem}>
      <Button look="danger" onClick={() => void run(signOut)} disabled={isBusy || isAway}>
        Sign out
      </Button>
    </Setting>
  )
}
