import type { CSSProperties } from 'react'
import { Artwork } from '../controls/Artwork'
import { DownIcon, UpIcon } from '../controls/icons'
import { LIST_HEADER, type Plan } from '../library/plan'
import { SORT_LABELS, type Sort, isDescending } from '../library/sort'
import type { Shelf, Title } from '../library/titles'
import { length, size } from '../library/words'
import { changeShelfView } from '../state/preferences'
import { openTitle } from '../titles/open'
import type { Arranged } from './arranged'
import type { TileKeys } from './Browse'
import { titleTile } from './useTileKeys'

const POSTER_WIDTH = 28
const COVER_WIDTH = 40
/** On both sides of a cell. */
const CELL_SIDES = 24

interface TitleListProps {
  arranged: Arranged
  plan: Plan
  keys: TileKeys
  /** The ones on screen, from position `first`. */
  titles: Title[]
  first: number
}

/** The library as a table. */
export function TitleList({ arranged, plan, keys, titles, first }: TitleListProps) {
  const pictureWidth = plan.shape === 'cover' ? COVER_WIDTH : POSTER_WIDTH
  const style = { '--picture': `${pictureWidth + CELL_SIDES}px`, top: plan.titlesTop - LIST_HEADER }
  return (
    <div className="list-frame" style={style as CSSProperties} data-tiles>
      <ListHeader shelf={arranged.shelf} sort={arranged.view.sort} />
      {titles.map((title, index) => {
        const tile = titleTile(title.id)
        return (
          <button
            key={title.id}
            id={tile}
            type="button"
            className="list-row list-columns"
            style={{ top: LIST_HEADER + (first + index) * plan.rowHeight }}
            aria-label={title.name}
            tabIndex={tile === keys.current ? 0 : -1}
            onFocus={() => keys.moveTo(tile)}
            onClick={() => void openTitle(title)}
          >
            <span>
              <Artwork address={title.picture} name={title.name} shape={plan.shape} width={pictureWidth} />
            </span>
            <span className="name cut">{title.name}</span>
            <span className="by cut">{title.by}</span>
            <span>{title.year}</span>
            <span className="length">{title.durationSec !== null && length(title.durationSec)}</span>
            <span className="format cut">{title.format}</span>
            <span className="size">{size(title.sizeBytes)}</span>
          </button>
        )
      })}
    </div>
  )
}

function ListHeader({ shelf, sort }: { shelf: Shelf; sort: Sort }) {
  const isMusic = shelf === 'music'
  const heading = (by: Sort) => <SortHeading shelf={shelf} by={by} isActive={by === sort} />
  return (
    <div className="list-header list-columns">
      <span />
      <span>{heading('title')}</span>
      <span className="by">{isMusic ? 'Artist' : 'Genre'}</span>
      <span>{heading('year')}</span>
      <span className="length">Length</span>
      <span className="format">{isMusic ? 'Format' : 'Picture'}</span>
      <span className="size">{heading('size')}</span>
    </div>
  )
}

function SortHeading({ shelf, by, isActive }: { shelf: Shelf; by: Sort; isActive: boolean }) {
  const Arrow = isDescending(by) ? DownIcon : UpIcon
  return (
    <button
      type="button"
      className="sort-heading"
      aria-label={`Sort by ${SORT_LABELS[by].toLowerCase()}`}
      aria-pressed={isActive}
      onClick={() => changeShelfView(shelf, { sort: by })}
    >
      {SORT_LABELS[by]}
      {isActive && <Arrow size={10} />}
    </button>
  )
}
