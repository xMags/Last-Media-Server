import { useState } from 'react'
import type { AccessKey, KeyApp } from '../api/types'
import { Button, TextLink } from '../controls/buttons'
import { CopyField } from '../controls/CopyButton'
import { Dialog, Problem, useSaving } from '../controls/Dialog'
import { CheckRow, ChoiceBar, Field } from '../controls/fields'
import { Menu } from '../controls/Menu'
import { APP_NAMES, type AppKind, SIGN_IN_STEPS, appAddress, keyDetails } from '../library/apps'
import { LONGEST_NAME } from '../library/limits'

const APPS: Array<{ value: AppKind; name: string }> = [
  { value: 'halo', name: 'Halo' },
  { value: 'lmp', name: 'Last Music' },
  { value: 'subsonic', name: 'Subsonic' },
]

export interface Person {
  id: string
  name: string
}

export interface NewKey {
  person: Person
  app: KeyApp
  label: string
}

export type MadeKey = AccessKey & { key: string }

interface ConnectDialogProps {
  /** Whose app it can be. */
  people: Person[]
  /** The address from outside, or empty. */
  outside: string
  /** Said instead of offering a key, for someone who can't have more of them. */
  limit?: string | null
  makeKey: (key: NewKey) => Promise<MadeKey>
  onClose: () => void
}

/** How to connect an app: with an address to sign in at, or with a key. */
export function ConnectDialog({ people, outside, limit, makeKey, onClose }: ConnectDialogProps) {
  const [app, setApp] = useState<AppKind>('halo')
  const [prefersKey, setPrefersKey] = useState(false)
  const form = useKeyForm(people, makeKey)

  const { made } = form
  if (made) {
    return (
      <Dialog title="Your new key" onClose={onClose} actions={<Done onClose={onClose} />}>
        <NewKeyDetails app={app} made={made} outside={outside} />
      </Dialog>
    )
  }

  // Subsonic apps can only sign in with a key.
  const asksForKey = app === 'subsonic' || prefersKey
  const canMakeKey = asksForKey && !limit
  const actions = canMakeKey ? (
    <>
      <Button onClick={onClose} disabled={form.isBusy}>
        Cancel
      </Button>
      <Button look="main" type="submit" disabled={form.isBusy}>
        Create key
      </Button>
    </>
  ) : (
    <Done onClose={onClose} />
  )
  return (
    <Dialog
      title="Connect an app"
      onClose={onClose}
      isBusy={form.isBusy}
      actions={actions}
      onSubmit={() => (canMakeKey ? form.make(app) : onClose())}
    >
      <ChoiceBar label="App" choices={APPS} value={app} onChange={setApp} disabled={form.isBusy} />
      <p>{SIGN_IN_STEPS[app]}</p>
      <Addresses app={app} outside={outside} />
      {!asksForKey && (
        <TextLink className="quiet" onClick={() => setPrefersKey(true)}>
          Use a key instead of signing in
        </TextLink>
      )}
      {asksForKey && limit && <p>{limit}</p>}
      {canMakeKey && <KeyFields app={app} people={people} form={form} />}
      <Problem text={form.problem} />
    </Dialog>
  )
}

function Done({ onClose }: { onClose: () => void }) {
  return (
    <Button look="main" onClick={onClose}>
      Done
    </Button>
  )
}

function Addresses({ app, outside }: { app: AppKind; outside: string }) {
  const here = window.location.origin
  const hasBoth = outside !== '' && outside !== here
  return (
    <>
      <LabelledCopy label={hasBoth ? 'From anywhere' : 'Address'} text={appAddress(app, outside || here)} />
      {hasBoth && <LabelledCopy label="At home" text={appAddress(app, here)} />}
    </>
  )
}

interface KeyFieldsProps {
  app: AppKind
  people: Person[]
  form: ReturnType<typeof useKeyForm>
}

function KeyFields({ app, people, form }: KeyFieldsProps) {
  return (
    <>
      {people.length > 1 && (
        <div className="labelled">
          <span className="group-label">For</span>
          <Menu
            look="field"
            label="For"
            choices={people.map((person) => ({ value: person, name: person.name }))}
            value={form.person}
            onChange={form.setPerson}
          />
        </div>
      )}
      <Field
        label="Device"
        placeholder={APP_NAMES[app]}
        hint="So you can tell your apps apart, for example Living room TV."
        maxLength={LONGEST_NAME}
        value={form.label}
        onChange={(event) => form.setLabel(event.target.value)}
      />
      <CheckRow label="This key also works in other apps" isOn={form.isForAny} onChange={form.setIsForAny} />
    </>
  )
}

function useKeyForm(people: Person[], makeKey: ConnectDialogProps['makeKey']) {
  const { isBusy, problem, run } = useSaving()
  const [person, setPerson] = useState(people[0])
  const [label, setLabel] = useState('')
  const [isForAny, setIsForAny] = useState(false)
  const [made, setMade] = useState<MadeKey | null>(null)

  const make = (app: AppKind) => {
    if (!person) return
    const name = label.trim() || APP_NAMES[app]
    void run(async () => setMade(await makeKey({ person, app: isForAny ? 'any' : app, label: name })))
  }
  return { isBusy, problem, person, setPerson, label, setLabel, isForAny, setIsForAny, made, make }
}

/** The key itself is shown this once, together with everything to enter in the app. */
function NewKeyDetails({ app, made, outside }: { app: AppKind; made: MadeKey; outside: string }) {
  const origins = { here: window.location.origin, outside }
  return (
    <>
      <p>Copy it now. The server keeps only a fingerprint, so it can't show the key again.</p>
      <LabelledCopy label="Key" text={made.key} />
      {keyDetails(app, made.key, made.user.name, origins).map((detail) => (
        <LabelledCopy key={detail.label} {...detail} />
      ))}
    </>
  )
}

export function LabelledCopy({ label, text, hint }: { label: string; text: string; hint?: string }) {
  return (
    <div className="labelled">
      <span className="group-label">{label}</span>
      <CopyField label={label} text={text} />
      {hint && <p className="hint">{hint}</p>}
    </div>
  )
}
