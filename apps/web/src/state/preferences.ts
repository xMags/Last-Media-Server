import { SIZE_STEPS } from '../library/plan'
import { type Sort, isSort } from '../library/sort'
import { SHELVES, type Shelf } from '../library/titles'
import { Store, useStore } from './store'

const KEY = 'lms-shelves'

/** How a shelf is looked at in this browser. */
export interface ShelfView {
  sort: Sort
  sizeStep: number
  isList: boolean
}

type Views = Record<Shelf, ShelfView>

/** Two or three rows of any shelf fit in the first window. */
const DEFAULTS: Views = {
  films: { sort: 'added', sizeStep: 2, isList: false },
  shows: { sort: 'added', sizeStep: 3, isList: false },
  videos: { sort: 'added', sizeStep: 2, isList: false },
  music: { sort: 'added', sizeStep: 2, isList: false },
}

const views = new Store<Views>(read())

export const useShelfView = (shelf: Shelf) => useStore(views)[shelf]

export function changeShelfView(shelf: Shelf, change: Partial<ShelfView>): void {
  const all = views.get()
  views.set({ ...all, [shelf]: { ...all[shelf], ...change } })
  try {
    localStorage.setItem(KEY, JSON.stringify(views.get()))
  } catch {
    // Storage is blocked: the choice lasts until the page is loaded again.
  }
}

/** What is damaged or missing counts as not remembered. */
function read(): Views {
  let stored: Partial<Record<Shelf, Partial<ShelfView>>> = {}
  try {
    stored = JSON.parse(localStorage.getItem(KEY) ?? '{}') ?? {}
  } catch {
    return DEFAULTS
  }
  const entries = SHELVES.map((shelf) => [shelf, checked(stored[shelf] ?? {}, DEFAULTS[shelf])])
  return Object.fromEntries(entries) as Views
}

function checked({ sort, sizeStep, isList }: Partial<ShelfView>, defaults: ShelfView): ShelfView {
  const isStep = Number.isInteger(sizeStep) && sizeStep! >= 0 && sizeStep! < SIZE_STEPS
  return {
    sort: isSort(sort) ? sort : defaults.sort,
    sizeStep: isStep ? sizeStep! : defaults.sizeStep,
    isList: typeof isList === 'boolean' ? isList : defaults.isList,
  }
}
