import { useState } from 'react'
import { send } from '../../api/client'
import type { FolderCounts, Library, LibraryKind } from '../../api/types'
import { Button } from '../../controls/buttons'
import { Dialog, Problem, useSaving } from '../../controls/Dialog'
import { ChoiceBar, Field } from '../../controls/fields'
import { haveSameFolders, suggestedKind, suggestedName } from '../../library/folders'
import { LONGEST_NAME } from '../../library/limits'
import { SHELF_NAMES, shelfOf } from '../../library/titles'
import { refreshCatalogue } from '../../state/catalogue'
import { refreshLibraries } from '../../state/libraries'
import { FolderPicker } from './FolderPicker'

const KINDS = (['movies', 'shows', 'videos', 'music'] as const).map((kind) => ({
  value: kind as LibraryKind,
  name: SHELF_NAMES[shelfOf(kind)],
}))
/** Music is read in another way, so it can't become anything else, and nothing else can become music. */
const VIDEO_KINDS = KINDS.filter(({ value }) => value !== 'music')

/** Changes a library, or makes one when there is none yet. */
export function LibraryDialog({ library, onClose }: { library: Library | null; onClose: () => void }) {
  const [folders, setFolders] = useState(library?.folders ?? [])
  const [name, setName] = useState(library?.name ?? '')
  const [isNamed, setIsNamed] = useState(library !== null)
  const [kind, setKind] = useState<LibraryKind>(library?.kind ?? 'movies')
  const { isBusy, problem, setProblem, run } = useSaving()

  const suggest = (folder: string, counts: FolderCounts) => {
    if (library) return
    if (!isNamed) setName(suggestedName(folder))
    setKind(suggestedKind(counts))
  }
  const submit = () => {
    if (folders.length === 0) return setProblem('Tick at least one folder.')
    if (!name.trim()) return setProblem('Give the library a name.')
    void run(async () => {
      if (library) await change(library, name.trim(), kind, folders)
      else await send('POST', '/libraries', { name: name.trim(), kind, folders })
      await Promise.all([refreshLibraries(), refreshCatalogue()])
    }, onClose)
  }
  return (
    <Dialog
      title={library ? `Edit ${library.name}` : 'Add folder'}
      onClose={onClose}
      isWide
      isBusy={isBusy}
      onSubmit={submit}
      actions={
        <>
          <Button onClick={onClose} disabled={isBusy}>
            Cancel
          </Button>
          <Button look="main" type="submit" disabled={isBusy}>
            {library ? 'Save' : 'Add and scan'}
          </Button>
        </>
      }
    >
      <FolderPicker
        picked={folders}
        libraryId={library?.id ?? null}
        onChange={(picked) => {
          setFolders(picked)
          setProblem(null)
        }}
        onFirstPick={suggest}
      />
      <Field
        label="Name"
        maxLength={LONGEST_NAME}
        value={name}
        onChange={(event) => {
          setName(event.target.value)
          setIsNamed(true)
          setProblem(null)
        }}
      />
      {library?.kind !== 'music' && (
        <div className="labelled">
          <span className="group-label">What it holds</span>
          <ChoiceBar
            label="What it holds"
            choices={library ? VIDEO_KINDS : KINDS}
            value={kind}
            onChange={setKind}
          />
        </div>
      )}
      <Problem text={problem} />
    </Dialog>
  )
}

async function change(
  library: Library,
  name: string,
  kind: LibraryKind,
  folders: string[],
): Promise<void> {
  // Folders are sent only when they changed, so a library can be renamed while its drive is away.
  const hasNewFolders = !haveSameFolders(folders, library.folders)
  await send('PATCH', `/libraries/${library.id}`, {
    name,
    ...(kind !== library.kind && { kind }),
    ...(hasNewFolders && { folders }),
  })
}
