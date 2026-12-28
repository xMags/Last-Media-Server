import { openFromHere } from '../app/page'
import { currentPlace } from '../app/router'
import { pathOf } from '../library/routes'
import type { Shelf, Title } from '../library/titles'
import { refreshes } from '../state/catalogue'
import { prepareColour } from './colours'
import { prepareDetails } from './details'

/** How long a page may take to be ready before it is shown without its details. */
const PATIENCE_MS = 120

/** A video is described as a film is. */
const DETAILS: Record<Shelf, string> = {
  films: 'films',
  shows: 'shows',
  videos: 'films',
  music: 'albums',
}

export function detailsPath(shelf: Shelf, id: string): string {
  return `/library/${DETAILS[shelf]}/${id}`
}

/** Opens a title, complete if its details arrive quickly enough. */
export async function openTitle({ shelf, id, picture }: Title): Promise<void> {
  const start = currentPlace()
  const ready = [prepareDetails(detailsPath(shelf, id), refreshes.get())]
  if (picture) ready.push(prepareColour(picture))
  await Promise.race([Promise.all(ready), pause(PATIENCE_MS)])
  // Something else was opened while waiting.
  if (currentPlace() !== start) return
  openFromHere(pathOf({ page: 'title', shelf, id }))
}

function pause(milliseconds: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, milliseconds))
}
