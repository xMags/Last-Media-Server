import { useMemo, useRef } from 'react'
import { usePage, usePageWidth } from '../app/page'
import { type Plan, type TitleRow, planPage } from '../library/plan'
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
  const shownRows = plan.rows.slice(rows.first, rows.end)
  const first = shownRows[0]?.first ?? 0
  const shown = titles.slice(first, shownRows.at(-1)?.end ?? 0)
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
        <Wall shelf={shelf} plan={plan} keys={reachable} titles={titles} rows={shownRows} />
      )}
    </div>
  )
}

function usePlan({ shelf, view, titles, watching }: Arranged): Plan {
  const { width, isNarrow } = usePageWidth()
  const { isList, sizeStep } = view
  return useMemo(() => {
    const aspects = titles.map((title) => title.aspect)
    return planPage({ shelf, isList, sizeStep, width, isNarrow, titles: aspects, watching: watching.length })
  }, [shelf, isList, sizeStep, width, isNarrow, titles, watching.length])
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
              isWhole={item.isVideo}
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
  shelf: Shelf
  plan: Plan
  keys: TileKeys
  titles: Title[]
  /** The ones on screen. */
  rows: TitleRow[]
}

function Wall({ shelf, plan, keys, titles, rows }: WallProps) {
  return (
    <div role="group" aria-label={SHELF_NAMES[shelf]} data-tiles>
      {rows.map((row) => (
        <div key={row.first} className="browse-row tiles" style={{ top: row.top }}>
          {titles.slice(row.first, row.end).map((title, column) => {
            const tile = titleTile(title.id)
            const picture = plan.pictures[row.first + column]!
            return (
              <Tile
                key={title.id}
                id={tile}
                name={title.name}
                line={title.caption}
                picture={title.picture}
                shape={plan.shape}
                aspect={picture.aspect}
                width={picture.width}
                hasShadow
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
