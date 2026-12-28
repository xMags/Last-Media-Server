import type { ReactNode } from 'react'
import type { FileDetails as File } from '../api/types'
import { size } from '../library/words'

interface FileDetailsProps {
  file: File
  /** What can be done with it. */
  children: ReactNode
}

/** What a film page says about one file: how it looks and sounds, and where it is. */
export function FileDetails({ file, children }: FileDetailsProps) {
  return (
    <div className="file" role="group" aria-label={file.name}>
      <dl>
        <Detail name="Picture" value={file.picture ?? ''} />
        <Detail name="Sound" value={file.sound.join(', ')} />
        <Detail name="Subtitles" value={file.subtitles.join(', ')} />
      </dl>
      <div className="file-place">
        <dl>
          <Detail name="Size" value={size(file.sizeBytes)} />
          <Detail name="File" value={fullPath(file)} />
        </dl>
        {children}
      </div>
    </div>
  )
}

/** Nothing for what the file doesn't say. */
function Detail({ name, value }: { name: string; value: string }) {
  if (!value) return null
  return (
    <div>
      <dt>{name}</dt>
      <dd>{value}</dd>
    </div>
  )
}

/** The folder is only told to the owner. */
function fullPath({ folder, name }: File): string {
  if (!folder) return name
  const separator = folder.includes('\\') ? '\\' : '/'
  return folder.endsWith(separator) ? folder + name : folder + separator + name
}
