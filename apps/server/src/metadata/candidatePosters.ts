import { createHash } from 'node:crypto'
import type { MetaCandidate } from './provider.js'

const PATH = '/api/metadata/posters'
/** Enough for a long evening of naming files; a picture is asked for right after its search. */
const MOST_REMEMBERED = 1000

/**
 * Where the posters of search results come from, so this server can pass them on without
 * ever fetching an address a client sent. Results from before a restart are searched again.
 */
export class CandidatePosters {
  private readonly sources = new Map<string, string>()

  /** The address on this server for a result's poster. */
  address(candidate: MetaCandidate): string | null {
    if (!candidate.poster) return null
    this.remember(candidate.imdbId, candidate.poster)
    const version = createHash('sha256').update(candidate.poster).digest('hex').slice(0, 10)
    return `${PATH}/${candidate.imdbId}?v=${version}`
  }

  source(imdbId: string): string | null {
    return this.sources.get(imdbId) ?? null
  }

  private remember(imdbId: string, poster: string): void {
    // Set again at the end, so the oldest search is forgotten first.
    this.sources.delete(imdbId)
    this.sources.set(imdbId, poster)
    if (this.sources.size <= MOST_REMEMBERED) return
    const oldest = this.sources.keys().next().value
    if (oldest !== undefined) this.sources.delete(oldest)
  }
}
