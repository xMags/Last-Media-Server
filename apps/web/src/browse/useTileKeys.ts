import { type RefObject, useEffect, useLayoutEffect, useRef, useState } from 'react'
import { useIsReturn } from '../app/page'
import { type Direction, type Spot, step } from '../library/grid'
import { LIST_HEADER, type Plan, extent, positionAt, spotOf } from '../library/plan'
import type { Shelf } from '../library/titles'
import { onGoToResults } from '../state/search'
import type { Arranged } from './arranged'

const DIRECTIONS: Record<string, Direction> = {
  ArrowLeft: 'left',
  ArrowRight: 'right',
  ArrowUp: 'up',
  ArrowDown: 'down',
}
/** Kept free above and below the tile the keyboard moved to. */
const MARGIN = 12

/** What the keyboard was on when each shelf was left. */
const lastTiles = new Map<Shelf, string>()

/** Names a tile so that it is found again after sorting and new titles. */
export const titleTile = (id: string) => `title-${id}`
export const watchingTile = (id: string) => `watching-${id}`

/**
 * Moves the keyboard between the tiles. All of them together are one stop for the Tab key, and
 * the arrow keys go on from the tile used last.
 */
export function useTileKeys(arranged: Arranged, plan: Plan, page: RefObject<HTMLElement | null>) {
  const { shelf } = arranged
  const isReturn = useIsReturn()
  const [current, setCurrent] = useState(() => (isReturn ? (lastTiles.get(shelf) ?? null) : null))
  /** The tile to put the keyboard on as soon as it is drawn. */
  const wanted = useRef(current)

  const moveTo = (tile: string) => {
    lastTiles.set(shelf, tile)
    setCurrent(tile)
  }
  const goTo = (spot: Spot) => {
    const tile = tileAt(arranged, plan, spot)
    if (!tile) return
    wanted.current = tile
    reveal(plan, spot, page.current, arranged.view.isList)
    moveTo(tile)
  }
  const goToFirst = () => goTo({ row: plan.keyRows.findIndex((row) => row.middles.length > 0), column: 0 })

  // The tile may be drawn only after the page has scrolled to it.
  useLayoutEffect(() => {
    if (!wanted.current) return
    const tile = document.getElementById(wanted.current)
    if (!tile) return
    wanted.current = null
    tile.focus({ preventScroll: true })
  })

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      const direction = DIRECTIONS[event.key]
      const hasModifier = event.ctrlKey || event.altKey || event.metaKey || event.shiftKey
      if (!direction || hasModifier || event.defaultPrevented || !isOnTiles(event.target)) return
      event.preventDefault()
      const from = current && spotOfTile(arranged, plan, current)
      if (!from) return goToFirst()
      const to = step(plan.keyRows, from, direction)
      if (to) goTo(to)
    }
    window.addEventListener('keydown', onKeyDown)
    const stopResults = onGoToResults(goToFirst)
    return () => {
      window.removeEventListener('keydown', onKeyDown)
      stopResults()
    }
  })

  return { current, moveTo }
}

function isOnTiles(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  return target.matches('body, main') || target.closest('[data-tiles]') !== null
}

function tileAt({ titles, watching }: Arranged, plan: Plan, spot: Spot): string | null {
  const position = positionAt(plan, spot)
  if (position === null) {
    const item = watching[spot.column]
    return item ? watchingTile(item.titleId) : null
  }
  const title = titles[position]
  return title ? titleTile(title.id) : null
}

function spotOfTile({ titles, watching }: Arranged, plan: Plan, tile: string): Spot | null {
  const column = watching.findIndex((item) => watchingTile(item.titleId) === tile)
  if (column >= 0) return column < plan.shownCards ? { row: 0, column } : null
  const position = titles.findIndex((title) => titleTile(title.id) === tile)
  return position < 0 ? null : spotOf(plan, position)
}

/** Scrolls no further than needed to show the whole row. */
function reveal(plan: Plan, spot: Spot, page: HTMLElement | null, isList: boolean) {
  if (!page) return
  const { top, bottom } = extent(plan, spot.row)
  const pageTop = page.getBoundingClientRect().top
  const header = document.querySelector('.page-top')?.clientHeight ?? 0
  const covered = header + (isList ? LIST_HEADER : MARGIN)
  const above = pageTop + top - covered
  const below = pageTop + bottom + MARGIN - window.innerHeight
  if (above < 0) window.scrollBy(0, above)
  else if (below > 0) window.scrollBy(0, Math.min(below, above))
}
