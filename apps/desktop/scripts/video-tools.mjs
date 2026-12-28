/**
 * The ffmpeg and ffprobe that go with the server on Windows. Both share their libraries, which
 * makes them a third of the size of two separate programs. It has to be a GPL build: the
 * others lack filters that the server makes posters with.
 */
import { execFileSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'
import { download } from './download.mjs'

// Builds made at the end of a month are kept for two years, others only for days.
const RELEASE = 'autobuild-2026-11-30-12-45'
const NAME = 'ffmpeg-n9.1-7-gb19b76de55-win64-gpl-shared-9.1'
const SHA256 = '65b78c3dd8e2885e1ac98f8ff39ae04fde4d88e9373fe30f24b87a4644ff3df4'
const ADDRESS = `https://github.com/BtbN/FFmpeg-Builds/releases/download/${RELEASE}/${NAME}.zip`

/** Puts the tools into `folder`. The download is kept in `cache` for the next time. */
export async function addVideoTools(folder, cache) {
  const archive = await download({
    address: ADDRESS,
    file: `${NAME}.zip`,
    checksum: SHA256,
    cache,
  })
  const unpacked = path.join(cache, NAME)
  fs.rmSync(unpacked, { recursive: true, force: true })
  execFileSync(windowsTar(), ['-xf', archive, '-C', cache], { stdio: 'inherit' })

  const programs = path.join(unpacked, 'bin')
  const wanted = fs.readdirSync(programs).filter((file) => file !== 'ffplay.exe')
  for (const file of wanted) fs.copyFileSync(path.join(programs, file), path.join(folder, file))
  fs.copyFileSync(path.join(unpacked, 'LICENSE.txt'), path.join(folder, 'ffmpeg-license.txt'))
  fs.rmSync(unpacked, { recursive: true })
}

/** The tar of Windows reads zip files. Another one may come first on the PATH. */
function windowsTar() {
  return path.join(process.env.SystemRoot ?? 'C:\\Windows', 'System32', 'tar.exe')
}
