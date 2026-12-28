import { useState } from 'react'
import { send } from '../../api/client'
import type { Library, User } from '../../api/types'
import { Button } from '../../controls/buttons'
import { Dialog, Problem, useSaving } from '../../controls/Dialog'
import { Field } from '../../controls/fields'
import { LONGEST_NAME } from '../../library/limits'
import type { Access } from '../../library/people'
import { AccessFields } from './AccessFields'

interface PersonDialogProps {
  user: User
  libraries: Library[]
  onChanged: () => Promise<void>
  onClose: () => void
}

/** Renames someone, and changes what they see. The owner always sees everything. */
export function PersonDialog({ user, libraries, onChanged, onClose }: PersonDialogProps) {
  const [name, setName] = useState(user.name)
  const [access, setAccess] = useState<Access>(user)
  const { isBusy, problem, setProblem, run } = useSaving()
  const isOwner = user.role === 'owner'

  const save = () => {
    if (!name.trim()) return setProblem('Enter a name.')
    const { allLibraries, libraryIds } = access
    const seen = { allLibraries, libraryIds: allLibraries ? [] : libraryIds }
    void run(async () => {
      await send('PATCH', `/users/${user.id}`, { name: name.trim(), ...(!isOwner && seen) })
      await onChanged()
    }, onClose)
  }
  return (
    <Dialog
      title={`Edit ${user.name}`}
      onClose={onClose}
      isBusy={isBusy}
      onSubmit={save}
      actions={
        <>
          <Button onClick={onClose} disabled={isBusy}>
            Cancel
          </Button>
          <Button look="main" type="submit" disabled={isBusy}>
            Save
          </Button>
        </>
      }
    >
      <Field
        label="Name"
        maxLength={LONGEST_NAME}
        value={name}
        onChange={(event) => setName(event.target.value)}
      />
      {!isOwner && <AccessFields access={access} libraries={libraries} onChange={setAccess} />}
      <Problem text={problem} />
    </Dialog>
  )
}
