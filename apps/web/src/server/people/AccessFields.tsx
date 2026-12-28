import type { Library } from '../../api/types'
import { CheckRow } from '../../controls/fields'
import { type Access, accessAfter, canSee } from '../../library/people'

interface AccessFieldsProps {
  access: Access
  libraries: Library[]
  onChange: (access: Access) => void
}

/** Which libraries someone sees. */
export function AccessFields({ access, libraries, onChange }: AccessFieldsProps) {
  const setAll = (allLibraries: boolean) =>
    onChange({ allLibraries, libraryIds: libraries.map((library) => library.id) })
  return (
    <fieldset className="access">
      <legend className="group-label">Libraries</legend>
      <CheckRow label="All, including new ones" isOn={access.allLibraries} onChange={setAll} />
      {!access.allLibraries &&
        libraries.map((library) => (
          <CheckRow
            key={library.id}
            label={library.name}
            isOn={canSee(access, library.id)}
            onChange={(isOn) => onChange(accessAfter(access, libraries, library.id, isOn))}
          />
        ))}
    </fieldset>
  )
}
