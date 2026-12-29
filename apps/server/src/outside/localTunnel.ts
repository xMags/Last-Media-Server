import { type ChildProcess, spawn as nodeSpawn } from 'node:child_process'
import net from 'node:net'
import readline from 'node:readline'
import type { TunnelListener, TunnelProgram, TunnelRun } from './tunnelProgram.js'

export interface LocalTunnelDeps {
  /** Path of the cloudflared program. */
  binary: string
  spawn?: typeof nodeSpawn
  fetch?: typeof fetch
  /** How often /ready is asked, in ms. */
  pollMs?: number
}

const STOP_MS = 5_000
const READY_ANSWER_MS = 2_000

/**
 * cloudflared as a program of this server's. The token is handed over in its environment, never
 * on its command line, so it doesn't show in a process list. Whether the tunnel is up comes from
 * its own `/ready` endpoint on a loopback port.
 */
export class LocalTunnel implements TunnelProgram {
  constructor(private readonly deps: LocalTunnelDeps) {}

  start(token: string, listener: TunnelListener): TunnelRun {
    let child: ChildProcess | null = null
    let poll: NodeJS.Timeout | null = null
    let isOver = false
    const finish = () => {
      isOver = true
      if (poll) clearInterval(poll)
    }

    const launch = async () => {
      const port = await freePort()
      if (isOver) return
      child = this.spawn(token, port)
      reportProblems(child, listener)
      child.once('error', (error) => {
        if (isOver) return
        finish()
        listener.onFailed(isMissing(error))
      })
      child.once('exit', (code) => {
        if (isOver) return
        finish()
        listener.onEnded(code)
      })
      poll = setInterval(async () => {
        const isReady = await this.isReady(port)
        if (!isOver && isReady !== null) listener.onReady(isReady)
      }, this.deps.pollMs ?? 2_000)
    }
    void launch().catch((error: unknown) => {
      if (isOver) return
      finish()
      listener.onFailed(isMissing(error))
    })

    return {
      stop: async () => {
        finish()
        if (child) await end(child)
      },
    }
  }

  private spawn(token: string, readyPort: number): ChildProcess {
    const spawn = this.deps.spawn ?? nodeSpawn
    return spawn(this.deps.binary, ['tunnel', '--no-autoupdate', '--loglevel', 'info', '--metrics', `127.0.0.1:${readyPort}`, 'run'], {
      // Only what cloudflared needs; the server's own environment stays out.
      env: { PATH: process.env.PATH ?? '/usr/local/bin:/usr/bin:/bin', HOME: process.env.HOME ?? '/tmp', TUNNEL_TOKEN: token },
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    })
  }

  /** Null when it doesn't answer: it isn't listening yet, or it is ending. */
  private async isReady(port: number): Promise<boolean | null> {
    const fetchFn = this.deps.fetch ?? fetch
    try {
      const res = await fetchFn(`http://127.0.0.1:${port}/ready`, { signal: AbortSignal.timeout(READY_ANSWER_MS) })
      return res.ok
    } catch {
      return null
    }
  }
}

function reportProblems(child: ChildProcess, listener: TunnelListener): void {
  for (const stream of [child.stdout, child.stderr]) {
    if (!stream) continue
    readline.createInterface({ input: stream }).on('line', (line) => {
      if (/\b(ERR|FTL)\b/.test(line)) listener.onProblem(line)
    })
  }
}

/** Asks it to exit, and ends it after a while. */
async function end(child: ChildProcess): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null || child.pid === undefined) return
  await new Promise<void>((resolve) => {
    const kill = setTimeout(() => child.kill('SIGKILL'), STOP_MS)
    child.once('exit', () => {
      clearTimeout(kill)
      resolve()
    })
    child.kill('SIGTERM')
  })
}

function isMissing(error: unknown): boolean {
  return (error as NodeJS.ErrnoException).code === 'ENOENT'
}

/** A free loopback port for cloudflared's ready endpoint. */
function freePort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const srv = net.createServer()
    srv.once('error', reject)
    srv.listen(0, '127.0.0.1', () => {
      const address = srv.address()
      srv.close(() => (typeof address === 'object' && address ? resolve(address.port) : reject(new Error('no port'))))
    })
  })
}
