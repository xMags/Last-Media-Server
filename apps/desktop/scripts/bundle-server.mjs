/**
 * Puts the server beside the app, so that the app can run it without Docker:
 *
 *   target/release/server/
 *     node.exe          the Node this script runs with
 *     dist, drizzle, node_modules, package.json
 *     public            the web page
 *     tools             ffprobe, ffmpeg and cloudflared, where they are installed
 *
 * It is the same server and the same web page as in the Docker image.
 */
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'

const TOOLS = ['ffprobe.exe', 'ffmpeg.exe', 'cloudflared.exe']

const desktop = path.resolve(import.meta.dirname, '..')
const repository = path.resolve(desktop, '../..')
const target = path.join(desktop, 'target', 'release', 'server')

function main() {
  if (process.platform !== 'win32') throw new Error('The bundle holds Windows programs, so it is made on Windows.')

  fs.rmSync(target, { recursive: true, force: true })
  addServer()
  addWebPage()
  fs.copyFileSync(process.execPath, path.join(target, 'node.exe'))
  const missing = addTools()

  console.log(`\nThe server is in ${path.relative(repository, target)}`)
  if (missing.length) console.warn(`Not on this PC, so left out: ${missing.join(', ')}`)
}

function addServer() {
  pnpm('--filter', '@lms/server', 'build')
  // Real files instead of links into a store, so that the folder can be moved.
  pnpm('--config.node-linker=hoisted', '--filter', '@lms/server', 'deploy', '--prod', '--legacy', target)
}

function addWebPage() {
  const page = path.join(target, 'public')
  pnpm('--filter', '@lms/web', 'exec', 'vite', 'build', '--outDir', page, '--emptyOutDir')
}

/** Copies the tools found on the PATH and returns the names of the others. */
function addTools() {
  const folder = path.join(target, 'tools')
  fs.mkdirSync(folder)
  return TOOLS.filter((tool) => {
    const found = findOnPath(tool)
    if (found) fs.copyFileSync(found, path.join(folder, tool))
    return !found
  })
}

function findOnPath(program) {
  const folders = (process.env.PATH ?? '').split(path.delimiter).filter(Boolean)
  return folders.map((folder) => path.join(folder, program)).find((file) => fs.existsSync(file))
}

function pnpm(...args) {
  // pnpm is a command file on Windows, which only a shell can start. All arguments are ours.
  const quoted = args.map((arg) => `"${arg}"`).join(' ')
  execFileSync(`pnpm ${quoted}`, { cwd: repository, stdio: 'inherit', shell: true })
}

main()
