import { type FormEvent, useState } from 'react'
import type { Settings } from '../../api/types'
import { Button, OutsideLink } from '../../controls/buttons'
import { Confirm, useSaving } from '../../controls/Dialog'
import { KeyIcon } from '../../controls/icons'
import { Setting } from '../../controls/panels'
import { removeTmdbKey, saveTmdbKey } from '../../state/settings'

const KEY_PAGE = 'https://www.themoviedb.org/settings/api'
const REFUSED = 'TMDB no longer accepts the saved key.'

interface TmdbKeySettingProps {
  state: Settings['tmdbKey']
  isLocked: boolean
}

/** The key is never shown again, only whether it works. */
export function TmdbKeySetting({ state, isLocked }: TmdbKeySettingProps) {
  const [isReplacing, setIsReplacing] = useState(false)
  const [isRemoving, setIsRemoving] = useState(false)

  if (state !== 'none' && !isReplacing) {
    return (
      <Setting
        icon={<KeyIcon size={18} />}
        label="TMDB key"
        hint="Search by actor and director"
        problem={state === 'refused' ? REFUSED : null}
      >
        {state === 'working' && <span className="quiet">Working</span>}
        <Button onClick={() => setIsReplacing(true)} disabled={isLocked}>
          Replace
        </Button>
        <Button look="danger" onClick={() => setIsRemoving(true)} disabled={isLocked}>
          Remove
        </Button>
        {isRemoving && (
          <Confirm
            title="Remove the TMDB key?"
            text="Search by actor and director, and links to IMDb, stop working in Halo for everyone."
            action="Remove key"
            onConfirm={removeTmdbKey}
            onClose={() => setIsRemoving(false)}
          />
        )}
      </Setting>
    )
  }
  return (
    <KeyForm
      isLocked={isLocked}
      onSaved={() => setIsReplacing(false)}
      onCancel={isReplacing ? () => setIsReplacing(false) : null}
    />
  )
}

interface KeyFormProps {
  isLocked: boolean
  onSaved: () => void
  /** Null when there is no key to keep. */
  onCancel: (() => void) | null
}

function KeyForm({ isLocked, onSaved, onCancel }: KeyFormProps) {
  const [key, setKey] = useState('')
  const { isBusy, problem, run } = useSaving()
  const save = (event: FormEvent) => {
    event.preventDefault()
    if (key.trim()) void run(() => saveTmdbKey(key.trim()), onSaved)
  }
  const hint = (
    <>
      Optional. Adds search by actor and director. <OutsideLink href={KEY_PAGE}>Get a free key</OutsideLink>
    </>
  )
  return (
    <Setting icon={<KeyIcon size={18} />} label="TMDB key" hint={hint} problem={problem}>
      <form className="key-form" onSubmit={save}>
        <input
          className="field"
          type="password"
          aria-label="TMDB key"
          placeholder="Not set"
          autoComplete="off"
          disabled={isLocked || isBusy}
          value={key}
          onChange={(event) => setKey(event.target.value)}
        />
        {onCancel && (
          <Button onClick={onCancel} disabled={isBusy}>
            Cancel
          </Button>
        )}
        {key.trim() && (
          <Button look="main" type="submit" disabled={isLocked || isBusy}>
            {isBusy ? 'Checking…' : 'Save'}
          </Button>
        )}
      </form>
    </Setting>
  )
}
