/** How tiles share the width of a row, without an empty band at its end. */
export interface Fit {
  columns: number
  tileWidth: number
}

/** A row of pictures of one height, each as wide as its own shape asks. */
export interface FilledRow {
  first: number
  end: number
  height: number
}

/** A row the arrow keys can move through. */
export interface Row {
  /** Where the middle of each tile is, from 0 at the left of the row to 1 at its right. */
  middles: number[]
}

export interface Spot {
  row: number
  column: number
}

export type Direction = 'left' | 'right' | 'up' | 'down'

/** As many tiles as fit at `smallest`, all widened equally to fill `width`. */
export function fitTiles(width: number, smallest: number, gap: number): Fit {
  const columns = Math.max(1, Math.floor((width + gap) / (smallest + gap)))
  const tileWidth = Math.max(1, (width - gap * (columns - 1)) / columns)
  return { columns, tileWidth }
}

export function rowsFor(tiles: number, fit: Fit): number {
  return Math.ceil(tiles / fit.columns)
}

/**
 * Puts pictures of different shapes in rows that fill `width`, as near to `height` as that
 * allows. `aspects` are their widths by their heights. The last row isn't stretched.
 */
export function fillRows(aspects: number[], width: number, height: number, gap: number): FilledRow[] {
  const rows: FilledRow[] = []
  let first = 0
  while (first < aspects.length) {
    const row = fillRow(aspects, first, width, height, gap)
    rows.push(row)
    first = row.end
  }
  return rows
}

function fillRow(aspects: number[], first: number, width: number, height: number, gap: number): FilledRow {
  let sum = 0
  let heightBefore = Infinity
  for (let index = first; index < aspects.length; index++) {
    sum += aspects[index]!
    const filled = Math.max(1, (width - gap * (index - first)) / sum)
    if (filled <= height) {
      // With this picture the row is too low, without it too high: the nearer one wins.
      const isNearerWithout = heightBefore / height < height / filled
      return isNearerWithout
        ? { first, end: index, height: heightBefore }
        : { first, end: index + 1, height: filled }
    }
    heightBefore = filled
  }
  return { first, end: aspects.length, height }
}

/** `tiles` of them where `columns` would fit. */
export function evenRow(tiles: number, columns: number): Row {
  return { middles: Array.from({ length: tiles }, (_, column) => (column + 0.5) / columns) }
}

/** Tiles of these widths, with a gap between them, in a row `width` wide. */
export function rowOfWidths(widths: number[], gap: number, width: number): Row {
  let left = 0
  const middles = widths.map((tile) => {
    const middle = left + tile / 2
    left += tile + gap
    return middle / width
  })
  return { middles }
}

/**
 * Where an arrow key leads from `from`. Rows of different widths are matched by position on
 * screen, so Down from the third of five cards lands on the poster below it.
 */
export function step(rows: Row[], from: Spot, direction: Direction): Spot | null {
  const here = rows[from.row]
  if (!here) return null
  if (direction === 'left' && from.column > 0) return { row: from.row, column: from.column - 1 }
  if (direction === 'right' && from.column + 1 < here.middles.length) {
    return { row: from.row, column: from.column + 1 }
  }

  const goesBack = direction === 'left' || direction === 'up'
  const row = goesBack ? rowBefore(rows, from.row) : rowAfter(rows, from.row)
  const there = rows[row]
  if (!there) return null
  if (direction === 'left') return { row, column: there.middles.length - 1 }
  if (direction === 'right') return { row, column: 0 }
  return { row, column: nearestColumn(here, from.column, there) }
}

function rowBefore(rows: Row[], before: number): number {
  return rows.slice(0, before).findLastIndex((row) => row.middles.length > 0)
}

function rowAfter(rows: Row[], after: number): number {
  return rows.findIndex((row, index) => index > after && row.middles.length > 0)
}

/** `to` has tiles. Between two that are equally near, the right one is taken. */
function nearestColumn(from: Row, column: number, to: Row): number {
  const distances = to.middles.map((middle) => Math.abs(middle - from.middles[column]!))
  return distances.lastIndexOf(Math.min(...distances))
}
