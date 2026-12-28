import type { Episode, Season } from '../api/types'
import { Artwork } from '../controls/Artwork'
import {
  type EpisodeRow,
  type NextEpisode,
  episodeRows,
  rowTitle,
  seasonName,
} from '../library/episodes'
import { length, spokenLine, watchingShare } from '../library/words'
import { useIsAway } from '../state/session'

interface EpisodeListProps {
  season: Season
  next: NextEpisode | null
  onPlay: (episode: Episode) => void
}

/** The episodes of a season, one below the other. */
export function EpisodeList({ season, next, onPlay }: EpisodeListProps) {
  // A season without any pictures doesn't keep room for them.
  const hasPictures = season.episodes.some((episode) => episode.held && episode.picture)
  return (
    <ul className={hasPictures ? 'episodes with-pictures' : 'episodes'} aria-label={seasonName(season.number)}>
      {episodeRows(season, next).map((row) => (
        <li key={rowTitle(row)}>
          {row.kind === 'missing' ? (
            <p className="episode missing">{rowTitle(row)}</p>
          ) : (
            <HeldEpisode row={row} hasPictures={hasPictures} onPlay={onPlay} />
          )}
        </li>
      ))}
    </ul>
  )
}

interface HeldEpisodeProps {
  row: Extract<EpisodeRow, { kind: 'held' }>
  hasPictures: boolean
  onPlay: (episode: Episode) => void
}

function HeldEpisode({ row, hasPictures, onPlay }: HeldEpisodeProps) {
  const isAway = useIsAway()
  const { episode, state } = row
  const title = rowTitle(row)
  const duration = episode.durationSec === null ? null : length(episode.durationSec)
  const watched = watchingShare(episode.progress)
  const isNext = state.kind === 'next' || state.kind === 'started'
  return (
    <button
      type="button"
      className="episode"
      aria-label={`Play ${spokenLine([title, state.text, duration])}`}
      disabled={isAway}
      onClick={() => onPlay(episode)}
    >
      {hasPictures && (
        <Artwork address={episode.picture} name={title} shape="wide">
          {watched !== null && (
            <span className="progress">
              <span style={{ width: `${watched * 100}%` }} />
            </span>
          )}
        </Artwork>
      )}
      <span className="episode-about">
        <span className="episode-title cut">{title}</span>
        {episode.overview && <span className="episode-overview">{episode.overview}</span>}
      </span>
      <span className="episode-state">
        <span>{duration}</span>
        {state.text && <span className={isNext ? 'strong' : undefined}>{state.text}</span>}
      </span>
    </button>
  )
}
