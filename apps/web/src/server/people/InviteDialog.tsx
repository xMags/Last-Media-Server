import { useRef, useState } from 'react'
import { send } from '../../api/client'
import type { Library, User } from '../../api/types'
import { LabelledCopy } from '../../connect/ConnectDialog'
import { Button } from '../../controls/buttons'
import { Dialog, Problem, useSaving } from '../../controls/Dialog'
import { Field } from '../../controls/fields'
import { upcomingDay } from '../../library/dates'
import { LONGEST_NAME } from '../../library/limits'
import type { Access } from '../../library/people'
import { useSettings } from '../../state/settings'
import { AccessFields } from './AccessFields'

interface InviteDialogProps {
  /** Null for someone new. */
  user: User | null
  libraries: Library[]
  onChanged: () => Promise<void>
  onClose: () => void
}

interface Invite {
  token: string
  expiresAt: string
}

/** Makes a link through which someone chooses their password, and shows it once. */
export function InviteDialog({ user, libraries, onChanged, onClose }: InviteDialogProps) {
  const [name, setName] = useState('')
  const [access, setAccess] = useState<Access>({ allLibraries: true, libraryIds: [] })
  const [invite, setInvite] = useState<Invite | null>(null)
  const { isBusy, problem, setProblem, run } = useSaving()
  // Someone added just now stays, so trying again after a failure doesn't add them twice.
  const added = useRef<User | null>(null)

  const create = () => {
    if (!user && !name.trim()) return setProblem('Enter their name.')
    void run(async () => {
      const { allLibraries, libraryIds } = access
      const seen = { allLibraries, libraryIds: allLibraries ? [] : libraryIds }
      added.current ??= user ?? (await send<User>('POST', '/users', { name: name.trim(), ...seen }))
      setInvite(await send<Invite>('POST', `/users/${added.current.id}/invite`))
    }).finally(() => void onChanged())
  }
  const cancelLink = () =>
    void run(async () => {
      await send('DELETE', `/users/${user!.id}/invite`)
      await onChanged()
    }, onClose)

  if (invite) return <InviteLink invite={invite} name={user?.name ?? name.trim()} onClose={onClose} />
  return (
    <Dialog
      title={titleFor(user)}
      onClose={onClose}
      isBusy={isBusy}
      onSubmit={create}
      actions={
        <>
          {user?.inviteExpiresAt && (
            <Button look="danger" onClick={cancelLink} disabled={isBusy}>
              Cancel the earlier link
            </Button>
          )}
          <Button onClick={onClose} disabled={isBusy}>
            Cancel
          </Button>
          <Button look="main" type="submit" disabled={isBusy}>
            Create link
          </Button>
        </>
      }
    >
      <p>{explanationFor(user)}</p>
      {!user && (
        <>
          <Field
            label="Their name"
            maxLength={LONGEST_NAME}
            autoFocus
            disabled={added.current !== null}
            value={name}
            onChange={(event) => setName(event.target.value)}
          />
          <AccessFields access={access} libraries={libraries} onChange={setAccess} />
        </>
      )}
      <Problem text={problem} />
    </Dialog>
  )
}

function InviteLink({ invite, name, onClose }: { invite: Invite; name: string; onClose: () => void }) {
  const outside = useSettings().settings?.outsideUrl
  const linkAt = (server: string) => `${server.replace(/\/+$/, '')}/invite/${invite.token}`
  const here = linkAt(window.location.origin)
  return (
    <Dialog
      title={`Link for ${name}`}
      onClose={onClose}
      onSubmit={onClose}
      actions={
        <Button look="main" type="submit">
          Done
        </Button>
      }
    >
      <p>It works once, until {upcomingDay(invite.expiresAt)}, and is shown only now.</p>
      {outside ? (
        <>
          <LabelledCopy label="Link" text={linkAt(outside)} />
          {linkAt(outside) !== here && <LabelledCopy label="On your home network" text={here} />}
        </>
      ) : (
        <LabelledCopy label="Link" text={here} hint="It opens only on your home network." />
      )}
    </Dialog>
  )
}

function titleFor(user: User | null): string {
  if (!user) return 'Invite someone'
  return user.passwordSet ? `Reset the password of ${user.name}` : `Invite ${user.name}`
}

function explanationFor(user: User | null): string {
  if (user?.passwordSet) {
    return 'They choose a new password through a link. Their current password works until then.'
  }
  const text = 'They open the link once and choose their own password.'
  return user?.inviteExpiresAt ? `${text} A new link cancels the one you made before.` : text
}
