/** Downloads that must be exactly the file expected, kept for the next time. */
import { createHash } from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'

/** Returns where `file` is in the folder `cache`, after downloading it if it isn't there yet. */
export async function download({ address, file, checksum, cache }) {
  const target = path.join(cache, file)
  if (fs.existsSync(target) && sha256(fs.readFileSync(target)) === checksum) return target

  console.log(`Downloading ${address}`)
  const answer = await fetch(address)
  if (!answer.ok) throw new Error(`${file} could not be downloaded: ${answer.status}`)
  const content = Buffer.from(await answer.arrayBuffer())
  if (sha256(content) !== checksum) {
    throw new Error(`The download of ${file} is not the expected file.`)
  }

  fs.mkdirSync(cache, { recursive: true })
  fs.writeFileSync(target, content)
  return target
}

function sha256(content) {
  return createHash('sha256').update(content).digest('hex')
}
