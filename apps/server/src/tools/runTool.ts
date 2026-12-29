import { type ChildProcess, spawn } from 'node:child_process'
import { randomUUID } from 'node:crypto'
import fs from 'node:fs/promises'
import os from 'node:os'
import path from 'node:path'

export interface ToolOptions {
  timeoutMs: number
  /** More output than this counts as a failure. */
  maxOutputBytes?: number
}

export type ToolResult = { ok: true; output: string } | { ok: false; isMissing: boolean }

const FAILED: ToolResult = { ok: false, isMissing: false }
const DEFAULT_MAX_OUTPUT_BYTES = 1024 * 1024

/**
 * Runs one of the bundled programs (no shell) and returns what it printed.
 *
 * The output goes through a file. Node would use a named pipe, and starting a program that way
 * never returns inside the box the Windows app runs this server in, which stops the whole
 * server. So nothing here may start a program with `execFile`, `exec` or a piped output.
 *
 * Throws only when that file can't be made: a full disk says nothing about the file looked at.
 */
export async function runTool(binary: string, args: string[], options: ToolOptions): Promise<ToolResult> {
  const file = path.join(os.tmpdir(), `lms-${randomUUID()}.out`)
  const output = await fs.open(file, 'wx+', 0o600)
  try {
    const child = spawn(binary, args, { windowsHide: true, stdio: ['ignore', output.fd, 'ignore'] })
    const ended = await endOf(child, options.timeoutMs)
    if (!ended.ok) return ended

    const { size } = await output.stat()
    if (size > (options.maxOutputBytes ?? DEFAULT_MAX_OUTPUT_BYTES)) return FAILED
    const text = Buffer.alloc(size)
    await output.read(text, 0, size, 0)
    return { ok: true, output: text.toString('utf8') }
  } finally {
    await output.close()
    await fs.rm(file, { force: true })
  }
}

function endOf(child: ChildProcess, timeoutMs: number): Promise<{ ok: true } | (ToolResult & { ok: false })> {
  return new Promise((resolve) => {
    const timer = setTimeout(() => child.kill('SIGKILL'), timeoutMs)
    child.once('error', (error: NodeJS.ErrnoException) => {
      clearTimeout(timer)
      resolve({ ok: false, isMissing: error.code === 'ENOENT' })
    })
    child.once('exit', (code) => {
      clearTimeout(timer)
      resolve(code === 0 ? { ok: true } : { ok: false, isMissing: false })
    })
  })
}
