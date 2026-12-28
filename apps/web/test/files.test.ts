import { describe, expect, it } from 'vitest'
import type { AttentionItem, FilmPage, LibraryKind } from '../src/api/types'
import { baseName, isInside, suggestedKind, suggestedName } from '../src/library/folders'
import { episodeNumber, fileOfFilm, titleSearch, waitingFile } from '../src/library/naming'

type Guess = NonNullable<AttentionItem['guess']>

const unnamed = (path: string, kind: LibraryKind, guess: Guess | null = null): AttentionItem => ({
  id: 'File1',
  path,
  sizeBytes: 700,
  library: { id: 'Library1', name: 'Library', kind },
  problem: null,
  guess,
})

describe('naming', () => {
  it('looks for what the server read from the name of a video', () => {
    const file = { id: 'File1', name: 'evening.mkv', folder: null, sizeBytes: 1, durationSec: null, picture: null, sound: [], subtitles: [] }
    const video: FilmPage = {
      id: 'Clip1', playId: 'lms:Clip1', name: 'evening', year: null, genres: [], overview: null, durationSec: null,
      poster: null, backdrop: null, progress: null, files: [file], findAs: { kind: 'show', name: 'Glass Coast', season: 2 },
    }
    expect(fileOfFilm(video)).toMatchObject({ kind: 'show', firstSearch: 'Glass Coast', season: 2, episode: null })
    expect(fileOfFilm({ ...video, findAs: null })).toMatchObject({ kind: 'movie', firstSearch: 'evening', season: null })
  })

  it('splits the folder from the name', () => {
    const file = waitingFile(unnamed('/media/films/new/some_film.2021.mkv', 'movies'))
    expect(file).toMatchObject({
      name: 'some_film.2021.mkv',
      folder: '/media/films/new',
      firstSearch: 'some film 2021',
      kind: 'movie',
    })
    const onWindows = waitingFile(unnamed('D:\\Films\\some_film.mkv', 'movies'))
    expect([onWindows.folder, onWindows.name]).toEqual(['D:\\Films', 'some_film.mkv'])
  })

  it('asks only for the episode when the show is known', () => {
    const isKnown = (imdbId: string | null, episode: number | null) => {
      const guess = { kind: 'show' as const, name: 'Northbound', year: null, imdbId, season: 2, episode }
      return waitingFile(unnamed('/media/tv/a.mkv', 'shows', guess)).knownTitle !== null
    }
    expect(isKnown('tt1000002', null)).toBe(true)
    expect(isKnown(null, null)).toBe(false)
    expect(isKnown('tt1000002', 3)).toBe(false)
  })

  it('knows an id from a title', () => {
    const search = (typed: string) => titleSearch(typed, 'Metropolis')
    expect(search(' tt0013427 ')).toEqual({ id: 'tt0013427' })
    expect(search('tt12')).toEqual({ words: 'tt12' })
    expect(search('ttitle123')).toEqual({ words: 'ttitle123' })
    expect(search('  ')).toEqual({ words: 'Metropolis' })
  })

  it('takes only numbers an episode can have', () => {
    expect(episodeNumber('0', ' 3 ')).toEqual({ season: 0, episode: 3 })
    const wrong = [['', '3'], ['1', ''], ['1', 'x'], ['1000', '1'], ['1', '-2'], ['1', '1.5']] as const
    for (const [season, episode] of wrong) expect(episodeNumber(season, episode)).toBeNull()
  })
})

describe('folders', () => {
  const counts = { videos: 0, audio: 0, episodes: 0, bytes: 0, complete: true }

  it('suggests what a library holds', () => {
    expect(suggestedKind({ ...counts, audio: 9, videos: 1 })).toBe('music')
    expect(suggestedKind({ ...counts, videos: 10, episodes: 3 })).toBe('shows')
    expect(suggestedKind({ ...counts, videos: 100, episodes: 3 })).toBe('movies')
  })

  it('suggests a name', () => {
    expect(['tv', 'home_videos', 'films'].map(suggestedName)).toEqual(['TV', 'Home Videos', 'Films'])
  })

  it('knows what is inside a folder', () => {
    expect(isInside('/media/films', '/media/films/new')).toBe(true)
    expect(isInside('/media/films', '/media/films2')).toBe(false)
    expect(isInside('D:\\', 'D:\\Films')).toBe(true)
    expect(isInside('D:\\Films', 'D:\\Films')).toBe(false)
    expect(['D:\\', 'D:\\Films', '/media/tv'].map(baseName)).toEqual(['D:', 'Films', 'tv'])
  })
})
