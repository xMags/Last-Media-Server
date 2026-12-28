import { useLayoutEffect, useRef, useState } from 'react'
import type { MetaCandidate } from '../api/types'
import { Button } from '../controls/buttons'
import { Tile } from '../controls/Tile'
import { fitTiles } from '../library/grid'
import { TILE_GAP, tileHeight } from '../library/plan'
import type { ChosenTitle } from './NamingForm'
import type { Results } from './useCandidates'

const SMALLEST_POSTER = 150

interface CandidatesProps {
  results: Results
  isLocked: boolean
  onChoose: (title: ChosenTitle) => void
  onRetry: () => void
}

/**
 * One row, always as high as with posters, so the field below stays where it is while typing.
 * A better title or an ID finds what isn't in it.
 */
export function Candidates(props: CandidatesProps) {
  const row = useRef<HTMLDivElement>(null)
  const [width, setWidth] = useState(0)
  const fit = fitTiles(width, SMALLEST_POSTER, TILE_GAP)

  useLayoutEffect(() => {
    if (!row.current) return
    const observer = new ResizeObserver(([entry]) => setWidth(entry?.contentRect.width ?? 0))
    setWidth(row.current.clientWidth)
    observer.observe(row.current)
    return () => observer.disconnect()
  }, [])

  return (
    <div
      ref={row}
      className={props.isLocked ? 'candidates locked' : 'candidates'}
      style={{ height: tileHeight('poster', fit.tileWidth) }}
    >
      {width > 0 && <Choices {...props} columns={fit.columns} tileWidth={fit.tileWidth} />}
    </div>
  )
}

function Choices({ results, isLocked, onChoose, onRetry, columns, tileWidth }: CandidatesProps & {
  columns: number
  tileWidth: number
}) {
  if (results.kind === 'searching') return null
  if (results.kind === 'id') {
    return (
      <Button look="main" type="submit" disabled={isLocked}>
        Use {results.id}
      </Button>
    )
  }
  if (results.kind === 'failed') {
    return (
      <div className="candidates-problem">
        <p>{results.problem}</p>
        <Button onClick={onRetry}>Try again</Button>
      </div>
    )
  }
  if (results.candidates.length === 0) {
    return (
      <p>
        Nothing found for “{results.words}”. Try a shorter title, or the title's IMDb ID.
      </p>
    )
  }
  return (
    <div className="tiles">
      {results.candidates.slice(0, columns).map((candidate: MetaCandidate) => (
        <Tile
          key={candidate.imdbId}
          name={candidate.name}
          line={candidate.year?.toString() ?? ''}
          picture={candidate.picture ?? null}
          shape="poster"
          width={tileWidth}
          disabled={isLocked}
          onClick={() => onChoose(candidate)}
        />
      ))}
    </div>
  )
}
