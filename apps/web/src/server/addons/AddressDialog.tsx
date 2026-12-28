import { useState } from 'react'
import { send } from '../../api/client'
import type { LinkedService } from '../../api/types'
import { Button } from '../../controls/buttons'
import { Dialog, Problem, useSaving } from '../../controls/Dialog'
import { Field } from '../../controls/fields'
import { takesKey } from '../../library/addons'
import { LONGEST_ADDRESS, LONGEST_KEY } from '../../library/limits'

interface AddressDialogProps {
  addon: LinkedService
  onChanged: () => Promise<void>
  onClose: () => void
}

/** Gives an add-on another address, or a music service another key. The server checks it first. */
export function AddressDialog({ addon, onChanged, onClose }: AddressDialogProps) {
  const [url, setUrl] = useState('')
  const [token, setToken] = useState('')
  const { isBusy, problem, setProblem, run } = useSaving()
  const hasKey = takesKey(addon)

  const save = () => {
    const address = url.trim()
    const key = hasKey ? token.trim() : ''
    if (!address && !key) return setProblem(hasKey ? 'Enter an address or a key.' : 'Enter an address.')
    void run(async () => {
      await send('PATCH', `/links/${addon.id}`, {
        ...(address && { url: address }),
        ...(key && { token: key }),
      })
      await onChanged()
    }, onClose)
  }
  return (
    <Dialog
      title={hasKey ? 'Change address or key' : 'Change address'}
      onClose={onClose}
      isBusy={isBusy}
      onSubmit={save}
      actions={
        <>
          <Button onClick={onClose} disabled={isBusy}>
            Cancel
          </Button>
          <Button look="main" type="submit" disabled={isBusy}>
            {isBusy ? 'Checking…' : 'Save'}
          </Button>
        </>
      }
    >
      <p>
        {hasKey
          ? 'What you leave empty stays as it is.'
          : 'Paste the link the add-on gave you after you changed its settings.'}
      </p>
      <Field
        label="New address"
        placeholder="https://"
        inputMode="url"
        maxLength={LONGEST_ADDRESS}
        autoFocus
        value={url}
        onChange={(event) => setUrl(event.target.value)}
      />
      {hasKey && (
        <Field
          label="New key"
          type="password"
          autoComplete="off"
          maxLength={LONGEST_KEY}
          value={token}
          onChange={(event) => setToken(event.target.value)}
        />
      )}
      <Problem text={problem} />
    </Dialog>
  )
}
