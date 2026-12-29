import type { Socket } from 'node:net'
import readline from 'node:readline'
import { z } from 'zod'
import type { TunnelListener, TunnelProgram, TunnelRun } from '../outside/tunnelProgram.js'

const News = z.discriminatedUnion('say', [
  z.object({ say: z.literal('tunnel-not-allowed'), run: z.number() }),
  z.object({ say: z.literal('tunnel-problem'), run: z.number(), line: z.string() }),
  z.object({ say: z.literal('tunnel-ready'), run: z.number(), isReady: z.boolean() }),
  z.object({ say: z.literal('tunnel-ended'), run: z.number(), code: z.number().nullable() }),
  z.object({ say: z.literal('tunnel-failed'), run: z.number(), isMissing: z.boolean() }),
  z.object({ say: z.literal('folder-renewed'), folder: z.string() }),
])
type News = z.infer<typeof News>

type Request =
  | { ask: 'start-tunnel'; run: number; token: string }
  | { ask: 'stop-tunnel' }
  | { ask: 'used-folders'; folders: string[] }
  | { ask: 'renew-folder'; folder: string }

/** A folder with very many files on a slow disk takes this long. */
const RENEWAL_MS = 5 * 60_000

interface CurrentTunnel {
  run: number
  token: string
  listener: TunnelListener
}

/**
 * Talks with the Windows app's tray program, which does for this server what it can't do in its
 * box: run the tunnel, and reach files that were moved into an open folder. The tray program
 * connects by itself, and again whenever the connection was lost.
 */
export class HostLink implements TunnelProgram {
  private host: Socket | null = null
  private usedFolders: string[] | null = null
  private tunnel: CurrentTunnel | null = null
  private runs = 0
  private renewals = new Map<string, Array<() => void>>()

  attach(host: Socket): void {
    this.host?.destroy()
    this.host = host
    const lines = readline.createInterface({ input: host })
    lines.on('line', (line) => this.hear(line))
    host.on('error', () => host.destroy())
    // A web server's connections stay half open otherwise, and nobody would notice.
    host.once('end', () => host.destroy())
    host.once('close', () => {
      lines.close()
      if (this.host === host) this.lose()
    })

    if (this.usedFolders) this.ask({ ask: 'used-folders', folders: this.usedFolders })
    if (this.tunnel) this.ask({ ask: 'start-tunnel', run: this.tunnel.run, token: this.tunnel.token })
  }

  /** Says which folders the libraries have, so that the others can be closed. */
  tellUsedFolders(folders: string[]): void {
    this.usedFolders = folders
    this.ask({ ask: 'used-folders', folders })
  }

  /** Has an open folder opened again for what was moved into it since. Comes back in any case. */
  renewFolder(folder: string): Promise<void> {
    if (!this.host) return Promise.resolve()
    return new Promise((resolve) => {
      const timer = setTimeout(() => this.renewed(folder), RENEWAL_MS)
      const waiting = this.renewals.get(folder) ?? []
      waiting.push(() => {
        clearTimeout(timer)
        resolve()
      })
      this.renewals.set(folder, waiting)
      if (waiting.length === 1) this.ask({ ask: 'renew-folder', folder })
    })
  }

  start(token: string, listener: TunnelListener): TunnelRun {
    const tunnel = { run: ++this.runs, token, listener }
    this.tunnel = tunnel
    this.ask({ ask: 'start-tunnel', run: tunnel.run, token })
    return {
      stop: async () => {
        if (this.tunnel !== tunnel) return
        this.tunnel = null
        this.ask({ ask: 'stop-tunnel' })
      },
    }
  }

  close(): void {
    this.host?.destroy()
  }

  /** Without a connection nothing is lost: `attach` asks again for what still counts. */
  private ask(request: Request): void {
    this.host?.write(`${JSON.stringify(request)}\n`)
  }

  private hear(line: string): void {
    const news = readNews(line)
    if (!news) return
    if (news.say === 'folder-renewed') return this.renewed(news.folder)
    if (news.run !== this.tunnel?.run) return

    const { listener } = this.tunnel
    if (news.say === 'tunnel-not-allowed') listener.onNotAllowed()
    if (news.say === 'tunnel-problem') listener.onProblem(news.line)
    if (news.say === 'tunnel-ready') listener.onReady(news.isReady)
    if (news.say === 'tunnel-ended') listener.onEnded(news.code)
    if (news.say === 'tunnel-failed') listener.onFailed(news.isMissing)
  }

  private renewed(folder: string): void {
    const waiting = this.renewals.get(folder) ?? []
    this.renewals.delete(folder)
    for (const resolve of waiting) resolve()
  }

  private lose(): void {
    this.host = null
    for (const folder of [...this.renewals.keys()]) this.renewed(folder)
    this.tunnel?.listener.onReady(false)
  }
}

function readNews(line: string): News | null {
  try {
    return News.parse(JSON.parse(line))
  } catch {
    // A newer tray program may say more than this server knows.
    return null
  }
}
