import { openFromHere } from '../app/page'
import { IconButton, TextLink } from '../controls/buttons'
import { ListIcon, PostersIcon } from '../controls/icons'
import { Menu } from '../controls/Menu'
import { SIZE_STEPS } from '../library/plan'
import { pathOf } from '../library/routes'
import { SORTS, SORT_LABELS } from '../library/sort'
import { SHELF_HOLDS, type Shelf, shelfOf } from '../library/titles'
import { count, filesNeedAName, size } from '../library/words'
import { scanLine } from '../library/scans'
import { useLibraries } from '../state/libraries'
import { type ShelfView, changeShelfView } from '../state/preferences'
import { useUnnamed, waitingOn } from '../state/unnamed'
import type { Arranged } from './arranged'

const SORT_CHOICES = SORTS.map((sort) => ({ value: sort, name: SORT_LABELS[sort] }))

/** What is shown, how much of it, and how it is shown. */
export function Heading({ arranged, top }: { arranged: Arranged; top: number }) {
  const { shelf, view, all, isSearch } = arranged
  return (
    <div className="browse-heading" style={{ top }}>
      <h2>{isSearch ? 'Results' : `All ${SHELF_HOLDS[shelf]}`}</h2>
      <Tally arranged={arranged} />
      {!isSearch && <UnnamedLink shelf={shelf} />}
      <span className="fill" />
      {all.length > 0 && <ViewControls shelf={shelf} view={view} />}
    </div>
  )
}

/** How many titles there are, or how far a scan is. */
function Tally({ arranged: { shelf, all, titles, isSearch } }: { arranged: Arranged }) {
  const { list } = useLibraries()
  const scanned = list?.find((library) => library.scan && shelfOf(library.kind) === shelf)
  const progress = scanned && !isSearch ? scanLine(scanned) : null
  if (progress) return <span className="tally cut">{progress}</span>
  if (all.length === 0) return null

  const total = count(all.length)
  const bytes = all.reduce((sum, title) => sum + title.sizeBytes, 0)
  const tally = isSearch ? `${count(titles.length)} of ${total}` : `${total} · ${size(bytes)}`
  return <span className="tally cut">{tally}</span>
}

/** Only the owner is told about files without a name, so nobody else has any here. */
function UnnamedLink({ shelf }: { shelf: Shelf }) {
  const files = waitingOn(shelf, useUnnamed().waiting)
  const first = files[0]
  if (!first) return null
  const open = () => openFromHere(pathOf({ page: 'naming', fileId: first.id }))
  return (
    <TextLink className="warn cut" onClick={open}>
      {filesNeedAName(files.length)}
    </TextLink>
  )
}

function ViewControls({ shelf, view }: { shelf: Shelf; view: ShelfView }) {
  const change = (changed: Partial<ShelfView>) => changeShelfView(shelf, changed)
  const setList = (isList: boolean) => {
    window.scrollTo(0, 0)
    change({ isList })
  }
  return (
    <div className="view-controls">
      <Menu label="Sort by" choices={SORT_CHOICES} value={view.sort} onChange={(sort) => change({ sort })} />
      {!view.isList && (
        <input
          type="range"
          className="size-slider"
          aria-label="Picture size"
          min={0}
          max={SIZE_STEPS - 1}
          value={view.sizeStep}
          onChange={(event) => change({ sizeStep: Number(event.target.value) })}
        />
      )}
      <div className="view-buttons">
        <IconButton label="Posters" isOn={!view.isList} onClick={() => setList(false)}>
          <PostersIcon />
        </IconButton>
        <IconButton label="List" isOn={view.isList} onClick={() => setList(true)}>
          <ListIcon />
        </IconButton>
      </div>
    </div>
  )
}
