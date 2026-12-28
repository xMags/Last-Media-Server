import { useMemo, useRef } from 'react'
import { usePage, usePageWidth } from '../app/page'
import { type Plan, planPage } from '../library/plan'
import { SHELF_NAMES, type Shelf, type Title } from '../library/titles'
import { watchingLine, watchingShare } from '../library/words'
import { Tile } from '../controls/Tile'
import { openTitle } from '../titles/open'
import { resume } from '../titles/play'
import { type Arranged, useArranged } from './arranged'
import { Heading } from './Heading'
import { TitleList } from './List'
import { Notice } from './Notice'
import { titleTile, useTileKeys, watchingTile } from './useTileKeys'
import { useVisibleRows } from './useVisibleRows'

export interface TileKeys {
  /** The one tile the Tab key stops at. */
  current: string | null
  moveTo: (tile: string) => void
}

/** One part of the library as a wall or a list, with what is being watched above. */
export function Browse({ shelf }: { shelf: Shelf }) {
  usePage(SHELF_NAMES[shelf])
  const page = useRef<HTMLDivElement>(null)
  const arranged = useArranged(shelf)
  const plan = usePlan(arranged)
  const rows = useVisibleRows(plan, page)
  const keys = useTileKeys(arranged, plan, page)

  const { titles, view } = arranged
  const first = rows.first * plan.fit.columns
  const shown = titles.slice(first, rows.end * plan.fit.columns)
  const isDrawn = shown.some((title) => titleTile(title.id) === keys.current)
  const isOnCard = keys.current?.startsWith(watchingTile('')) && plan.shownCards > 0
  // The Tab key needs a tile that exists, also when the last one is scrolled out of sight.
  const fallback = plan.shownCards > 0 ? null : shown[0] && titleTile(shown[0].id)
  const reachable = { ...keys, current: isDrawn || isOnCard ? keys.current : (fallback ?? null) }

  return (
    <div ref={page} className="browse" style={{ height: plan.height }}>
      {plan.shownCards > 0 && <Watching arranged={arranged} plan={plan} keys={reachable} />}
      <Heading arranged={arranged} top={plan.headingTop} />
      {titles.length === 0 && <Notice shelf={shelf} top={plan.titlesTop} />}
      {titles.length > 0 && view.isList && (
        <TitleList arranged={arranged} plan={plan} keys={reachable} titles={shown} first={first} />
      )}
      {titles.length > 0 && !view.isList && (
        <Wall plan={plan} keys={reachable} titles={shown} firstRow={rows.first} />
      )}
    </div>
  )
}

function usePlan({ shelf, view, titles, watching }: Arranged): Plan {
  const { width, isNarrow } = usePageWidth()
  const { isList, sizeStep } = view
  const counts = { titles: titles.length, watching: watching.length }
  return useMemo(
    () => planPage({ shelf, isList, sizeStep, width, isNarrow, ...counts }),
    [shelf, isList, sizeStep, width, isNarrow, counts.titles, counts.watching],
  )
}

function Watching({ arranged, plan, keys }: { arranged: Arranged; plan: Plan; keys: TileKeys }) {
  const cards = arranged.watching.slice(0, plan.shownCards)
  const firstCard = cards[0] && watchingTile(cards[0].titleId)
  return (
    <section className="browse-watching" style={{ top: plan.watchingTop }} aria-label="Continue watching">
      <h2>Continue watching</h2>
      <div className="tiles" data-tiles>
        {cards.map((item) => {
          const tile = watchingTile(item.titleId)
          return (
            <Tile
              key={tile}
              id={tile}
              name={item.name}
              line={watchingLine(item)}
              picture={item.picture}
              shape="wide"
              width={plan.cards.tileWidth}
              progress={watchingShare(item.progress)}
              tabIndex={tile === (keys.current ?? firstCard) ? 0 : -1}
              onFocus={() => keys.moveTo(tile)}
              onClick={() => resume(item)}
            />
          )
        })}
      </div>
    </section>
  )
}

interface WallProps {
  plan: Plan
  keys: TileKeys
  titles: Title[]
  firstRow: number
}

function Wall({ plan, keys, titles, firstRow }: WallProps) {
  const { columns, tileWidth } = plan.fit
  const rows = Array.from({ length: Math.ceil(titles.length / columns) }, (_, index) => index)
  return (
    <div data-tiles>
      {rows.map((row) => (
        <div
          key={firstRow + row}
          className="browse-row tiles"
          style={{ top: plan.titlesTop + (firstRow + row) * plan.rowHeight }}
        >
          {titles.slice(row * columns, (row + 1) * columns).map((title) => {
            const tile = titleTile(title.id)
            return (
              <Tile
                key={title.id}
                id={tile}
                name={title.name}
                line={title.caption}
                picture={title.picture}
                shape={plan.shape}
                width={tileWidth}
                tabIndex={tile === keys.current ? 0 : -1}
                onFocus={() => keys.moveTo(tile)}
                onClick={() => void openTitle(title)}
              />
            )
          })}
        </div>
      ))}
    </div>
  )
}
