/** How tiles share the width of a row, without an empty band at its end. */
export interface Fit {
  columns: number
  tileWidth: number
}

/** A row the arrow keys can move through: `tiles` of them where `columns` would fit. */
export interface Row {
  tiles: number
  columns: number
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
 * Where an arrow key leads from `from`. Rows of different widths are matched by position on
 * screen, so Down from the third of five cards lands on the poster below it.
 */
export function step(rows: Row[], from: Spot, direction: Direction): Spot | null {
  const here = rows[from.row]
  if (!here) return null
  if (direction === 'left' && from.column > 0) return { row: from.row, column: from.column - 1 }
  if (direction === 'right' && from.column + 1 < here.tiles) {
    return { row: from.row, column: from.column + 1 }
  }

  const goesBack = direction === 'left' || direction === 'up'
  const row = goesBack ? rowBefore(rows, from.row) : rowAfter(rows, from.row)
  const there = rows[row]
  if (!there) return null
  if (direction === 'left') return { row, column: there.tiles - 1 }
  if (direction === 'right') return { row, column: 0 }
  return { row, column: nearestColumn(here, from.column, there) }
}

function rowBefore(rows: Row[], before: number): number {
  return rows.slice(0, before).findLastIndex((row) => row.tiles > 0)
}

function rowAfter(rows: Row[], after: number): number {
  return rows.findIndex((row, index) => index > after && row.tiles > 0)
}

function nearestColumn(from: Row, column: number, to: Row): number {
  const centre = (column + 0.5) / from.columns
  const nearest = Math.max(0, Math.round(centre * to.columns - 0.5))
  return Math.min(nearest, to.tiles - 1)
}
