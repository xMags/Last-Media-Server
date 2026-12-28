/**
 * Makes the setup program and the files that installed apps update from:
 *
 *   target/installer/releases/
 *     LastMediaServer-win-Setup.exe
 *     LastMediaServer-<version>-full.nupkg, and a -delta.nupkg beside an earlier version
 *     releases.win.json
 *
 * The app looks for these in the releases of the repository on GitHub. Nothing is published
 * here. Versions made earlier stay in the folder, as the small updates are made from them.
 */
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { addCppRuntime } from './cpp-runtime.mjs'

/** Also names the folder it is installed to. It must never change, or updates are not found. */
const ID = process.env.LMS_INSTALLER_ID ?? 'LastMediaServer'
const PROGRAM = 'LastMediaServer.exe'

const desktop = path.resolve(import.meta.dirname, '..')
const repository = path.resolve(desktop, '../..')
const built = path.join(desktop, 'target', 'release')
const files = path.join(desktop, 'target', 'installer', 'files')
const releases = path.join(desktop, 'target', 'installer', 'releases')

function main() {
  const version = commonVersion()
  run(process.execPath, path.join(import.meta.dirname, 'bundle-server.mjs'))
  run('cargo', 'build', '--release', '--locked')
  gatherFiles()
  run('dotnet', 'tool', 'restore')
  pack(version)
  console.log(`\nVersion ${version} is in ${path.relative(repository, releases)}`)
}

/** The app and the server are installed together, so they carry the same version. */
function commonVersion() {
  const app = versionIn(/^version = "(.+)"$/m, 'apps/desktop/Cargo.toml')
  const server = versionIn(/"version": "(.+)"/, 'apps/server/package.json')
  const reported = versionIn(/VERSION = '(.+)'/, 'apps/server/src/version.ts')
  if (app !== server || app !== reported) {
    throw new Error(
      `The app is version ${app}, the server ${server}, and the server reports ${reported}. ` +
        'Make them the same.',
    )
  }
  return app
}

function versionIn(pattern, file) {
  const version = pattern.exec(fs.readFileSync(path.join(repository, file), 'utf8'))?.[1]
  if (!version) throw new Error(`There is no version in ${file}.`)
  return version
}

function gatherFiles() {
  fs.rmSync(files, { recursive: true, force: true })
  fs.mkdirSync(files, { recursive: true })
  fs.copyFileSync(path.join(built, PROGRAM), path.join(files, PROGRAM))
  fs.cpSync(path.join(built, 'server'), path.join(files, 'server'), { recursive: true })
  fs.copyFileSync(path.join(repository, 'LICENSE'), path.join(files, 'LICENSE.txt'))
  addCppRuntime(files)
}

function pack(version) {
  run(
    'dotnet', 'vpk', 'pack',
    '--packId', ID,
    '--packVersion', version,
    '--runtime', 'win-x64',
    '--noPortable',
    '--packDir', files,
    '--mainExe', PROGRAM,
    '--packTitle', 'Last Media Server',
    '--packAuthors', 'Last Media Server',
    '--icon', path.join(desktop, 'crates', 'app', 'icons', 'app.ico'),
    '--shortcuts', 'StartMenuRoot',
    '--outputDir', releases,
  )
}

function run(program, ...args) {
  execFileSync(program, args, { cwd: desktop, stdio: 'inherit' })
}

main()
