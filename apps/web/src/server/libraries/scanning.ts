import { errorText, send } from '../../api/client'
import type { Library } from '../../api/types'
import { refreshLibraries } from '../../state/libraries'

/** Starts all of them, also when one can't be, and then says which ones those are. */
export async function scanLibraries(libraries: Library[]): Promise<void> {
  const starts = libraries.map((library) => send('POST', `/libraries/${library.id}/scan`))
  const results = await Promise.allSettled(starts)
  await refreshLibraries()

  const problems = results.flatMap((result, index) =>
    result.status === 'rejected' ? [`${libraries[index]!.name}: ${errorText(result.reason)}`] : [],
  )
  if (problems.length > 0) throw new Error(problems.join(' '))
}

export async function stopScan(library: Library): Promise<void> {
  await send('DELETE', `/libraries/${library.id}/scan`)
  await refreshLibraries()
}
