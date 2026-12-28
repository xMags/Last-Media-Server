import { type Fit, type Row, type Spot, evenRow, fillRows, fitTiles, rowOfWidths, rowsFor } from './grid'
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

/** The width of a picture by its height. */
const SHAPES = { poster: 2 / 3, cover: 1, wide: 16 / 9 } as const
export type Shape = keyof typeof SHAPES

const SHELF_SHAPES: Record<Shelf, Shape> = { films: 'poster', shows: 'poster', videos: 'wide', music: 'cover' }
/**
 * How high rows of videos are by the smallest poster width of the same step. High enough for a
 * name under an upright one.
 */
const VIDEO_HEIGHT = 1.3
/** On a phone: one wide video in a row, or three upright ones. */
const VIDEO_HEIGHT_NARROW = 190
/** What can't be read is taken for a common video. */
const COMMON_ASPECT = 16 / 9
/** Videos beyond these shapes are cut to them. */
const NARROWEST = 0.45
const WIDEST = 2.4

/** What is shown on a page of the library. */
export interface Content {
  shelf: Shelf
  isList: boolean
  sizeStep: number
  /** The width of each title's picture by its height, where that is known. */
  titles: Array<number | null>
  watching: number
  /** The width inside the page's sides. */
  width: number
  isNarrow: boolean
}

/** The titles from position `first` up to `end`, and where their row is on the page. */
export interface TitleRow {
  first: number
  end: number
  top: number
  height: number
}

/** The place of a title's picture on a wall. */
export interface Picture {
  width: number
  /** Its width by its height. */
  aspect: number
}

/** Where everything on the page is, in pixels from its top. */
export interface Plan {
  cards: Fit
  shape: Shape
  /** Cards that don't fit are left out, not cut. */
  shownCards: number
  watchingTop: number
  headingTop: number
  titlesTop: number
  rows: TitleRow[]
  /** By position. Empty for a list. */
  pictures: Picture[]
  /** The rows the arrow keys move through. Continue watching is row 0, also when it's empty. */
  keyRows: Row[]
  height: number
}

/** All heights are known before anything is drawn, so the scrollbar never jumps. */
export function planPage(content: Content): Plan {
  const { shelf, isList, titles, watching, width, isNarrow } = content
  const cards = fitTiles(width, isNarrow ? SMALLEST_CARD_NARROW : SMALLEST_CARD, TILE_GAP)
  const shape = SHELF_SHAPES[shelf]
  const shownCards = Math.min(watching, cards.columns)

  const watchingHeight = WATCHING_HEADING + tileHeight(SHAPES.wide, cards.tileWidth) + WATCHING_GAP
  const headingTop = TOP + (watching > 0 ? watchingHeight : 0)
  const hasListHeader = isList && titles.length > 0
  const heading = width < PHONE_WIDTH ? HEADING_ON_PHONE : HEADING
  const titlesTop = headingTop + heading + (hasListHeader ? LIST_HEADER : 0)

  const { pictures, rows } = placeTitles(content, shape, titlesTop)
  const last = rows.at(-1)
  const bottom = last ? last.top + last.height : titlesTop + NOTICE

  return {
    cards,
    shape,
    shownCards,
    watchingTop: TOP,
    headingTop,
    titlesTop,
    rows,
    pictures,
    keyRows: [evenRow(shownCards, cards.columns), ...rows.map((row) => keyRow(row, pictures, width))],
    height: bottom + BOTTOM,
  }
}

type Placed = Pick<Plan, 'rows' | 'pictures'>

function placeTitles(content: Content, shape: Shape, top: number): Placed {
  const { isList, titles, width } = content
  if (isList) {
    const rows = titles.map((_, first) => ({ first, end: first + 1, height: LIST_ROW }))
    return { pictures: [], rows: stacked(rows, top) }
  }
  if (shape === 'wide') return placeVideos(content, top)

  const { columns, tileWidth } = fitTiles(width, smallestPoster(content), TILE_GAP)
  const aspect = SHAPES[shape]
  const height = Math.round(tileHeight(aspect, tileWidth) + ROW_GAP)
  const rows = Array.from({ length: rowsFor(titles.length, { columns, tileWidth }) }, (_, row) => {
    const first = row * columns
    return { first, end: Math.min(first + columns, titles.length), height }
  })
  return { pictures: titles.map(() => ({ width: tileWidth, aspect })), rows: stacked(rows, top) }
}

/** Every video in its own shape, in rows that fill the page. */
function placeVideos(content: Content, top: number): Placed {
  const { titles, width, isNarrow } = content
  const aspects = titles.map((aspect) => clamp(aspect ?? COMMON_ASPECT, NARROWEST, WIDEST))
  const height = isNarrow ? VIDEO_HEIGHT_NARROW : smallestPoster(content) * VIDEO_HEIGHT
  const filled = fillRows(aspects, width, height, TILE_GAP)

  const pictures = filled.flatMap((row) =>
    aspects.slice(row.first, row.end).map((aspect) => ({ width: aspect * row.height, aspect })),
  )
  const rows = filled.map((row) => ({ ...row, height: Math.round(row.height + TILE_TEXT + ROW_GAP) }))
  return { pictures, rows: stacked(rows, top) }
}

/** Puts rows one below the other. */
function stacked(rows: Array<Omit<TitleRow, 'top'>>, top: number): TitleRow[] {
  let next = top
  return rows.map((row) => {
    const placed = { ...row, top: next }
    next += row.height
    return placed
  })
}

function keyRow({ first, end }: TitleRow, pictures: Picture[], width: number): Row {
  if (pictures.length === 0) return evenRow(1, 1)
  const widths = pictures.slice(first, end).map((picture) => picture.width)
  return rowOfWidths(widths, TILE_GAP, width)
}

/** `aspect` is the width of the picture by its height. */
export function tileHeight(aspect: number, width: number): number {
  return width / aspect + TILE_TEXT
}

/** The height of a poster with its text. */
export const posterHeight = (width: number) => tileHeight(SHAPES.poster, width)

/** The rows to draw for what is on screen, with some more above and below. */
export function visibleRows({ rows }: Plan, top: number, bottom: number, extra: number) {
  const first = rowsBefore(rows, (row) => row.top + row.height <= top) - extra
  const end = rowsBefore(rows, (row) => row.top < bottom) + extra
  return { first: clamp(first, 0, rows.length), end: clamp(end, 0, rows.length) }
}

/** The top and bottom of one of `keyRows` on the page. */
export function extent(plan: Plan, row: number): { top: number; bottom: number } {
  if (row === 0) return { top: 0, bottom: plan.headingTop }
  const { top, height } = plan.rows[row - 1]!
  return { top, bottom: top + height }
}

/** Where the title at `position` is among `keyRows`. */
export function spotOf({ rows }: Plan, position: number): Spot {
  const row = rowsBefore(rows, ({ end }) => end <= position)
  return { row: row + 1, column: position - rows[row]!.first }
}

/** The position of the title at `spot`, or null for a card of Continue watching. */
export function positionAt({ rows }: Plan, spot: Spot): number | null {
  return spot.row === 0 ? null : rows[spot.row - 1]!.first + spot.column
}

/** How many rows, counted from the top, `isBefore` holds for. It holds for none after them. */
function rowsBefore(rows: TitleRow[], isBefore: (row: TitleRow) => boolean): number {
  let low = 0
  let high = rows.length
  while (low < high) {
    const middle = Math.floor((low + high) / 2)
    if (isBefore(rows[middle]!)) low = middle + 1
    else high = middle
  }
  return low
}

function smallestPoster({ sizeStep, isNarrow }: Content): number {
  return SMALLEST_POSTERS[isNarrow ? NARROW_SIZE_STEP : sizeStep] ?? SMALLEST_POSTERS[2]
}

function clamp(value: number, lowest: number, highest: number): number {
  return Math.min(Math.max(value, lowest), highest)
}
