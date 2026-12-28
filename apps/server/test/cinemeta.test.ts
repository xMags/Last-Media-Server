import { describe, expect, it } from 'vitest'
import { silentLogger } from '../src/log.js'
import { normalizeTitle } from '../src/library/parse.js'
import { createCinemeta, pickCandidate } from '../src/metadata/cinemeta.js'

const SHOW = { id: 'tt2222222', name: 'Harbour Lights', releaseInfo: '2019-2021' }

/** The catalogue, answering every request with the same JSON. */
const catalogueAnswering = (answer: unknown) => createCinemeta(silentLogger, async () => Response.json(answer))

describe('Cinemeta answers', () => {
  it('keeps a show when an episode has no air date', async () => {
    const videos = [
      { season: 1, episode: 1, name: 'Low Tide', released: '2019-03-01T00:00:00.000Z' },
      { season: 0, episode: 1, name: 'Unaired Pilot', released: null },
    ]
    const show = await catalogueAnswering({ meta: { ...SHOW, videos } }).get('show', SHOW.id)

    expect(show?.name).toBe('Harbour Lights')
    expect(show?.episodes.map((e) => [e.name, e.released])).toEqual([
      ['Low Tide', '2019-03-01T00:00:00.000Z'],
      ['Unaired Pilot', null],
    ])
  })

  it('reads an empty detail as missing', async () => {
    const empty = { poster: null, description: null, background: null, genres: null, videos: null }
    const show = await catalogueAnswering({ meta: { ...SHOW, ...empty } }).get('show', SHOW.id)

    expect(show).toMatchObject({ poster: null, overview: null, background: null, genres: [], episodes: [] })
  })

  it('leaves out an episode whose season or number is empty', async () => {
    const videos = [
      { season: null, episode: 1, name: 'No season' },
      { season: 1, episode: null, number: null, name: 'No number' },
      { season: 1, episode: null, number: 2, name: 'High Tide' },
    ]
    const show = await catalogueAnswering({ meta: { ...SHOW, videos } }).get('show', SHOW.id)

    expect(show?.episodes.map((e) => [e.season, e.episode, e.name])).toEqual([[1, 2, 'High Tide']])
  })

  it('keeps every search result when one has no poster or year', async () => {
    const metas = [{ ...SHOW, poster: null, releaseInfo: null }, { id: 'tt3333333', name: 'Harbour Nights', year: 2020 }]
    const found = await catalogueAnswering({ metas }).search('show', 'harbour')

    expect(found.map((c) => [c.name, c.year])).toEqual([['Harbour Lights', null], ['Harbour Nights', 2020]])
  })
})

describe('picking a film by the name of its file', () => {
  type Film = [name: string, year: number]
  const pick = (title: string, year: number | null, films: Film[]) => {
    const candidates = films.map(([name, made], i) => ({ imdbId: `tt100000${i}`, type: 'movie' as const, name, year: made, poster: null }))
    const picked = pickCandidate(candidates, normalizeTitle(title), year, normalizeTitle)
    return picked && [picked.name, picked.year]
  }

  it('takes other spellings of the same title from the same year', () => {
    expect(pick('Harbour 2', 2023, [['Harbour II', 2023], ['Harbour', 2020]])).toEqual(['Harbour II', 2023])
    expect(pick('Lanternman Way Home', 2021, [['Lantern-Man: Way Home', 2021], ['Lantern-Man: Way Home Premiere!', 2021]])).toEqual(['Lantern-Man: Way Home', 2021])
    expect(pick('Xriders', 2000, [['X-Riders', 2000]])).toEqual(['X-Riders', 2000])
  })

  it('prefers the title as it is written', () => {
    expect(pick('Harbour 2', 2023, [['Harbour II', 2023], ['Harbour 2', 2023]])).toEqual(['Harbour 2', 2023])
  })

  it('leaves it open when the spelling is all there is', () => {
    expect(pick('Harbour 2', null, [['Harbour II', 2023]])).toBeNull()
    expect(pick('Harbour 2', 2022, [['Harbour II', 2023]])).toBeNull()
    expect(pick('Harbour 2', 2023, [['Harbour II', 2023], ['Har Bour 2', 2023]])).toBeNull()
    expect(pick('Harbour 2', 2023, [['Harbour III', 2023]])).toBeNull()
  })
})
