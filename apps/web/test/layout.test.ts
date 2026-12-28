import { describe, expect, it } from 'vitest'
import { type Direction, evenRow, fillRows, fitTiles, rowOfWidths, rowsFor, step } from '../src/library/grid'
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
      evenRow(3, 5),
      evenRow(0, 1),
      evenRow(7, 7),
      evenRow(2, 7),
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

describe('rows of videos', () => {
  const [WIDE, UPRIGHT] = [16 / 9, 9 / 16]

  it('give pictures their own shapes in full rows', () => {
    const aspects = [WIDE, UPRIGHT, WIDE, UPRIGHT, UPRIGHT, WIDE, WIDE, UPRIGHT]
    const rows = fillRows(aspects, 1216, 213, 20)
    expect(rows[0]).toMatchObject({ first: 0, end: 5 })
    for (const { first, end, height } of rows.slice(0, -1)) {
      const widths = aspects.slice(first, end).reduce((sum, aspect) => sum + aspect * height, 0)
      expect(widths + 20 * (end - first - 1)).toBeCloseTo(1216)
      expect(height).toBeGreaterThan(150)
      expect(height).toBeLessThan(300)
    }
    expect(rows.at(-1)).toMatchObject({ end: 8, height: 213 })
    // One picture that is wider than the page still gets a row.
    expect(fillRows([WIDE], 160, 213, 20)[0]!.height).toBeCloseTo(90)
    expect(fillRows([], 1216, 213, 20)).toEqual([])
  })

  it('lead to the picture below by place', () => {
    const rows = [rowOfWidths([100, 300, 100], 0, 500), rowOfWidths([300, 100], 0, 500)]
    expect(step(rows, { row: 0, column: 0 }, 'down')).toEqual({ row: 1, column: 0 })
    expect(step(rows, { row: 0, column: 2 }, 'down')).toEqual({ row: 1, column: 1 })
  })

  it('are used for the videos of the library only', () => {
    const page = { isList: false, sizeStep: 2, watching: 0, width: 1216, isNarrow: false }
    const titles = [0.563, null, 1, 0.1, 1.778, 0.5]
    const plan = planPage({ ...page, shelf: 'videos', titles })
    expect(plan.pictures.map((picture) => picture.aspect)).toEqual([0.563, 16 / 9, 1, 0.45, 1.778, 0.5])
    expect(positionAt(plan, spotOf(plan, 5))).toBe(5)
    expect(new Set(planPage({ ...page, shelf: 'films', titles }).pictures.map(({ aspect }) => aspect)).size).toBe(1)
  })
})

describe('plan', () => {
  const unknown = (count: number) => Array.from({ length: count }, () => null)
  const content: Content = {
    shelf: 'films',
    isList: false,
    sizeStep: 2,
    titles: unknown(40),
    watching: 0,
    width: 1216,
    isNarrow: false,
  }

  it('knows every height in advance', () => {
    const plan = planPage({ ...content, titles: unknown(13), watching: 7 })
    expect([plan.rows.length, plan.shownCards]).toEqual([3, 4])
    expect(plan.keyRows.map((row) => row.middles.length)).toEqual([4, 6, 6, 1])
    expect(plan.height).toBe(plan.titlesTop + 3 * plan.rows[0]!.height + 48)
  })

  it('leaves room to say that there is nothing', () => {
    const plan = planPage({ ...content, isList: true, titles: [] })
    expect([plan.rows.length, plan.height]).toEqual([0, 12 + 46 + 200 + 48])
  })

  it('finds a title again', () => {
    for (const plan of [planPage(content), planPage({ ...content, isList: true, watching: 3 })]) {
      const spot = spotOf(plan, 17)
      expect(positionAt(plan, spot)).toBe(17)
      expect(extent(plan, spot.row).top).toBe(plan.titlesTop + (spot.row - 1) * plan.rows[0]!.height)
    }
  })

  it('draws only the rows on screen', () => {
    const plan = planPage({ ...content, titles: unknown(10_000) })
    const middle = plan.rows[100]!.top
    expect(visibleRows(plan, middle, middle + 900, 2)).toEqual({ first: 98, end: 105 })
    expect(visibleRows(plan, 0, 900, 2).first).toBe(0)
    expect(visibleRows(plan, plan.height, plan.height + 900, 2).end).toBe(plan.rows.length)
  })
})
