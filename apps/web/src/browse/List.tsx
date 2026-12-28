import type { CSSProperties } from 'react'
import { Artwork } from '../controls/Artwork'
import { DownIcon, UpIcon } from '../controls/icons'
import { LIST_HEADER, type Plan, type Shape } from '../library/plan'
import { SORT_LABELS, type Sort, isDescending } from '../library/sort'
import { SHELF_NAMES, type Shelf, type Title } from '../library/titles'
import { clipLength, length, size, spokenLine } from '../library/words'
import { changeShelfView } from '../state/preferences'
import { openTitle } from '../titles/open'
import type { Arranged } from './arranged'
import type { TileKeys } from './Browse'
import { titleTile } from './useTileKeys'

const PICTURE_WIDTHS: Record<Shape, number> = { poster: 28, cover: 40, wide: 72 }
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
  const pictureWidth = PICTURE_WIDTHS[plan.shape]
  const columns = arranged.shelf === 'videos' ? 'list-columns of-videos' : 'list-columns'
  const style = { '--picture': `${pictureWidth + CELL_SIDES}px`, top: plan.titlesTop - LIST_HEADER }
  return (
    <div className="list-frame" style={style as CSSProperties} role="group" aria-label={SHELF_NAMES[arranged.shelf]} data-tiles>
      <ListHeader shelf={arranged.shelf} sort={arranged.view.sort} columns={columns} />
      {titles.map((title, index) => {
        const tile = titleTile(title.id)
        return (
          <button
            key={title.id}
            id={tile}
            type="button"
            className={`list-row ${columns}`}
            style={{ top: LIST_HEADER + plan.rows[first + index]!.top - plan.titlesTop }}
            aria-label={labelOf(title)}
            tabIndex={tile === keys.current ? 0 : -1}
            onFocus={() => keys.moveTo(tile)}
            onClick={() => void openTitle(title)}
          >
            <span>
              <Artwork
                address={title.picture}
                name={title.name}
                shape={plan.shape}
                width={pictureWidth}
                isWhole={title.shelf === 'videos'}
              />
            </span>
            <span className="name cut">{title.name}</span>
            <span className="by cut">{title.by}</span>
            <span className="year">{title.year}</span>
            <span className="length">{lengthOf(title)}</span>
            <span className="format cut">{title.format}</span>
            <span className="size">{size(title.sizeBytes)}</span>
          </button>
        )
      })}
    </div>
  )
}

function labelOf(title: Title): string {
  const { name, by, year, format, sizeBytes } = title
  return spokenLine([name, by, year?.toString(), lengthOf(title), format, size(sizeBytes)])
}

function lengthOf({ shelf, durationSec }: Title): string | null {
  if (durationSec === null) return null
  return shelf === 'videos' ? clipLength(durationSec) : length(durationSec)
}

interface ListHeaderProps {
  shelf: Shelf
  sort: Sort
  columns: string
}

function ListHeader({ shelf, sort, columns }: ListHeaderProps) {
  const isMusic = shelf === 'music'
  const heading = (by: Sort) => <SortHeading shelf={shelf} by={by} isActive={by === sort} />
  return (
    <div className={`list-header ${columns}`}>
      <span />
      <span>{heading('title')}</span>
      <span className="by">{isMusic ? 'Artist' : 'Genre'}</span>
      <span className="year">{heading('year')}</span>
      <span className="length">Length</span>
      <span className="format">{isMusic ? 'Format' : 'Picture'}</span>
      <span className="size">{heading('size')}</span>
    </div>
  )
}

function SortHeading({ shelf, by, isActive }: { shelf: Shelf; by: Sort; isActive: boolean }) {
  const Arrow = isDescending(by) ? DownIcon : UpIcon
  const name = SORT_LABELS[by].toLowerCase()
  const order = isDescending(by) ? 'descending' : 'ascending'
  return (
    <button
      type="button"
      className={isActive ? 'sort-heading active' : 'sort-heading'}
      aria-label={isActive ? `Sorted by ${name}, ${order}` : `Sort by ${name}`}
      onClick={() => changeShelfView(shelf, { sort: by })}
    >
      {SORT_LABELS[by]}
      {isActive && <Arrow size={10} />}
    </button>
  )
}
