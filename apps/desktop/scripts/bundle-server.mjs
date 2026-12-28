/**
 * Puts the server beside the app, so that the app can run it without Docker:
 *
 *   target/release/server/
 *     node.exe          the Node this script runs with
 *     dist, drizzle, node_modules, package.json
 *     public            the web page
 *     tools             ffprobe and ffmpeg, and cloudflared where it is installed
 *
 * It is the same server and the same web page as in the Docker image.
 */
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { addCppRuntime, needsCppRuntime } from './cpp-runtime.mjs'
import { addVideoTools } from './video-tools.mjs'

const TUNNEL_TOOL = 'cloudflared.exe'

const desktop = path.resolve(import.meta.dirname, '..')
const repository = path.resolve(desktop, '../..')
const target = path.join(desktop, 'target', 'release', 'server')
const downloads = path.join(desktop, 'target', 'downloads')

async function main() {
  if (process.platform !== 'win32') throw new Error('The bundle holds Windows programs, so it is made on Windows.')

  fs.rmSync(target, { recursive: true, force: true })
  addServer()
  addWebPage()
  fs.copyFileSync(process.execPath, path.join(target, 'node.exe'))
  addAddonRuntime()
  const tools = path.join(target, 'tools')
  fs.mkdirSync(tools)
  await addVideoTools(tools, downloads)
  const hasTunnel = addTunnelTool(tools)

  console.log(`\nThe server is in ${path.relative(repository, target)}`)
  if (!hasTunnel) console.warn(`${TUNNEL_TOOL} isn't on this PC, so the app can't run a tunnel.`)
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

/** Windows looks for it beside the addon, not beside Node. */
function addAddonRuntime() {
  const addons = fs.globSync('node_modules/**/*.node', { cwd: target })
  for (const addon of addons.map((file) => path.join(target, file))) {
    if (needsCppRuntime(addon)) addCppRuntime(path.dirname(addon))
  }
}

function addTunnelTool(folder) {
  const found = findOnPath(TUNNEL_TOOL)
  if (found) fs.copyFileSync(found, path.join(folder, TUNNEL_TOOL))
  return found !== undefined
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

await main()
