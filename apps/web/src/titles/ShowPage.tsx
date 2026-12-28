import { useState } from 'react'
import type { Episode, ShowPage as Show } from '../api/types'
import { usePage } from '../app/page'
import { Button } from '../controls/buttons'
import { ChoiceBar } from '../controls/fields'
import { PlayIcon } from '../controls/icons'
import { Menu } from '../controls/Menu'
import { type EpisodeRow, episodeRows, rowName, rowNumbers, seasonName } from '../library/episodes'
import type { Title } from '../library/titles'
import { episodeLabel, joined, length, showLine, spokenLine, timeLeft } from '../library/words'
import { useIsAway } from '../state/session'
import { useDetails } from './details'
import { Hero } from './Hero'
import { detailsPath } from './open'
import { playEpisode } from './play'
import { useDarkPage, useListed } from './useTitle'

/** More than this don't fit side by side. */
const MOST_SEASONS_IN_BAR = 6

/** One show: its story, and the episodes of a season. */
export function ShowPage({ id }: { id: string }) {
  const listed = useListed('shows', id)
  const { page: show, problem } = useDetails<Show>(detailsPath('shows', id))
  const name = show?.name ?? listed?.name ?? ''
  usePage(name)
  useDarkPage(show?.poster ?? listed?.picture ?? null, show?.backdrop ?? null)

  return (
    <article>
      <Hero
        parent="/shows"
        parentName="Shows"
        name={name}
        line={show ? showLine(show) : lineOfListed(listed)}
        overview={show?.overview ?? null}
        actions={show && <Actions show={show} />}
      />
      <div className="under-hero seasons">
        {problem && <p>{problem}</p>}
        {show && <Seasons show={show} />}
      </div>
    </article>
  )
}

function lineOfListed(listed: Title | null): string {
  return listed ? joined([listed.year?.toString(), listed.by, listed.caption]) : ''
}

function Actions({ show }: { show: Show }) {
  const isAway = useIsAway()
  const next = nextEpisode(show)
  if (!next) return null

  const left = timeLeft(next.episode.progress)
  const label = episodeLabel(next.season, next.episode.number, show.seasons.length > 1)
  return (
    <>
      <Button look="main" isLarge onClick={() => play(next.episode)} disabled={isAway}>
        <PlayIcon />
        {left ? 'Resume in Halo' : 'Play in Halo'}
      </Button>
      <span className="hero-aside">{joined([label, left])}</span>
    </>
  )
}

function Seasons({ show }: { show: Show }) {
  // Opens on the season the person is in. A season they picked stays.
  const [picked, setPicked] = useState<number | null>(null)
  const { seasons, next } = show
  const wanted = picked ?? next?.season
  const season = seasons.find(({ number }) => number === wanted) ?? seasons[0]
  if (!season) return null

  const choices = seasons.map(({ number }) => ({ value: number, name: seasonName(number) }))
  const picker = { label: 'Season', choices, value: season.number, onChange: setPicked }
  return (
    <>
      {seasons.length > MOST_SEASONS_IN_BAR && <Menu {...picker} />}
      {seasons.length > 1 && seasons.length <= MOST_SEASONS_IN_BAR && <ChoiceBar {...picker} />}
      <section className="flat-table episodes" aria-label={seasonName(season.number)}>
        <table>
          <tbody>
            {episodeRows(season, next).map((row) => (
              <EpisodeLine key={rowNumbers(row)} row={row} />
            ))}
          </tbody>
        </table>
      </section>
    </>
  )
}

function EpisodeLine({ row }: { row: EpisodeRow }) {
  const isAway = useIsAway()
  if (row.kind === 'missing') {
    return (
      <tr className="missing">
        <td className="number">{rowNumbers(row)}</td>
        <td colSpan={3}>{rowName(row)}</td>
      </tr>
    )
  }

  const { episode, state } = row
  const duration = episode.durationSec === null ? null : length(episode.durationSec)
  const isNext = state.kind === 'next' || state.kind === 'started'
  return (
    <tr className={isNext ? 'playable next' : 'playable'}>
      <td className="number">{rowNumbers(row)}</td>
      <td className="strong">
        <button
          type="button"
          className="row-button"
          aria-label={`Play ${spokenLine([rowNumbers(row), rowName(row), state.text, duration])}`}
          disabled={isAway}
          onClick={() => play(episode)}
        >
          {rowName(row)}
        </button>
      </td>
      <td className="state right">{state.text}</td>
      <td className="length right">{duration}</td>
    </tr>
  )
}

function nextEpisode({ seasons, next }: Show): { season: number; episode: Episode } | null {
  const season = seasons.find(({ number }) => number === next?.season)
  const episode = season?.episodes.find(({ number }) => number === next?.episode)
  return season && episode ? { season: season.number, episode } : null
}

function play({ playId, fileId }: Episode) {
  playEpisode(playId, fileId)
}
