/** How long to leave a source alone that just had no answer. */
const RETRY_AFTER_MS = 60_000

interface Entry<T> {
  value: T | null
  version: string
  /** From when it is worth asking again. */
  dueAt: number
  loading: Promise<T | null> | null
}

/**
 * Remembers answers that take a while to get. One that has grown old is still given out while
 * a new one is fetched, so only the first caller ever waits, and nobody waits past `waitMs`:
 * the answer is then kept for whoever asks next.
 */
export class RefreshingCache<T> {
  private readonly entries = new Map<string, Entry<T>>()

  constructor(
    private readonly options: { freshMs: number; waitMs: number; maxEntries: number },
    private readonly now: () => number = Date.now,
  ) {}

  /**
   * `load` gives null when there is no answer to be had. An answer for another `version` counts
   * as old, however fresh it is.
   */
  async get(key: string, load: () => Promise<T | null>, version = ''): Promise<T | null> {
    const entry = this.entries.get(key) ?? { value: null, version, dueAt: -Infinity, loading: null }
    this.keep(key, entry)

    const isDue = this.now() >= entry.dueAt || entry.version !== version
    if (!entry.loading && isDue) {
      entry.version = version
      entry.loading = this.refresh(entry, load)
    }
    if (entry.value !== null || !entry.loading) return entry.value
    return firstOf(entry.loading, this.options.waitMs)
  }

  private async refresh(entry: Entry<T>, load: () => Promise<T | null>): Promise<T | null> {
    // Often nobody waits for this any more, so a failure has no one to go to and counts as no answer.
    const value = await load().catch(() => null)
    entry.dueAt = this.now() + (value === null ? RETRY_AFTER_MS : this.options.freshMs)
    entry.loading = null
    // An old answer is better than none.
    entry.value = value ?? entry.value
    return entry.value
  }

  /** Marks the entry as the one used last, and drops those unused for longest. */
  private keep(key: string, entry: Entry<T>): void {
    this.entries.delete(key)
    this.entries.set(key, entry)
    for (const oldest of this.entries.keys()) {
      if (this.entries.size <= this.options.maxEntries) return
      this.entries.delete(oldest)
    }
  }
}

/** What `answer` gives, or null when that takes longer than `waitMs`. */
export async function firstOf<T>(answer: Promise<T | null>, waitMs: number): Promise<T | null> {
  let timer: NodeJS.Timeout | undefined
  const givingUp = new Promise<null>((resolve) => {
    timer = setTimeout(() => resolve(null), waitMs)
  })
  try {
    return await Promise.race([answer, givingUp])
  } finally {
    clearTimeout(timer)
  }
}
