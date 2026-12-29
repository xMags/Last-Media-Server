import type { Server } from 'node:http'
import { type Socket, isIP } from 'node:net'

/** The longest introduction: `VISITOR ` with an IPv6 address. */
const LONGEST_INTRODUCTION = 64
const INTRODUCTION_MS = 5_000
const LINE_END = 0x0a

type Connect = (socket: Socket) => void

/**
 * Lets a web server take its connections from the door of the Windows app instead of the
 * network. The app runs this server in a box that nobody on the PC can connect into, so it
 * listens itself and passes each connection on through a pipe.
 *
 * The door writes one line before the visitor's own bytes: `VISITOR <address>`, or `HOST` when
 * it is the app itself that wants to talk. A visitor can't write that line, so the address is
 * as good as that of a direct connection, and everything after this sees it as one.
 */
export function takeFromDoor(server: Server, onHost: Connect): void {
  const [answer] = server.listeners('connection') as Connect[]
  server.removeAllListeners('connection')
  server.on('connection', (socket: Socket) => {
    readIntroduction(socket, (line) => {
      if (line === 'HOST') return onHost(socket)
      const address = /^VISITOR (\S+)$/.exec(line ?? '')?.[1]
      if (!address || !isIP(address)) return socket.destroy()
      Object.defineProperty(socket, 'remoteAddress', { value: address })
      answer!.call(server, socket)
      socket.resume()
    })
  })
}

/** Takes the first line off the connection; null when there is none in time. */
function readIntroduction(socket: Socket, done: (line: string | null) => void): void {
  let read = Buffer.alloc(0)
  const finish = (line: string | null) => {
    clearTimeout(timer)
    socket.off('data', onData)
    socket.off('error', onError)
    socket.pause()
    done(line)
  }
  const onError = () => finish(null)
  const onData = (chunk: Buffer) => {
    read = Buffer.concat([read, chunk])
    const end = read.indexOf(LINE_END)
    if (end < 0 && read.length <= LONGEST_INTRODUCTION) return
    if (end < 0 || end > LONGEST_INTRODUCTION) return finish(null)
    const rest = read.subarray(end + 1)
    if (rest.length) {
      socket.pause()
      socket.unshift(rest)
    }
    finish(read.toString('latin1', 0, end))
  }
  const timer = setTimeout(() => finish(null), INTRODUCTION_MS)
  socket.on('data', onData)
  socket.on('error', onError)
}
