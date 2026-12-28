import { openFromHere } from '../app/page'
import { Button } from '../controls/buttons'
import { SHELF_HOLDS, type Shelf } from '../library/titles'
import { refreshCatalogue, useCatalogue } from '../state/catalogue'
import { useSearch } from '../state/search'
import { useIsAway, useMe } from '../state/session'

/** Said in place of the titles when there are none. */
export function Notice({ shelf, top }: { shelf: Shelf; top: number }) {
  const { isLoaded, problem } = useCatalogue()
  const search = useSearch().trim()
  const isAway = useIsAway()
  const isOwner = useMe().role === 'owner'

  if (!isLoaded) {
    // The strip under the bar already says when the server is away.
    if (!problem || isAway) return null
    return (
      <div className="browse-notice" style={{ top }}>
        <p>{problem}</p>
        <Button onClick={() => void refreshCatalogue()}>Try again</Button>
      </div>
    )
  }
  if (search) {
    return (
      <div className="browse-notice" style={{ top }} role="status">
        <p>Nothing here matches “{search}”.</p>
      </div>
    )
  }
  return (
    <div className="browse-notice" style={{ top }}>
      <p>No {SHELF_HOLDS[shelf]} yet.</p>
      {isOwner && <Button onClick={() => openFromHere('/server/libraries')}>Add folder</Button>}
    </div>
  )
}
