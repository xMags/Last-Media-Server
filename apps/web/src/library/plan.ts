import { type Fit, type Row, type Spot, fitTiles, rowsFor } from './grid'
import type { Shelf } from './titles'

export const TILE_GAP = 20
const ROW_GAP = 24
const TOP = 12
const BOTTOM = 48
const HEADING = 46
/** On a phone the sorting is on a line of its own. */
const HEADING_ON_PHONE = 92
const PHONE_WIDTH = 448
const WATCHING_HEADING = 40
const WATCHING_GAP = 28
const SMALLEST_CARD = 232
/** Two cards side by side on a phone. */
const SMALLEST_CARD_NARROW = 150
const LIST_ROW = 54
export const LIST_HEADER = 36
const NOTICE = 200
/** The smallest poster width for each step of the size slider. */
const SMALLEST_POSTERS = [110, 136, 164, 208, 270] as const
/** Phones have no slider: the smallest posters, two or three in a row. */
const NARROW_SIZE_STEP = 0
export const SIZE_STEPS = SMALLEST_POSTERS.length

/** The gap, the name and the line under it. */
const TILE_TEXT = 10 + 18 + 17

/** Height for each unit of width. */
const SHAPES = { poster: 1.5, cover: 1, wide: 9 / 16 } as const
export type Shape = keyof typeof SHAPES

const SHELF_SHAPES: Record<Shelf, Shape> = { films: 'poster', shows: 'poster', videos: 'wide', music: 'cover' }
/** How much wider a wide picture is, so that it isn't tiny beside a poster of the same step. */
const WIDE_TO_POSTER = 1.5

/** What is shown on a page of the library. */
export interface Content {
  shelf: Shelf
  isList: boolean
  sizeStep: number
  titles: number
  watching: number
  /** The width inside the page's sides. */
  width: number
  isNarrow: boolean
}

/** Where everything on the page is, in pixels from its top. */
export interface Plan {
  fit: Fit
  cards: Fit
  shape: Shape
  /** Cards that don't fit are left out, not cut. */
  shownCards: number
  watchingTop: number
  headingTop: number
  titlesTop: number
  rowHeight: number
  rows: number
  /** The rows the arrow keys move through. Continue watching is row 0, also when it's empty. */
  keyRows: Row[]
  height: number
}

/** All heights are known before anything is drawn, so the scrollbar never jumps. */
export function planPage(content: Content): Plan {
  const { shelf, isList, titles, watching, width, isNarrow } = content
  const cards = fitTiles(width, isNarrow ? SMALLEST_CARD_NARROW : SMALLEST_CARD, TILE_GAP)
  const shape = SHELF_SHAPES[shelf]
  const fit = isList ? { columns: 1, tileWidth: width } : fitTiles(width, smallestTile(shape, content), TILE_GAP)
  const shownCards = Math.min(watching, cards.columns)

  const watchingHeight = WATCHING_HEADING + tileHeight('wide', cards.tileWidth) + WATCHING_GAP
  const headingTop = TOP + (watching > 0 ? watchingHeight : 0)
  const hasListHeader = isList && titles > 0
  const heading = width < PHONE_WIDTH ? HEADING_ON_PHONE : HEADING
  const titlesTop = headingTop + heading + (hasListHeader ? LIST_HEADER : 0)
  const rowHeight = isList ? LIST_ROW : Math.round(tileHeight(shape, fit.tileWidth) + ROW_GAP)
  const rows = rowsFor(titles, fit)
  const body = titles === 0 ? NOTICE : rows * rowHeight

  return {
    fit,
    cards,
    shape,
    shownCards,
    watchingTop: TOP,
    headingTop,
    titlesTop,
    rowHeight,
    rows,
    keyRows: keyRows(shownCards, cards, titles, fit, rows),
    height: titlesTop + body + BOTTOM,
  }
}

export function tileHeight(shape: Shape, width: number): number {
  return width * SHAPES[shape] + TILE_TEXT
}

/** The rows to draw for what is on screen, with some more above and below. */
export function visibleRows(plan: Plan, top: number, bottom: number, extra: number) {
  const first = Math.floor((top - plan.titlesTop) / plan.rowHeight) - extra
  const end = Math.ceil((bottom - plan.titlesTop) / plan.rowHeight) + extra
  return { first: clamp(first, 0, plan.rows), end: clamp(end, 0, plan.rows) }
}

/** The top and bottom of one of `keyRows` on the page. */
export function extent(plan: Plan, row: number): { top: number; bottom: number } {
  if (row === 0) return { top: 0, bottom: plan.headingTop }
  const top = plan.titlesTop + (row - 1) * plan.rowHeight
  return { top, bottom: top + plan.rowHeight }
}

/** Where the title at `position` is among `keyRows`. */
export function spotOf(plan: Plan, position: number): Spot {
  const { columns } = plan.fit
  return { row: Math.floor(position / columns) + 1, column: position % columns }
}

/** The position of the title at `spot`, or null for a card of Continue watching. */
export function positionAt(plan: Plan, spot: Spot): number | null {
  return spot.row === 0 ? null : (spot.row - 1) * plan.fit.columns + spot.column
}

function smallestTile(shape: Shape, { sizeStep, isNarrow }: Content): number {
  const poster = SMALLEST_POSTERS[isNarrow ? NARROW_SIZE_STEP : sizeStep] ?? SMALLEST_POSTERS[2]
  return shape === 'wide' ? poster * WIDE_TO_POSTER : poster
}

function keyRows(shownCards: number, cards: Fit, titles: number, fit: Fit, rows: number): Row[] {
  const { columns } = fit
  const titleRows = Array.from({ length: rows }, (_, row) => ({
    tiles: Math.min(columns, titles - row * columns),
    columns,
  }))
  return [{ tiles: shownCards, columns: cards.columns }, ...titleRows]
}

function clamp(value: number, lowest: number, highest: number): number {
  return Math.min(Math.max(value, lowest), highest)
}
