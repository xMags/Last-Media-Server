export type News = { data: unknown } | { problem: string }
type Listener = (news: News) => void

/**
 * What everyone who shows the answer of one address has in common: a change made in one place is
 * seen in all, and an older answer never replaces a newer one, whoever asked for it.
 */
export class AnswerChannel {
  private readonly listeners = new Set<Listener>()
  private latestRequest = 0

  listen(listener: Listener): () => void {
    this.listeners.add(listener)
    return () => void this.listeners.delete(listener)
  }

  /** The number to answer with. Requests still on their way are ignored from now on. */
  begin(): number {
    this.latestRequest += 1
    return this.latestRequest
  }

  answer(request: number, news: News): void {
    if (request !== this.latestRequest) return
    for (const listener of this.listeners) listener(news)
  }
}

const channels = new Map<string, AnswerChannel>()

export function channelOf(path: string): AnswerChannel {
  const known = channels.get(path)
  if (known) return known
  const channel = new AnswerChannel()
  channels.set(path, channel)
  return channel
}
