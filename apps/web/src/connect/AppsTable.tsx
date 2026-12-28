import { useState } from 'react'
import { send } from '../api/client'
import type { AccessKey } from '../api/types'
import { IconButton } from '../controls/buttons'
import { Confirm } from '../controls/Dialog'
import { TrashIcon } from '../controls/icons'
import { BoxTable } from '../controls/panels'
import { APP_NAMES, keyHint } from '../library/apps'
import { when } from '../library/dates'
import { useIsAway } from '../state/session'

interface AppsTableProps {
  apps: AccessKey[]
  /** Whether they belong to several people. */
  showsPerson?: boolean
  /** The address of the list, which each app is removed from. */
  path: '/keys' | '/me/keys'
  onChanged: () => void
}

/** Everything connected with a key or a sign-in, and how to end that. */
export function AppsTable({ apps, showsPerson, path, onChanged }: AppsTableProps) {
  const [leaving, setLeaving] = useState<AccessKey | null>(null)
  const isAway = useIsAway()
  if (apps.length === 0) return <p className="box box-empty">No apps yet.</p>

  const person = showsPerson ? ['Person'] : []
  return (
    <>
      <BoxTable isTall columns={['Device', 'App', ...person, 'Added', 'Last used', '']}>
        {apps.map((app) => (
          <tr key={app.id}>
            <th scope="row">{app.label}</th>
            <td>
              {APP_NAMES[app.app]}
              <div className="hint">{keyHint(app.last4)}</div>
            </td>
            {showsPerson && <td>{app.user.name}</td>}
            <td>{when(app.createdAt)}</td>
            <td>{when(app.lastUsedAt)}</td>
            <td className="actions">
              <IconButton
                label={`Disconnect ${app.label}`}
                isDanger
                disabled={isAway}
                onClick={() => setLeaving(app)}
              >
                <TrashIcon />
              </IconButton>
            </td>
          </tr>
        ))}
      </BoxTable>
      {leaving && (
        <Confirm
          title={`Disconnect ${leaving.label}?`}
          text="It has to sign in again to use this server."
          action="Disconnect"
          onConfirm={async () => {
            await send('DELETE', `${path}/${leaving.id}`)
            onChanged()
          }}
          onClose={() => setLeaving(null)}
        />
      )}
    </>
  )
}
