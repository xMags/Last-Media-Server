import type { Browse, FolderCounts, FolderUse } from '../../api/types'
import { IconButton } from '../../controls/buttons'
import { Problem } from '../../controls/Dialog'
import { Checkbox } from '../../controls/fields'
import { CloseIcon, FolderIcon, ForwardIcon } from '../../controls/icons'
import { baseName, holds, isEmptyFolder, shortPath, takenBy, withFolder } from '../../library/folders'
import { joined } from '../../library/words'
import { useSettings } from '../../state/settings'
import { useFolders } from './useFolders'

interface FolderPickerProps {
  picked: string[]
  /** The library they are for, whose own folders can be ticked. */
  libraryId: string | null
  onChange: (folders: string[]) => void
  /** The first folder says something about the library. */
  onFirstPick: (name: string, counts: FolderCounts) => void
}

export function FolderPicker({ picked, libraryId, onChange, onFirstPick }: FolderPickerProps) {
  const { browse, isLoading, problem, open } = useFolders()
  const { settings } = useSettings()
  const isInContainer = settings !== null && settings.runsIn !== 'windows'

  const toggle = (folder: RowFolder, isOn: boolean) => {
    if (!isOn) return onChange(picked.filter((path) => path !== folder.path))
    if (picked.length === 0) onFirstPick(baseName(folder.path), folder)
    onChange(withFolder(picked, folder.path))
  }
  const row = (folder: RowFolder) => (
    <FolderRow
      key={folder.path}
      folder={folder}
      isPicked={picked.includes(folder.path)}
      taken={takenBy(folder, libraryId)}
      onToggle={(isOn) => toggle(folder, isOn)}
      onOpen={folder.hasFolders ? () => open(folder.path) : null}
    />
  )
  return (
    <div className="picker">
      <Crumbs browse={browse} isLoading={isLoading} onOpen={open} />
      <div className={isLoading ? 'picker-list loading' : 'picker-list'} aria-busy={isLoading}>
        {problem && <Problem text={problem} />}
        {browse && canPickHere(browse) && row(thisFolder(browse))}
        {browse?.folders.map(row)}
        {browse?.folders.length === 0 && browse.parent === null && !problem && (
          <p className="picker-empty">The server has no folders to pick from.</p>
        )}
      </div>
      {isInContainer && <p className="hint">Other folders have to be added to the container first.</p>}
      {settings?.opensFoldersInApp && (
        <p className="hint">Other folders have to be added in the app on the PC the server runs on.</p>
      )}
      <Picked
        folders={picked}
        root={browse?.root ?? ''}
        onRemove={(path) => onChange(picked.filter((folder) => folder !== path))}
      />
    </div>
  )
}

interface RowFolder extends FolderCounts, FolderUse {
  name: string
  path: string
  hasFolders: boolean
}

/** The list of drives has no path, and isn't a folder. The place where picking starts is too wide. */
function canPickHere({ path, parent }: Browse): boolean {
  return path !== '' && parent !== null
}

function thisFolder({ here, path }: Browse): RowFolder {
  return { ...here, path, name: 'This folder', hasFolders: false }
}

interface CrumbsProps {
  browse: Browse | null
  isLoading: boolean
  onOpen: (path: string) => void
}

function Crumbs({ browse, isLoading, onOpen }: CrumbsProps) {
  const crumbs = browse?.crumbs ?? []
  return (
    <nav className="crumbs" aria-label="Folder">
      {crumbs.map((crumb, index) => {
        const isLast = index === crumbs.length - 1
        return (
          <span key={crumb.path}>
            <button
              type="button"
              aria-current={isLast ? 'page' : undefined}
              disabled={isLast}
              onClick={() => onOpen(crumb.path)}
            >
              {crumb.name}
            </button>
            {!isLast && <span aria-hidden="true">/</span>}
          </span>
        )
      })}
      {isLoading && <span className="quiet">Counting…</span>}
    </nav>
  )
}

interface FolderRowProps {
  folder: RowFolder
  isPicked: boolean
  /** Why it can't be ticked. */
  taken: string | null
  onToggle: (isOn: boolean) => void
  /** Null for a folder without any inside it. */
  onOpen: (() => void) | null
}

function FolderRow({ folder, isPicked, taken, onToggle, onOpen }: FolderRowProps) {
  const cannotPick = taken !== null || isEmptyFolder(folder)
  return (
    <div className={cannotPick && !isPicked ? 'folder-row dim' : 'folder-row'}>
      <Checkbox
        label={`Use ${folder.name}`}
        isOn={isPicked}
        disabled={cannotPick && !isPicked}
        onChange={onToggle}
      />
      <button type="button" className="folder-open" disabled={!onOpen} onClick={() => onOpen?.()}>
        <FolderIcon />
        <span className="folder-name">{folder.name}</span>
        <span className="folder-holds">{joined([taken, holds(folder)])}</span>
        {onOpen && <ForwardIcon />}
      </button>
    </div>
  )
}

interface PickedProps {
  folders: string[]
  root: string
  onRemove: (path: string) => void
}

function Picked({ folders, root, onRemove }: PickedProps) {
  if (folders.length === 0) return <p>Tick the folders that hold this library.</p>
  return (
    <ul className="picked">
      {folders.map((folder) => (
        <li key={folder} title={folder}>
          <span className="cut">{shortPath(folder, root)}</span>
          <IconButton label={`Remove ${folder}`} onClick={() => onRemove(folder)}>
            <CloseIcon />
          </IconButton>
        </li>
      ))}
    </ul>
  )
}
