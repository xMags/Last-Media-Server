import { type DragEvent, type KeyboardEvent, useState } from 'react'
import type { LinkedService } from '../../api/types'
import { PageLink } from '../../controls/buttons'
import { Switch } from '../../controls/fields'
import { GripIcon } from '../../controls/icons'
import { BoxTable } from '../../controls/panels'
import { brings, movedTo, statusOf } from '../../library/addons'
import { pathOf } from '../../library/routes'
import { AddonLogo } from './AddonLogo'

interface AddonTableProps {
  addons: LinkedService[]
  saving: ReadonlySet<string>
  isLocked: boolean
  onTurn: (addon: LinkedService, isOn: boolean) => void
  onOrder: (ids: string[]) => void
}

/** Add-ons are asked in this order. They are moved by their handles, or with the arrow keys there. */
export function AddonTable({ addons, saving, isLocked, onTurn, onOrder }: AddonTableProps) {
  const [dragged, setDragged] = useState<string | null>(null)
  const [target, setTarget] = useState<string | null>(null)
  const canMove = addons.length > 1 && !isLocked

  const move = (id: string, index: number) => {
    const ids = movedTo(addons.map((addon) => addon.id), id, index)
    if (ids) onOrder(ids)
  }
  const endDrag = () => {
    setDragged(null)
    setTarget(null)
  }
  const onDrop = (event: DragEvent, index: number) => {
    event.preventDefault()
    if (dragged) move(dragged, index)
    endDrag()
  }
  const onKeyDown = (event: KeyboardEvent, id: string, index: number) => {
    const step = { ArrowUp: -1, ArrowDown: 1 }[event.key]
    if (!step) return
    event.preventDefault()
    move(id, index + step)
  }

  return (
    <BoxTable columns={['Order', 'Name', 'Brings', 'Status', 'On']}>
      {addons.map((addon, index) => (
        <tr
          key={addon.id}
          className={target === addon.id && dragged !== addon.id ? 'drop-target' : undefined}
          onDragOver={(event) => {
            if (!dragged) return
            event.preventDefault()
            setTarget(addon.id)
          }}
          onDrop={(event) => onDrop(event, index)}
        >
          <td className="actions">
            <button
              type="button"
              className="icon-button grip"
              aria-label={`Move ${addon.name} with the up and down arrow keys`}
              disabled={!canMove}
              draggable={canMove}
              onDragStart={(event) => {
                event.dataTransfer.effectAllowed = 'move'
                event.dataTransfer.setData('text/plain', addon.name)
                setDragged(addon.id)
              }}
              onDragEnd={endDrag}
              onKeyDown={(event) => onKeyDown(event, addon.id, index)}
            >
              <GripIcon />
            </button>
          </td>
          <th scope="row">
            <PageLink className="addon-name" to={pathOf({ page: 'addon', id: addon.id })}>
              <AddonLogo addon={addon} size={28} />
              {addon.name}
            </PageLink>
          </th>
          <td className="long">{brings(addon)}</td>
          <td className={addon.status === 'error' ? 'problem' : undefined}>{statusOf(addon)}</td>
          <td className="narrow">
            <Switch
              label={`Use ${addon.name}`}
              isOn={addon.enabled}
              disabled={isLocked || saving.has(addon.id)}
              onChange={(isOn) => onTurn(addon, isOn)}
            />
          </td>
        </tr>
      ))}
    </BoxTable>
  )
}
