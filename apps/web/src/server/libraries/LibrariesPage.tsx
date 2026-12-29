import { useState } from 'react'
import { send } from '../../api/client'
import type { Library, Overview } from '../../api/types'
import { Button, IconButton } from '../../controls/buttons'
import { Confirm, Problem, useSaving } from '../../controls/Dialog'
import { EditIcon, ScanIcon, StopIcon, TrashIcon } from '../../controls/icons'
import { BoxTable, Section } from '../../controls/panels'
import { when } from '../../library/dates'
import { scanState } from '../../library/scans'
import { count, counted, holdings, size } from '../../library/words'
import { refreshCatalogue } from '../../state/catalogue'
import { refreshLibraries, useLibraries } from '../../state/libraries'
import { useIsAway } from '../../state/session'
import { useAnswer } from '../../state/useAnswer'
import { LibraryDialog } from './LibraryDialog'
import { scanLibraries, stopScan } from './scanning'
import { UnnamedFiles } from './UnnamedFiles'

/** A library that is being changed or removed, or a new one. */
type Open = { kind: 'edit'; library: Library | null } | { kind: 'remove'; library: Library } | null

export function LibrariesPage() {
  const { list, problem } = useLibraries()
  const { data: overview } = useAnswer<Overview>('/overview')
  const [open, setOpen] = useState<Open>(null)
  const scanning = useSaving()
  const isAway = useIsAway()

  const idle = list?.filter((library) => !library.scan) ?? []
  const actions = (
    <>
      {(list?.length ?? 0) > 1 && (
        <Button
          onClick={() => void scanning.run(() => scanLibraries(idle))}
          disabled={isAway || scanning.isBusy || idle.length === 0}
        >
          Scan all
        </Button>
      )}
      <Button look="main" onClick={() => setOpen({ kind: 'edit', library: null })} disabled={isAway}>
        Add folder
      </Button>
    </>
  )
  return (
    <>
      <Section
        isPage
        title="Libraries"
        about={overview ? holdings(overview.totals) : undefined}
        actions={actions}
      >
        <Problem text={scanning.problem ?? (list ? null : problem)} />
        {list?.length === 0 && (
          <p className="box box-empty">No libraries yet. Add a folder with films, shows, videos or music.</p>
        )}
        {list && list.length > 0 && (
          <BoxTable isTall columns={['Library', 'Files', 'Size', 'Last scan', '']}>
            {list.map((library) => (
              <LibraryRow
                key={library.id}
                library={library}
                isLocked={isAway || scanning.isBusy}
                run={scanning.run}
                onOpen={setOpen}
              />
            ))}
          </BoxTable>
        )}
      </Section>
      <UnnamedFiles />

      {open?.kind === 'edit' && <LibraryDialog library={open.library} onClose={() => setOpen(null)} />}
      {open?.kind === 'remove' && (
        <RemoveLibrary library={open.library} onClose={() => setOpen(null)} />
      )}
    </>
  )
}

interface LibraryRowProps {
  library: Library
  isLocked: boolean
  run: (change: () => Promise<unknown>) => Promise<void>
  onOpen: (open: Open) => void
}

function LibraryRow({ library, isLocked, run, onOpen }: LibraryRowProps) {
  const { name, folders, closedFolders, files, bytes, overlaps, scan } = library
  return (
    <tr>
      <th scope="row" className="long">
        {name}
        {folders.map((folder) => (
          <div key={folder} className="hint">
            {folder}
          </div>
        ))}
        {closedFolders.length > 0 && (
          <div className="hint warn">
            The server isn't allowed to read {closedFolders.join(', ')} yet. Allow it in the app on the PC
            the server runs on.
          </div>
        )}
        {overlaps.length > 0 && (
          <div className="hint warn">
            Shares a folder with {overlaps.join(', ')}, so its files are scanned twice
          </div>
        )}
      </th>
      <td title={counted(library.titles, 'title')}>{count(files)}</td>
      <td>{size(bytes)}</td>
      <td>
        <LastScan library={library} />
      </td>
      <td className="actions">
        {scan ? (
          <IconButton
            label={`Stop scanning ${name}`}
            disabled={isLocked}
            onClick={() => void run(() => stopScan(library))}
          >
            <StopIcon />
          </IconButton>
        ) : (
          <IconButton
            label={`Scan ${name}`}
            disabled={isLocked}
            onClick={() => void run(() => scanLibraries([library]))}
          >
            <ScanIcon />
          </IconButton>
        )}
        <IconButton
          label={`Edit ${name}`}
          disabled={isLocked}
          onClick={() => onOpen({ kind: 'edit', library })}
        >
          <EditIcon />
        </IconButton>
        <IconButton
          label={`Remove ${name}`}
          isDanger
          disabled={isLocked}
          onClick={() => onOpen({ kind: 'remove', library })}
        >
          <TrashIcon />
        </IconButton>
      </td>
    </tr>
  )
}

function LastScan({ library }: { library: Library }) {
  const progress = scanState(library)
  if (progress) {
    return (
      <>
        {progress.doing}
        {progress.soFar && <div className="hint">{progress.soFar}</div>}
      </>
    )
  }
  if (library.closedFolders.length > 0) return <span className="warn">Not allowed yet</span>
  if (library.lastScanError) return <span className="problem">{library.lastScanError}</span>
  return when(library.lastScanAt)
}

function RemoveLibrary({ library, onClose }: { library: Library; onClose: () => void }) {
  return (
    <Confirm
      title={`Remove ${library.name}?`}
      text="Apps stop seeing this library. Your files stay where they are."
      action="Remove library"
      onConfirm={async () => {
        await send('DELETE', `/libraries/${library.id}`)
        await Promise.all([refreshLibraries(), refreshCatalogue()])
      }}
      onClose={onClose}
    />
  )
}
