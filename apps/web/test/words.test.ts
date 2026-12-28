import { describe, expect, it } from 'vitest'
import type { Episode, WatchingItem } from '../src/api/types'
import { upcomingDay, when } from '../src/library/dates'
import { episodeRows, rowName, rowNumbers } from '../src/library/episodes'
import { count, episodeCount, filesNeedAName, length, size, clipLength, timeLeft, watchingLine } from '../src/library/words'

const progress = (positionSec: number, watched = false) => ({ positionSec, durationSec: 3000, watched })

describe('words', () => {
  it.each([
    [0, '0'],
    [1, '1 KB'],
    [999_999, '1000 KB'],
    [45_600_000, '46 MB'],
    [61_249_000_000, '61.2 GB'],
    [678_400_000_000, '678 GB'],
    [1_440_000_000_000, '1.4 TB'],
  ])('writes the size %d', (bytes, text) => expect(size(bytes)).toBe(text))

  it('writes lengths', () => {
    expect([9180, 7200, 10, 3599].map(length)).toEqual(['2 h 33 min', '2 h', '1 min', '1 h'])
    expect([185, 3725].map(clipLength)).toEqual(['3:05', '1:02:05'])
  })

  it('writes counts', () => {
    expect([33, 12_480, 100_000].map(count)).toEqual(['33', '12,480', '100,000'])
    expect(episodeCount({ held: 8, aired: 12 })).toBe('8 of 12 episodes')
    expect(episodeCount({ held: 1, aired: 1 })).toBe('1 episode')
    expect([1, 3].map(filesNeedAName)).toEqual(['1 file needs a name', '3 files need a name'])
  })

  it('tells what is left', () => {
    expect(timeLeft(progress(600))).toBe('40 min left')
    expect(timeLeft(progress(0))).toBeNull()
    expect(timeLeft(progress(600, true))).toBeNull()
  })

  it('describes what is being watched', () => {
    const episode = { season: 2, number: 6, name: 'The Licorice Kid', severalSeasons: false }
    const item: WatchingItem = {
      kind: 'show',
      isVideo: false,
      titleId: 'a',
      playId: 'b',
      fileId: null,
      name: 'Northbound',
      episode,
      progress: null,
      picture: null,
    }
    const several = { ...episode, severalSeasons: true }
    expect(watchingLine(item)).toBe('Episode 6 · The Licorice Kid')
    expect(watchingLine({ ...item, progress: progress(600), episode: several })).toBe('S2 E6 · 40 min left')
    expect(watchingLine({ ...item, progress: progress(600), episode: null })).toBe('40 min left')
  })
})

describe('episodes', () => {
  const episode = (number: number, held: boolean, positionSec = 0, watched = false): Episode => ({
    number,
    playId: `tt1:1:${number}`,
    fileId: null,
    name: null,
    overview: null,
    durationSec: 1800,
    picture: null,
    held,
    progress: watched || positionSec > 0 ? { positionSec, durationSec: 1800, watched } : null,
  })

  it('draws gaps together', () => {
    const episodes = [
      episode(1, true, 0, true),
      episode(2, false),
      episode(3, false),
      episode(5, false),
      episode(6, true, 540),
      episode(7, true),
      episode(8, true),
    ]
    const rows = episodeRows({ number: 1, episodes }, { season: 1, episode: 7 })
    expect(rows.map(rowNumbers)).toEqual(['1', '2–3', '5', '6', '7', '8'])
    expect(rowName(rows[1]!)).toBe('2 episodes not in your folders')
    expect(rowName(rows[2]!)).toBe('Not in your folders')
    expect(rowName(rows[4]!)).toBe('Episode 7')
    const states = rows.flatMap((row) => (row.kind === 'held' ? [row.state.text] : []))
    expect(states).toEqual(['Watched', '21 min left', 'Next', ''])
  })

  it('marks next only in its own season', () => {
    const rows = episodeRows({ number: 2, episodes: [episode(7, true)] }, { season: 1, episode: 7 })
    expect(rows[0]).toMatchObject({ state: { kind: 'unwatched' } })
  })
})

describe('dates', () => {
  const now = new Date(2026, 4, 20, 15, 0)
  const at = (day: number, hour = 12) => new Date(2026, 4, day, hour).toISOString()

  it('looks back', () => {
    const texts = [at(20, 9), at(19), at(17), at(1)].map((iso) => when(iso, now))
    expect(texts).toEqual(['09:00', 'Yesterday', '3 days ago', '1 May'])
    expect(when(null, now)).toBe('Never')
    expect(when(now.toISOString(), now)).toBe('Just now')
  })

  it('looks ahead', () => {
    expect([at(20, 23), at(22), at(30)].map((iso) => upcomingDay(iso, now))).toEqual(['today', 'Friday', '30 May'])
  })
})
