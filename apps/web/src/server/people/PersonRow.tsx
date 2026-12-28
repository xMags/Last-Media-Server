import type { Library, User } from '../../api/types'
import { IconButton, TextLink } from '../../controls/buttons'
import { Checkbox } from '../../controls/fields'
import { EditIcon, KeyIcon, TrashIcon } from '../../controls/icons'
import { when } from '../../library/dates'
import { accessLine, canSee, signInState } from '../../library/people'

interface PersonRowProps {
  user: User
  libraries: Library[]
  /** Whether each library has a column, or there is one for all of them. */
  hasColumns: boolean
  isLocked: boolean
  onAccess: (library: Library, isOn: boolean) => void
  onOpen: (dialog: 'edit' | 'invite' | 'remove') => void
}

export function PersonRow({ user, libraries, hasColumns, isLocked, onAccess, onOpen }: PersonRowProps) {
  const { name } = user
  const isOwner = user.role === 'owner'
  const state = signInState(user)
  return (
    <tr>
      <th scope="row">
        {name}
        {state && <span className="aside">{state}</span>}
      </th>
      {hasColumns &&
        libraries.map((library) => (
          <td key={library.id} className="narrow">
            <Checkbox
              label={`${name} sees ${library.name}`}
              isOn={canSee(user, library.id)}
              disabled={isOwner || isLocked}
              onChange={(isOn) => onAccess(library, isOn)}
            />
          </td>
        ))}
      {!hasColumns && (
        <td>
          <TextLink disabled={isOwner || isLocked} onClick={() => onOpen('edit')}>
            {accessLine(user, libraries)}
          </TextLink>
        </td>
      )}
      <td>{when(user.lastActiveAt)}</td>
      <td className="actions">
        {!isOwner && (
          <IconButton label={linkLabel(user)} disabled={isLocked} onClick={() => onOpen('invite')}>
            <KeyIcon />
          </IconButton>
        )}
        <IconButton label={`Edit ${name}`} disabled={isLocked} onClick={() => onOpen('edit')}>
          <EditIcon />
        </IconButton>
        {!isOwner && (
          <IconButton label={`Remove ${name}`} isDanger disabled={isLocked} onClick={() => onOpen('remove')}>
            <TrashIcon />
          </IconButton>
        )}
      </td>
    </tr>
  )
}

function linkLabel({ name, passwordSet, inviteExpiresAt }: User): string {
  if (passwordSet) return `Reset the password of ${name}`
  return inviteExpiresAt ? `New invite link for ${name}` : `Invite ${name}`
}
