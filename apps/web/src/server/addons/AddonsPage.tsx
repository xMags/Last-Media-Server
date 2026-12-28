import { useState } from 'react'
import { Button } from '../../controls/buttons'
import { Problem } from '../../controls/Dialog'
import { Section } from '../../controls/panels'
import { useIsAway } from '../../state/session'
import { AddDialog } from './AddDialog'
import { AddonTable } from './AddonTable'
import { useAddons } from './useAddons'

const KINDS = [
  { kind: 'addon', name: 'Video' },
  { kind: 'provider', name: 'Music' },
] as const

export function AddonsPage() {
  const { addons, problem, saving, turn, order, reload } = useAddons()
  const [isAdding, setIsAdding] = useState(false)
  const isAway = useIsAway()

  const groups = KINDS.map(({ kind, name }) => ({
    name,
    addons: addons?.filter((addon) => addon.kind === kind) ?? [],
  })).filter((group) => group.addons.length > 0)
  return (
    <Section
      isPage
      title="Add-ons"
      about="What they bring appears beside your own files, for everyone."
      actions={
        <Button look="main" onClick={() => setIsAdding(true)} disabled={isAway}>
          Add by address
        </Button>
      }
    >
      <Problem text={problem} />
      {addons?.length === 0 && <p className="box box-empty">No add-ons yet.</p>}
      {groups.map((group) => (
        <div key={group.name} className="addon-group">
          {groups.length > 1 && <h2>{group.name}</h2>}
          <AddonTable
            addons={group.addons}
            saving={saving}
            isLocked={isAway}
            onTurn={(addon, isOn) => void turn(addon, isOn)}
            onOrder={order}
          />
        </div>
      ))}
      {isAdding && <AddDialog onAdded={reload} onClose={() => setIsAdding(false)} />}
    </Section>
  )
}
