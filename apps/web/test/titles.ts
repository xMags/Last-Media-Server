import type { FilmItem } from '../src/api/types'
import { type Title, titleOfFilm } from '../src/library/titles'

/** A film as the server lists it, with what a test wants to be different. */
export function film(name: string, changes: Partial<FilmItem> = {}): Title {
  return titleOfFilm({
    id: name,
    libraryId: 'library',
    name,
    year: null,
    genres: [],
    addedAt: '2026-01-01T00:00:00.000Z',
    sizeBytes: 1_000_000_000,
    durationSec: 5400,
    quality: '1080p',
    poster: null,
    ...changes,
  })
}
