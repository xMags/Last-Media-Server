import { z } from 'zod'

/** What is accepted from other services: text of a sane length, and web addresses only. */

export const Text = (max: number) => z.string().max(max)
export const Http = z.string().max(16_384).refine((address) => /^https?:\/\//i.test(address), 'http(s) only')

/** A field that may be missing. One that can't be read counts as missing and doesn't sink the rest. */
export const maybe = <T extends z.ZodType>(schema: T) => schema.optional().catch(undefined)

/** A linked service's song, episode or station, known by its address. */
export const ProviderTrack = z.object({
  sourceUrl: Http,
  title: Text(1024).optional(),
  artist: Text(1024).optional(),
  album: Text(1024).optional(),
  durationMs: z.number().nonnegative().optional(),
  artworkUrl: Text(16_384).optional(),
  provider: Text(128).optional(),
  catalogId: Text(256).optional(),
  albumCatalogId: Text(256).optional(),
  artistCatalogId: Text(256).optional(),
  /** Of a live station only: what it broadcasts, in the words of its directory. */
  languages: maybe(z.array(Text(1024))),
  tags: maybe(z.array(Text(1024))),
})
export type ProviderTrack = z.infer<typeof ProviderTrack>

/** Keeps the entries that parse; one bad entry doesn't sink the list. */
export function each<T>(schema: z.ZodType<T>, list: unknown, max: number): T[] {
  if (!Array.isArray(list)) return []

  const entries: T[] = []
  for (const item of list.slice(0, max)) {
    const parsed = schema.safeParse(item)
    if (parsed.success) entries.push(parsed.data)
  }
  return entries
}
