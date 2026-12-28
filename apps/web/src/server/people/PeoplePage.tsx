import { useState } from 'react'
import { send } from '../../api/client'
import type { AccessKey, Library, User } from '../../api/types'
import { AppsTable } from '../../connect/AppsTable'
import { ConnectDialog, type MadeKey } from '../../connect/ConnectDialog'
import { Button } from '../../controls/buttons'
import { Confirm, Problem } from '../../controls/Dialog'
import { BoxTable, Section } from '../../controls/panels'
import { isToday } from '../../library/dates'
import { counted } from '../../library/words'
import { useLibraries } from '../../state/libraries'
import { useIsAway } from '../../state/session'
import { useSettings } from '../../state/settings'
import { type Answer, useAnswer } from '../../state/useAnswer'
import { InviteDialog } from './InviteDialog'
import { PersonDialog } from './PersonDialog'
import { PersonRow } from './PersonRow'
import { usePeople } from './usePeople'

/** With more libraries than this, a column for each would be too wide. */
const MOST_COLUMNS = 4

type Open = { kind: 'edit' | 'invite' | 'remove'; user: User } | { kind: 'new' } | null

export function PeoplePage() {
  const libraries = useLibraries().list ?? []
  const people = usePeople(libraries)
  const apps = useAnswer<AccessKey[]>('/keys')
  return (
    <>
      <People people={people} libraries={libraries} onRemoved={() => void apps.reload()} />
      <Apps users={people.users ?? []} apps={apps} />
    </>
  )
}

interface PeopleProps {
  people: ReturnType<typeof usePeople>
  libraries: Library[]
  onRemoved: () => void
}

function People({ people, libraries, onRemoved }: PeopleProps) {
  const [open, setOpen] = useState<Open>(null)
  const isAway = useIsAway()
  const { users, problem, reload, setAccess } = people
  const hasColumns = libraries.length <= MOST_COLUMNS
  const access = hasColumns ? libraries.map((library) => library.name) : ['Sees']
  return (
    <Section
      isPage
      title="People"
      tally={users && tallyOf(users)}
      actions={
        <Button look="main" onClick={() => setOpen({ kind: 'new' })} disabled={isAway}>
          Invite someone
        </Button>
      }
    >
      <Problem text={problem} />
      {users && (
        <BoxTable isTall columns={['Name', ...access, 'Last here', '']}>
          {users.map((user) => (
            <PersonRow
              key={user.id}
              user={user}
              libraries={libraries}
              hasColumns={hasColumns}
              isLocked={isAway}
              onAccess={(library, isOn) => setAccess(user, library, isOn)}
              onOpen={(kind) => setOpen({ kind, user })}
            />
          ))}
        </BoxTable>
      )}
      <OpenDialog
        open={open}
        libraries={libraries}
        onChanged={reload}
        onRemoved={onRemoved}
        onClose={() => setOpen(null)}
      />
    </Section>
  )
}

interface OpenDialogProps {
  open: Open
  libraries: Library[]
  onChanged: () => Promise<void>
  onRemoved: () => void
  onClose: () => void
}

function OpenDialog({ open, libraries, onChanged, onRemoved, onClose }: OpenDialogProps) {
  const shared = { onChanged, onClose }
  switch (open?.kind) {
    case undefined:
      return null
    case 'new':
      return <InviteDialog user={null} libraries={libraries} {...shared} />
    case 'invite':
      return <InviteDialog user={open.user} libraries={libraries} {...shared} />
    case 'edit':
      return <PersonDialog user={open.user} libraries={libraries} {...shared} />
    case 'remove':
      return (
        <Confirm
          title={`Remove ${open.user.name}?`}
          text={`${open.user.name}'s apps are signed out straight away.`}
          action="Remove person"
          onConfirm={async () => {
            await send('DELETE', `/users/${open.user.id}`)
            onRemoved()
            await onChanged()
          }}
          onClose={onClose}
        />
      )
  }
}

function Apps({ users, apps }: { users: User[]; apps: Answer<AccessKey[]> }) {
  const [isConnecting, setIsConnecting] = useState(false)
  const { settings } = useSettings()
  const isAway = useIsAway()
  const { data, problem, reload } = apps

  const makeKey = async ({ person, app, label }: { person: { id: string }; app: string; label: string }) => {
    const made = await send<MadeKey>('POST', '/keys', { userId: person.id, app, label })
    void reload()
    return made
  }
  return (
    <Section
      title="Connected apps"
      actions={
        <Button onClick={() => setIsConnecting(true)} disabled={isAway || users.length === 0}>
          Connect an app
        </Button>
      }
    >
      <Problem text={data ? null : problem} />
      {data && <AppsTable apps={data} showsPerson path="/keys" onChanged={() => void reload()} />}
      {isConnecting && (
        <ConnectDialog
          people={users}
          outside={settings?.outsideUrl ?? ''}
          makeKey={makeKey}
          onClose={() => setIsConnecting(false)}
        />
      )}
    </Section>
  )
}

/** `4 people, 2 here today`. */
function tallyOf(users: User[]): string {
  const today = users.filter((user) => isToday(user.lastActiveAt)).length
  return `${counted(users.length, 'person', 'people')}, ${today} here today`
}
