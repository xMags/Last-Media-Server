import type { Logger } from '../log.js'
import type { TunnelProgram, TunnelRun } from './tunnelProgram.js'

/**
 * The built-in Cloudflare Tunnel: keeps `cloudflared` running with the owner's
 * tunnel token, so the server is reachable at their domain with no router
 * changes and no second container. A tunnel that exits is started again,
 * waiting longer after each failure (2 s doubling to a minute), until it's
 * stopped.
 */

export type TunnelState = 'off' | 'starting' | 'connected' | 'retrying' | 'failed'

export interface TunnelStatus {
  state: TunnelState
  /** Why it isn't connected, in words for the owner; null when nothing is wrong. */
  error: string | null
  /** When the current state began. */
  since: Date | null
  /** False while the Windows app waits for the owner to allow this tunnel. */
  isAllowed: boolean
}

export interface TunnelDeps {
  program: TunnelProgram
  log: Logger
  now: () => Date
  /** First wait before a restart, in ms; it doubles up to 60 s. */
  backoffMs?: number
}

const MAX_BACKOFF_MS = 60_000
/** Connected this long, a later failure starts the waits from the beginning again. */
const STABLE_MS = 60_000
const NOT_ALLOWED = 'Open the app on the PC this server runs on and allow the tunnel.'

/** What a Cloudflare tunnel token holds: account, tunnel id and secret, as base64 JSON. */
export interface TunnelToken {
  token: string
  tunnelId: string
}

/**
 * Finds the tunnel token in what the owner pasted. Cloudflare's dashboard
 * shows it inside a command (`cloudflared service install <token>` or a
 * `docker run ... --token <token>` line), so the whole command is accepted too.
 */
export function parseTunnelToken(pasted: string): TunnelToken | null {
  const candidates = pasted.match(/eyJ[A-Za-z0-9+/_=-]{40,}/g) ?? []
  for (const token of candidates.sort((a, b) => b.length - a.length)) {
    try {
      const json = JSON.parse(Buffer.from(token.replace(/-/g, '+').replace(/_/g, '/'), 'base64').toString('utf8')) as Record<string, unknown>
      const tunnelId = json.t
      if (typeof json.a === 'string' && typeof json.s === 'string' && typeof tunnelId === 'string' && /^[0-9a-f-]{36}$/i.test(tunnelId)) {
        return { token, tunnelId }
      }
    } catch {
      // Not this one.
    }
  }
  return null
}

/** cloudflared's error lines, in words for the owner. Unknown lines become a general message. */
export function explainTunnelError(line: string): string {
  if (/unauthorized|invalid tunnel secret|invalid token|tunnel not found|failed to get tunnel|failed to unmarshal|provided Tunnel token is not valid/i.test(line)) {
    return "Cloudflare refused this token. Copy it again from the tunnel's page in Cloudflare."
  }
  if (/no such host|lookup .* on|dial tcp|failed to dial|i\/o timeout|network is unreachable|connection refused|context deadline exceeded|TLS handshake/i.test(line)) {
    return "This server can't reach Cloudflare. Check its internet connection; it keeps trying."
  }
  return 'The tunnel stopped unexpectedly. It keeps trying.'
}

export class TunnelRunner {
  private run: TunnelRun | null = null
  private token: string | null = null
  private current: TunnelStatus = { state: 'off', error: null, since: null, isAllowed: true }
  private restart: NodeJS.Timeout | null = null
  private failures = 0
  private connectedAt: number | null = null
  private lastProblem: string | null = null
  /** Bumped on every start and stop, so callbacks of an older run can tell they're stale. */
  private generation = 0

  constructor(private readonly deps: TunnelDeps) {}

  status(): TunnelStatus {
    return { ...this.current }
  }

  /** Starts the tunnel with this token; a running tunnel with another token is replaced. */
  start(token: string): void {
    if (this.token === token && this.current.state !== 'off' && this.current.state !== 'failed') return
    void this.halt()
    this.token = token
    this.failures = 0
    this.launch(this.generation)
  }

  /** Stops the tunnel and waits for cloudflared to exit. */
  async stop(): Promise<void> {
    const halted = this.halt()
    this.token = null
    this.set('off', null)
    await halted
  }

  /** Forgets the current run: timers off, cloudflared asked to exit. */
  private async halt(): Promise<void> {
    this.generation++
    if (this.restart) clearTimeout(this.restart)
    this.restart = null
    this.connectedAt = null
    const { run } = this
    this.run = null
    await run?.stop()
  }

  private set(state: TunnelState, error: string | null, isAllowed = true): void {
    const { current } = this
    if (current.state === state && current.error === error && current.isAllowed === isAllowed) return
    this.current = { state, error, since: this.deps.now(), isAllowed }
  }

  private launch(gen: number): void {
    if (!this.token) return
    this.set(this.failures ? 'retrying' : 'starting', this.current.error)
    this.lastProblem = null
    const ifCurrent = <T extends unknown[]>(act: (...news: T) => void) => (...news: T) => {
      if (gen === this.generation) act(...news)
    }
    this.run = this.deps.program.start(this.token, {
      onProblem: ifCurrent((line) => {
        this.lastProblem = line
        this.deps.log.debug('Tunnel', { line: line.slice(0, 300) })
      }),
      onReady: ifCurrent((isReady) => this.heardReady(isReady)),
      onNotAllowed: ifCurrent(() => {
        this.deps.log.info('Tunnel waits until it is allowed in the app')
        this.set('retrying', NOT_ALLOWED, false)
      }),
      onEnded: ifCurrent((code) => this.launchLater(code)),
      onFailed: ifCurrent((isMissing) => this.fail(isMissing)),
    })
  }

  private heardReady(isReady: boolean): void {
    if (isReady) {
      if (this.current.state !== 'connected') {
        this.connectedAt = this.deps.now().getTime()
        this.deps.log.info('Tunnel connected')
      }
      this.set('connected', null)
      return
    }
    if (!this.current.isAllowed) {
      // The owner has just allowed it, so it was started.
      this.set('starting', null)
    } else if (this.current.state === 'connected') {
      this.connectedAt = null
      this.set('retrying', this.lastProblem ? explainTunnelError(this.lastProblem) : 'Reconnecting to Cloudflare.')
    } else if (this.lastProblem) {
      // Still running but failing (cloudflared retries by itself): not connected, and why.
      this.set('retrying', explainTunnelError(this.lastProblem))
    }
  }

  private launchLater(code: number | null): void {
    this.run = null
    if (this.connectedAt !== null && this.deps.now().getTime() - this.connectedAt >= STABLE_MS) this.failures = 0
    this.connectedAt = null
    this.failures++
    const wait = Math.min(MAX_BACKOFF_MS, (this.deps.backoffMs ?? 2_000) * 2 ** (this.failures - 1))
    this.deps.log.warn('Tunnel stopped; starting it again', { code, inSeconds: Math.round(wait / 1000) })
    this.set('retrying', this.lastProblem ? explainTunnelError(this.lastProblem) : 'The tunnel stopped unexpectedly. It keeps trying.')
    const gen = this.generation
    this.restart = setTimeout(() => this.launch(gen), wait)
  }

  /** A launch that can't work at all (program missing): no retries until started again. */
  private fail(isMissing: boolean): void {
    void this.halt()
    this.deps.log.error('Tunnel could not start', { isMissing })
    this.set('failed', isMissing ? 'The tunnel program is missing. Install this server again to put it back.' : 'The tunnel could not start.')
  }
}
