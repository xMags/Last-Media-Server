import fs from 'node:fs'
import http from 'node:http'
import net from 'node:net'
import os from 'node:os'
import path from 'node:path'
import { afterEach, describe, expect, it } from 'vitest'
import { HostLink } from '../src/door/hostLink.js'
import { takeFromDoor } from '../src/door/visitors.js'
import type { TunnelListener } from '../src/outside/tunnelProgram.js'

const cleanups: Array<() => void> = []
afterEach(() => {
  while (cleanups.length) cleanups.pop()?.()
})

let pipes = 0
function pipePath(): string {
  const name = `lms-door-test-${process.pid}-${++pipes}`
  return process.platform === 'win32' ? `\\\\.\\pipe\\${name}` : path.join(os.tmpdir(), `${name}.sock`)
}

/** A web server behind a door, which answers with the address it sees. */
async function behindDoor(onHost: (socket: net.Socket) => void = (socket) => socket.destroy()) {
  const server = http.createServer(async (req, res) => {
    let body = ''
    for await (const chunk of req) body += chunk
    res.end(`${req.socket.remoteAddress} ${req.url} ${body}`)
  })
  takeFromDoor(server, onHost)
  const door = pipePath()
  await new Promise<void>((resolve) => server.listen(door, resolve))
  cleanups.push(() => {
    server.closeAllConnections()
    server.close()
  })
  return door
}

function connect(door: string): net.Socket {
  const socket = net.connect(door)
  socket.on('error', () => {})
  cleanups.push(() => socket.destroy())
  return socket
}

/** Everything that comes back until the server hangs up. */
async function answerTo(door: string, ...parts: string[]): Promise<string> {
  const socket = connect(door)
  let answer = ''
  socket.on('data', (chunk) => (answer += chunk))
  const closed = new Promise((resolve) => socket.once('close', resolve))
  for (const part of parts) {
    socket.write(part)
    await new Promise((resolve) => setTimeout(resolve, 20))
  }
  await closed
  return answer
}

async function until(isDone: () => boolean) {
  for (let i = 0; i < 250; i++) {
    if (isDone()) return
    await new Promise((resolve) => setTimeout(resolve, 20))
  }
  throw new Error('timed out')
}

const GET = 'GET /films HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n'

describe('the door', () => {
  it("gives a visitor's own address, in one piece or many", async () => {
    const door = await behindDoor()
    expect(await answerTo(door, `VISITOR 192.168.1.20\n${GET}`)).toContain('192.168.1.20 /films')
    expect(await answerTo(door, 'VISI', 'TOR 2001:db8::7', '\nGET /fi', GET.slice(7))).toContain('2001:db8::7 /films')
    const post = 'POST /x HTTP/1.1\r\nHost: x\r\nConnection: close\r\nContent-Length: 5\r\n\r\nhello'
    expect(await answerTo(door, `VISITOR 10.0.0.9\n${post}`)).toContain('10.0.0.9 /x hello')
  })

  it('hangs up on anyone who comes without an introduction', async () => {
    const door = await behindDoor()
    expect(await answerTo(door, GET)).toBe('')
    expect(await answerTo(door, `VISITOR somebody\n${GET}`)).toBe('')
    expect(await answerTo(door, 'x'.repeat(500))).toBe('')
  })

  it('keeps answering on a connection that stays open', async () => {
    const door = await behindDoor()
    const socket = connect(door)
    let answer = ''
    socket.on('data', (chunk) => (answer += chunk))
    socket.write('VISITOR 10.0.0.9\nGET /one HTTP/1.1\r\nHost: x\r\n\r\n')
    await until(() => answer.includes('10.0.0.9 /one'))
    socket.write('GET /two HTTP/1.1\r\nHost: x\r\n\r\n')
    await until(() => answer.includes('10.0.0.9 /two'))
  })
})

/** The tray program's end of the line. */
async function linkedHost(link: HostLink) {
  const door = await behindDoor((socket) => link.attach(socket))
  const heard: Array<Record<string, unknown>> = []
  const join = () => {
    const socket = connect(door)
    let rest = ''
    socket.on('data', (chunk) => {
      const lines = (rest + chunk).split('\n')
      rest = lines.pop()!
      heard.push(...lines.map((line) => JSON.parse(line) as Record<string, unknown>))
    })
    socket.write('HOST\n')
    return { socket, say: (news: object) => socket.write(`${JSON.stringify(news)}\n`) }
  }
  return { heard, join }
}

function listener() {
  const news: string[] = []
  const told: TunnelListener = {
    onProblem: (line) => news.push(`problem ${line}`),
    onReady: (isReady) => news.push(`ready ${isReady}`),
    onNotAllowed: () => news.push('not allowed'),
    onEnded: (code) => news.push(`ended ${code}`),
    onFailed: (isMissing) => news.push(`failed ${isMissing}`),
  }
  return { news, told }
}

describe('the line to the tray program', () => {
  it('asks again for what still counts when the line comes back', async () => {
    const link = new HostLink()
    const { heard, join } = await linkedHost(link)
    link.tellUsedFolders(['D:\\Films'])
    link.start('token', listener().told)

    const first = join()
    await until(() => heard.length === 2)
    first.socket.destroy()
    heard.length = 0
    join()
    await until(() => heard.length === 2)
    expect(heard).toEqual([
      { ask: 'used-folders', folders: ['D:\\Films'] },
      { ask: 'start-tunnel', run: 1, token: 'token' },
    ])
  })

  it('tells only the current run of the tunnel its news', async () => {
    const link = new HostLink()
    const { heard, join } = await linkedHost(link)
    const [old, current] = [listener(), listener()]
    const host = join()
    const run = link.start('one', old.told)
    await until(() => heard.length === 1)
    await run.stop()
    link.start('two', current.told)
    host.say({ say: 'tunnel-ready', run: 1, isReady: true })
    host.say({ say: 'something-new', run: 2 })
    host.say({ say: 'tunnel-not-allowed', run: 2 })
    host.say({ say: 'tunnel-ready', run: 2, isReady: true })
    await until(() => current.news.length === 2)
    expect(old.news).toEqual([])
    expect(current.news).toEqual(['not allowed', 'ready true'])
    expect(heard.map((request) => request.ask)).toEqual(['start-tunnel', 'stop-tunnel', 'start-tunnel'])
  })

  it('waits for a folder to be opened again, but not for a lost tray program', async () => {
    const link = new HostLink()
    await link.renewFolder('D:\\Films')

    const { heard, join } = await linkedHost(link)
    const host = join()
    link.tellUsedFolders([])
    await until(() => heard.length === 1)
    const both = Promise.all([link.renewFolder('D:\\Films'), link.renewFolder('D:\\Films')])
    await until(() => heard.length === 2)
    host.say({ say: 'folder-renewed', folder: 'D:\\Films' })
    await both
    expect(heard).toHaveLength(2)

    const cutOff = link.renewFolder('E:\\Shows')
    await until(() => heard.length === 3)
    host.socket.destroy()
    await cutOff
  })
})

describe('starting other programs', () => {
  /** cloudflared is only started this way outside the box, see `localTunnel` in index.ts. */
  const ALLOWED = [path.join('outside', 'localTunnel.ts'), path.join('tools', 'runTool.ts')]

  it('happens in one place, which works inside the box', () => {
    const src = path.join(import.meta.dirname, '..', 'src')
    const files = fs.readdirSync(src, { recursive: true, encoding: 'utf8' }).filter((name) => name.endsWith('.ts'))
    const starters = files.filter((name) => /child_process|worker_threads|cluster/.test(fs.readFileSync(path.join(src, name), 'utf8')))
    expect(starters.sort()).toEqual(ALLOWED)
  })
})
