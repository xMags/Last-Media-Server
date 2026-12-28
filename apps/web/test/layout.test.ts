import { describe, expect, it } from 'vitest'
import { type Direction, fitTiles, rowsFor, step } from '../src/library/grid'
import { type Content, extent, planPage, positionAt, spotOf, visibleRows } from '../src/library/plan'

describe('grid', () => {
  it('fills the row', () => {
    const fit = fitTiles(1216, 164, 20)
    expect(fit.columns).toBe(6)
    expect(fit.tileWidth * 6 + 100).toBeCloseTo(1216)
    expect(rowsFor(13, fit)).toBe(3)
    expect(fitTiles(50, 164, 20).columns).toBe(1)
  })

  it('moves between rows of different widths', () => {
    const rows = [
      { tiles: 3, columns: 5 },
      { tiles: 0, columns: 1 },
      { tiles: 7, columns: 7 },
      { tiles: 2, columns: 7 },
    ]
    const go = (row: number, column: number, direction: Direction) => {
      const spot = step(rows, { row, column }, direction)
      return spot && [spot.row, spot.column]
    }
    expect(go(0, 2, 'down')).toEqual([2, 3])
    expect(go(2, 6, 'up')).toEqual([0, 2])
    expect(go(2, 6, 'down')).toEqual([3, 1])
    expect(go(0, 2, 'right')).toEqual([2, 0])
    expect(go(2, 0, 'left')).toEqual([0, 2])
    expect(go(0, 0, 'up')).toBeNull()
    expect(go(3, 1, 'right')).toBeNull()
  })
})

describe('plan', () => {
  const content: Content = {
    shelf: 'films',
    isList: false,
    sizeStep: 2,
    titles: 40,
    watching: 0,
    width: 1216,
    isNarrow: false,
  }

  it('knows every height in advance', () => {
    const plan = planPage({ ...content, titles: 13, watching: 7 })
    expect([plan.rows, plan.shownCards]).toEqual([3, 4])
    expect(plan.keyRows.map((row) => row.tiles)).toEqual([4, 6, 6, 1])
    expect(plan.height).toBe(plan.titlesTop + 3 * plan.rowHeight + 48)
  })

  it('leaves room to say that there is nothing', () => {
    const plan = planPage({ ...content, isList: true, titles: 0 })
    expect([plan.rows, plan.height]).toEqual([0, 12 + 46 + 200 + 48])
  })

  it('finds a title again', () => {
    for (const plan of [planPage(content), planPage({ ...content, isList: true, watching: 3 })]) {
      const spot = spotOf(plan, 17)
      expect(positionAt(plan, spot)).toBe(17)
      expect(extent(plan, spot.row).top).toBe(plan.titlesTop + (spot.row - 1) * plan.rowHeight)
    }
  })

  it('draws only the rows on screen', () => {
    const plan = planPage({ ...content, titles: 10_000 })
    const middle = plan.titlesTop + 100 * plan.rowHeight
    expect(visibleRows(plan, middle, middle + 900, 2)).toEqual({ first: 98, end: 105 })
    expect(visibleRows(plan, 0, 900, 2).first).toBe(0)
    expect(visibleRows(plan, plan.height, plan.height + 900, 2).end).toBe(plan.rows)
  })
})
