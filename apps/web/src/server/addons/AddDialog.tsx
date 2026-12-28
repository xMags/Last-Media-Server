import { useState } from 'react'
import { send } from '../../api/client'
import { Button } from '../../controls/buttons'
import { Dialog, Problem, useSaving } from '../../controls/Dialog'
import { Field } from '../../controls/fields'
import { LONGEST_ADDRESS, LONGEST_KEY } from '../../library/limits'

export function AddDialog({ onAdded, onClose }: { onAdded: () => Promise<void>; onClose: () => void }) {
  const [url, setUrl] = useState('')
  const [token, setToken] = useState('')
  const { isBusy, problem, setProblem, run } = useSaving()

  const add = () => {
    if (!url.trim()) return setProblem('Enter an address.')
    const key = token.trim()
    void run(async () => {
      await send('POST', '/links', { url: url.trim(), ...(key && { token: key }) })
      await onAdded()
    }, onClose)
  }
  return (
    <Dialog
      title="Add an add-on"
      onClose={onClose}
      isBusy={isBusy}
      onSubmit={add}
      actions={
        <>
          <Button onClick={onClose} disabled={isBusy}>
            Cancel
          </Button>
          <Button look="main" type="submit" disabled={isBusy}>
            {isBusy ? 'Checking…' : 'Add'}
          </Button>
        </>
      }
    >
      <p>Paste the address the add-on gives you.</p>
      <Field
        label="Address"
        placeholder="https://"
        inputMode="url"
        maxLength={LONGEST_ADDRESS}
        autoFocus
        value={url}
        onChange={(event) => setUrl(event.target.value)}
      />
      <Field
        label="Key"
        hint="Only for a music service that gave you one."
        type="password"
        autoComplete="off"
        maxLength={LONGEST_KEY}
        value={token}
        onChange={(event) => setToken(event.target.value)}
      />
      <Problem text={problem} />
    </Dialog>
  )
}
