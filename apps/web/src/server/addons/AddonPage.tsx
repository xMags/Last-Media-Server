import { useState } from 'react'
import { send } from '../../api/client'
import type { LinkedService, LinkedServiceDetail } from '../../api/types'
import { usePage } from '../../app/page'
import { goBack } from '../../app/router'
import { useBack } from '../../app/useBack'
import { BackLink, Button } from '../../controls/buttons'
import { Confirm, Problem, useSaving } from '../../controls/Dialog'
import { statusOf } from '../../library/addons'
import { pathOf } from '../../library/routes'
import { joined } from '../../library/words'
import { useIsAway } from '../../state/session'
import { type Answer, useAnswer } from '../../state/useAnswer'
import { AddonAbout } from './AddonAbout'
import { AddonLogo } from './AddonLogo'
import { AddonSettings } from './AddonSettings'

const LIST = pathOf({ page: 'server', section: 'addons' })

export function AddonPage({ id }: { id: string }) {
  const answer = useAnswer<LinkedServiceDetail>(`/links/${id}`)
  const back = useBack(LIST, 'Add-ons')
  const { data: addon, problem } = answer
  usePage(addon?.name ?? 'Add-on')
  return (
    <>
      <BackLink to={back.to} onClick={back.go} />
      {addon ? <Addon addon={addon} answer={answer} /> : <Problem text={problem} />}
    </>
  )
}

function Addon({ addon, answer }: { addon: LinkedServiceDetail; answer: Answer<LinkedServiceDetail> }) {
  const { isBusy, problem, run } = useSaving()
  const [isRemoving, setIsRemoving] = useState(false)
  const isLocked = useIsAway() || isBusy

  const change = async (changes: object) => {
    await send('PATCH', `/links/${addon.id}`, changes)
    await answer.reload()
  }
  const check = () =>
    void run(async () => {
      await send('POST', `/links/${addon.id}/test`)
      await answer.reload()
    })
  return (
    <>
      <header className="addon-heading">
        <AddonLogo addon={addon} size={56} />
        <div>
          <h1>{addon.name}</h1>
          <p className={addon.status === 'error' ? 'problem' : 'quiet'}>{headingLine(addon)}</p>
        </div>
      </header>
      <Problem text={problem} />
      <AddonSettings
        addon={addon}
        isLocked={isLocked}
        onTurn={(changes) => void run(() => change(changes))}
        onSave={change}
        onChanged={answer.reload}
      />
      <AddonAbout
        addon={addon}
        actions={
          <Button onClick={check} disabled={isLocked}>
            Check now
          </Button>
        }
      />
      <div className="addon-remove">
        <Button look="danger" onClick={() => setIsRemoving(true)} disabled={isLocked}>
          Remove add-on
        </Button>
      </div>
      {isRemoving && (
        <Confirm
          title={`Remove ${addon.name}?`}
          text="Apps stop getting its results. You need its address to add it again."
          action="Remove add-on"
          onConfirm={async () => {
            await send('DELETE', `/links/${addon.id}`)
            goBack(LIST)
          }}
          onClose={() => setIsRemoving(false)}
        />
      )}
    </>
  )
}

function headingLine(addon: LinkedService): string {
  const kind = addon.kind === 'addon' ? 'Video add-on' : 'Music add-on'
  return joined([statusOf(addon), kind, addon.addon?.version && `Version ${addon.addon.version}`])
}
