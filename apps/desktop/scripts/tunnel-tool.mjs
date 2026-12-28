/** The program that runs a Cloudflare Tunnel, in the version the Docker image has too. */
import fs from 'node:fs'
import path from 'node:path'
import { download } from './download.mjs'

const VERSION = '2026.12.2'
const NAME = 'cloudflared-windows-amd64.exe'
const SHA256 = '6957105acaf646bd45a85f651057bde93738a7124dc41d6324f8abfe530a7264'
const RELEASES = 'https://github.com/cloudflare/cloudflared/releases/download'

/** Puts the program into `folder`. The download is kept in `cache` for the next time. */
export async function addTunnelTool(folder, cache) {
  const program = await download({
    address: `${RELEASES}/${VERSION}/${NAME}`,
    file: `${VERSION}-${NAME}`,
    checksum: SHA256,
    cache,
  })
  fs.copyFileSync(program, path.join(folder, 'cloudflared.exe'))
}
