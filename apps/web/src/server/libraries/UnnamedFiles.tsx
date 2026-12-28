import type { ReactNode } from 'react'
import type { AttentionItem } from '../../api/types'
import { openFromHere } from '../../app/page'
import { TextLink } from '../../controls/buttons'
import { Problem, useSaving } from '../../controls/Dialog'
import { BoxTable, Section } from '../../controls/panels'
import { waitingFile } from '../../library/naming'
import { pathOf } from '../../library/routes'
import { size } from '../../library/words'
import { useIsAway } from '../../state/session'
import { bringBack, useUnnamed } from '../../state/unnamed'

/** Files the server found no title for, and those the owner left out of the library. */
export function UnnamedFiles() {
  const { waiting, ignored } = useUnnamed()
  const { isBusy, problem, run } = useSaving()
  const isLocked = useIsAway() || isBusy
  return (
    <>
      {waiting.length > 0 && (
        <Section title="Files that need a name">
          <Files files={waiting}>
            {(file) => (
              <TextLink
                aria-label={`Name it: ${waitingFile(file).name}`}
                onClick={() => openFromHere(pathOf({ page: 'naming', fileId: file.id }))}
              >
                Name it
              </TextLink>
            )}
          </Files>
        </Section>
      )}
      {ignored.length > 0 && (
        <Section title="Ignored files">
          <Problem text={problem} />
          <Files files={ignored}>
            {(file) => (
              <TextLink
                aria-label={`Bring back: ${waitingFile(file).name}`}
                disabled={isLocked}
                onClick={() => void run(() => bringBack(file.id))}
              >
                Bring back
              </TextLink>
            )}
          </Files>
        </Section>
      )}
    </>
  )
}

interface FilesProps {
  files: AttentionItem[]
  children: (file: AttentionItem) => ReactNode
}

function Files({ files, children }: FilesProps) {
  return (
    <BoxTable columns={['File', 'Folder', 'Size', '']}>
      {files.map((file) => {
        const { name, folder, sizeBytes } = waitingFile(file)
        return (
          <tr key={file.id}>
            <th scope="row" className="long">
              {name}
              {file.problem && <div className="hint">{file.problem}</div>}
            </th>
            <td className="long path">{folder}</td>
            <td>{size(sizeBytes)}</td>
            <td className="actions">{children(file)}</td>
          </tr>
        )
      })}
    </BoxTable>
  )
}
