import { useState } from 'react'
import type { OutsideCheckResult, OutsideView } from '../../api/types'
import { Button } from '../../controls/buttons'
import { CopyField } from '../../controls/CopyButton'
import { Confirm, useSaving } from '../../controls/Dialog'
import { Setting } from '../../controls/panels'
import { APP_NAMES, appAddress } from '../../library/apps'
import { TunnelState } from './TunnelState'
import type { Outside } from './useOutside'

interface WorkingAddressProps {
  view: OutsideView
  outside: Outside
  isLocked: boolean
  onChange: () => void
}

/** The address apps are given, once it was found to lead here. */
export function WorkingAddress({ view, outside, isLocked, onChange }: WorkingAddressProps) {
  const [isForgetting, setIsForgetting] = useState(false)
  const checking = useCheck(view.outsideUrl, outside)
  const { outsideUrl, mode, tunnel } = view
  return (
    <div className="box settings">
      <Setting label="Address">
        <CopyField label="Address" text={outsideUrl} />
      </Setting>
      <Setting label={`For ${APP_NAMES.halo}`}>
        <CopyField label={`For ${APP_NAMES.halo}`} text={appAddress('halo', outsideUrl)} />
      </Setting>
      <Setting label={`For ${APP_NAMES.lmp}`}>
        <CopyField label={`For ${APP_NAMES.lmp}`} text={appAddress('lmp', outsideUrl)} />
      </Setting>
      {mode === 'tunnel' && (
        <Setting label="Tunnel" problem={tunnel.error}>
          <TunnelState tunnel={tunnel} />
        </Setting>
      )}
      <Setting label={checking.state} problem={checking.problem}>
        <Button onClick={checking.check} disabled={isLocked || checking.isBusy}>
          {checking.isBusy ? 'Checking…' : 'Check again'}
        </Button>
        <Button onClick={onChange} disabled={isLocked}>
          Change
        </Button>
        <Button look="danger" onClick={() => setIsForgetting(true)} disabled={isLocked}>
          Forget
        </Button>
      </Setting>
      {isForgetting && (
        <Confirm
          title="Forget this address?"
          text={`Apps stop being given ${outsideUrl} until you check an address again. The rest of the setup is kept.`}
          action="Forget address"
          onConfirm={outside.forgetAddress}
          onClose={() => setIsForgetting(false)}
        />
      )}
    </div>
  )
}

function useCheck(address: string, outside: Outside) {
  const { isBusy, problem, run } = useSaving()
  const [result, setResult] = useState<OutsideCheckResult | null>(null)
  const check = () => {
    setResult(null)
    void run(async () => setResult(await outside.check(address)))
  }
  return {
    isBusy,
    check,
    problem: problem ?? (result && !result.ok ? result.message : null),
    state: result?.ok ? 'Reached the server from outside' : 'Apps use this address',
  }
}
