import { useState } from 'react'
import type { Episode, ShowPage as Show } from '../api/types'
import { usePage } from '../app/page'
import { Button } from '../controls/buttons'
import { ChoiceBar } from '../controls/fields'
import { PlayIcon } from '../controls/icons'
import { Menu } from '../controls/Menu'
import { seasonName } from '../library/episodes'
import type { Title } from '../library/titles'
import { episodeLabel, joined, showLine, timeLeft } from '../library/words'
import { useIsAway } from '../state/session'
import { useDetails } from './details'
import { EpisodeList } from './EpisodeList'
import { Hero, posterBeside } from './Hero'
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
  const poster = show?.poster ?? listed?.picture ?? null
  const backdrop = show?.backdrop ?? null
  useDarkPage(poster, backdrop)

  return (
    <article>
      <Hero
        parent="/shows"
        parentName="Shows"
        name={name}
        line={show ? showLine(show) : lineOfListed(listed)}
        overview={show?.overview ?? null}
        actions={show && <Actions show={show} />}
        picture={posterBeside(poster)}
        // Until the details arrived it isn't known whether there is one.
        isPictureBehind={show === null || backdrop !== null}
      />
      <div className="title-column under-hero seasons">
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
      <EpisodeList season={season} next={next} onPlay={play} />
    </>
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
