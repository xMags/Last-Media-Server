import { describe, expect, it } from 'vitest'
import { matches, searchText, searchWords } from '../src/library/search'
import { type Sort, arrange, sortsOn } from '../src/library/sort'
import { countMatches, moreInGenre, titleOfVideo, withoutArticle } from '../src/library/titles'
import { film } from './titles'

const finds = (text: string, query: string) => matches(searchText(text), searchWords(query))

describe('search', () => {
  it('ignores accents and case', () => {
    expect(finds('Amélie 2001', 'AMELIE')).toBe(true)
    expect(finds('Amelie', 'amélie')).toBe(true)
    expect(finds('Smørrebrød Straße', 'smorrebrod strasse')).toBe(true)
    expect(finds('L’Atalante', "l'atalante")).toBe(true)
  })

  it('wants every word in any order', () => {
    expect(finds('The General 1926 Comedy', '1926 general')).toBe(true)
    expect(finds('The General 1926 Comedy', 'general 1927')).toBe(false)
    expect(finds('anything', '   ')).toBe(true)
  })

  it('looks at the beginnings of words', () => {
    expect(finds('Metropolis 1927 Drama', 'me')).toBe(true)
    expect(finds('City Lights 1931 Comedy', 'me')).toBe(false)
    expect(finds("L'Atalante", 'ata')).toBe(true)
    expect(finds('東京物語', '物語')).toBe(true)
  })
})

describe('sort', () => {
  const titles = [
    film('The Wind', { year: 1928, sizeBytes: 5 }),
    film('Élan', { addedAt: '2026-05-01T00:00:00.000Z' }),
    film('Faust', { year: 1926 }),
  ]
  const names = (sort: Sort, query = '') =>
    arrange(titles, sort, searchWords(query)).map((title) => title.name)

  it('sorts every way', () => {
    expect(names('title')).toEqual(['Élan', 'Faust', 'The Wind'])
    expect(names('year')).toEqual(['Faust', 'The Wind', 'Élan'])
    expect(names('size')).toEqual(['Élan', 'Faust', 'The Wind'])
    expect(names('added')).toEqual(['Élan', 'Faust', 'The Wind'])
  })

  it('keeps only what matches', () => {
    expect(names('title', 'elan')).toEqual(['Élan'])
  })

  it('puts part ten after part two', () => {
    const parts = ['Fantômas 10', 'Fantômas 2: Juve', 'Fantômas', '100 Men', 'The 39 Steps']
    const sorted = arrange(parts.map((name) => film(name)), 'title', []).map((title) => title.name)
    expect(sorted).toEqual(['The 39 Steps', '100 Men', 'Fantômas', 'Fantômas 2: Juve', 'Fantômas 10'])
  })
})

describe('titles', () => {
  it('shows a video with its length and wide picture, and no order by year', () => {
    const video = titleOfVideo({
      id: 'clip',
      libraryId: 'library',
      name: 'Rain on the roof',
      year: null,
      genres: [],
      addedAt: '2026-01-01T00:00:00.000Z',
      sizeBytes: 1_000_000,
      durationSec: 42,
      quality: '2160p',
      poster: '/tall.jpg',
      picture: '/wide.jpg',
      aspect: 1.778,
    })
    expect(video).toMatchObject({ shelf: 'videos', caption: '0:42 · 2160p', picture: '/wide.jpg' })
    expect(sortsOn('videos')).toEqual(['added', 'title', 'size'])
  })

  it('leaves what is unknown out of the caption', () => {
    expect(film('Wings', { year: 1927 }).caption).toBe('1927 · 1080p')
    expect(film('Wings').caption).toBe('1080p')
  })

  it('is found by name, year and genre', () => {
    const wings = film('Wings', { year: 1927, genres: ['War', 'Romance'] })
    for (const query of ['wing', '1927', 'romance wings']) {
      expect(countMatches([wings], searchWords(query)), query).toBe(1)
    }
    expect(countMatches([wings], searchWords('comedy'))).toBe(0)
  })

  it('leaves the article out of the order only', () => {
    expect(withoutArticle('The General')).toBe('General')
    expect(withoutArticle('Theodora')).toBe('Theodora')
  })

  it('suggests the genre shared most', () => {
    const wings = film('Wings', { genres: ['War', 'Drama'] })
    const dramas = Array.from({ length: 7 }, (_, n) => film(`Drama ${n}`, { genres: ['Drama'] }))
    const related = moreInGenre([...dramas, wings], wings)
    expect([related?.genre, related?.others.length]).toEqual(['Drama', 7])
    expect(moreInGenre([...dramas.slice(2), wings], wings)).toBeNull()
  })
})
