// Copied from Halo (packages/core/src/addon/descriptions.ts) at commit 1f901a63, licensed GPL-3.0,
// combined here under GPL-3.0 section 13. Keep in step with Halo: the account
// API must resolve and rank exactly as Halo's own server does. Only import
// paths were changed.
/** Cinemeta cuts longer descriptions to 230 characters plus `...`, often inside a word. */
const CUT_LENGTH = 233
const CUT_MARK = '...'

/**
 * Ends a description that was cut off at its last whole word. The exact length
 * tells a cut one from a text that trails off on purpose.
 */
export function endAtWord(description: string): string {
  if (description.length !== CUT_LENGTH || !description.endsWith(CUT_MARK)) return description

  const lastSpace = description.lastIndexOf(' ')
  if (lastSpace <= 0) return description
  return `${description.slice(0, lastSpace)}…`
}

/** Addon output is untrusted: a description that is no text is left alone. */
export function withWholeWords<T extends { description?: unknown }>(meta: T): T {
  if (typeof meta.description !== 'string') return meta
  return { ...meta, description: endAtWord(meta.description) }
}
