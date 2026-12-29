import fs from 'node:fs'
import path from 'node:path'
import http from 'node:http'
import { createRequestListener } from './app.js'
import { safeFetch } from './halo/core/safeFetch.js'
import { ownerExists } from './admin/setup.js'
import { loadOrCreateSecret } from './auth/secret.js'
import { SetupCode } from './auth/setupCode.js'
import { PasswordSignIn } from './auth/passwordSignIn.js'
import { loadEnv } from './config/env.js'
import { getSetting } from './config/settings.js'
import type { AppDeps } from './context.js'
import { type Db, openDb } from './db/client.js'
import { libraryFolders } from './db/schema.js'
import { findWebDir } from './http/static.js'
import { HostLink } from './door/hostLink.js'
import { takeFromDoor } from './door/visitors.js'
import { AppFolderAccess, unlimitedAccess } from './library/folderAccess.js'
import { createFfprobe } from './library/probe.js'
import { MusicScanner } from './library/music.js'
import { Scanner } from './library/scanner.js'
import { ScanScheduler } from './library/scheduler.js'
import { addDefaultAddons } from './links/defaults.js'
import { LinkedMusic } from './links/linkedMusic.js'
import { LinkedServices } from './links/service.js'
import { LocalTunnel } from './outside/localTunnel.js'
import { OutsideAccess } from './outside/service.js'
import { TunnelRunner } from './outside/tunnel.js'
import { ArtworkCache } from './metadata/artwork.js'
import { createFfmpegStillMaker, VideoStills } from './media/stills.js'
import { createCinemeta } from './metadata/cinemeta.js'
import { TmdbKey } from './metadata/tmdbKey.js'
import { createLogger } from './log.js'
import { SignInService } from './oidc/service.js'
import { VERSION } from './version.js'

const CLOUDFLARED = '/usr/local/bin/cloudflared'
/** How often linked add-ons are asked again what they are and can do. */
const MANIFEST_REFRESH_MS = 6 * 60 * 60 * 1000

function main(): void {
  const env = loadEnv()
  const log = createLogger(env.logLevel)
  fs.mkdirSync(env.configDir, { recursive: true })
  if (env.box) useOwnTemporaryFolder(env.configDir)

  const database = openDb(path.join(env.configDir, 'lms.db'))
  const secret = loadOrCreateSecret(env.configDir)
  const now = () => new Date()
  const passwordSignIn = new PasswordSignIn(database.db)
  const metadata = createCinemeta(log)
  const artwork = new ArtworkCache(path.join(env.configDir, 'artwork'), log)
  const stills = new VideoStills(path.join(env.configDir, 'stills'), log, createFfmpegStillMaker(log))
  const host = new HostLink()
  const folderAccess = env.box ? new AppFolderAccess(env.box.allowedFile, host) : unlimitedAccess
  const scanner = new Scanner({ db: database.db, log, prober: createFfprobe(), metadata, now, artwork, stills, folderAccess, music: new MusicScanner(database.db, log, now) })
  const links = new LinkedServices({ db: database.db, secret, log, now })
  const deps: AppDeps = {
    db: database.db,
    env,
    secret,
    setupCode: new SetupCode(null),
    log,
    now,
    scanner,
    folderAccess,
    metadata,
    artwork,
    stills,
    tmdb: new TmdbKey({ db: database.db, secret, log, fetch: safeFetch }),
    links,
    linkedMusic: new LinkedMusic(links, () => getSetting(database.db, 'musicCountry')),
    passwordSignIn,
    oidc: new SignInService({ db: database.db, secret, configDir: env.configDir, log, signIn: passwordSignIn }),
    outside: new OutsideAccess({
      db: database.db,
      secret,
      log,
      port: env.port,
      // It leads back to this PC, where nothing in the box may go, so there the app runs it.
      tunnel: new TunnelRunner({ program: env.box ? host : localTunnel(), log, now }),
    }),
    onConfigChanged: () => {
      host.tellUsedFolders(folderPaths(database.db))
      scheduler.refresh()
    },
    // Docker copies the console next to the server; in a checkout it sits in apps/web.
    webDir: findWebDir([
      process.env.LMS_WEB_DIR,
      path.resolve(import.meta.dirname, '../public'),
      path.resolve(import.meta.dirname, '../../web/dist'),
    ]),
  }
  const scheduler = new ScanScheduler(database.db, scanner, log, now)

  const added = addDefaultAddons(database.db, now())
  if (added) log.info('Added the default add-ons', { count: added })
  void links.fillManifests({ all: true })
  const manifestTimer = setInterval(() => void links.fillManifests({ all: true }), MANIFEST_REFRESH_MS)

  if (env.setupCodeFile) fs.rmSync(env.setupCodeFile, { force: true })
  if (!ownerExists(deps)) {
    deps.setupCode = createSetupCode(env.setupCodeFile)
    log.raw([
      '',
      '  Last Media Server is ready to set up.',
      `  Open http://<this server>:${env.port} and enter this setup code:`,
      '',
      `      ${deps.setupCode.display}`,
      '',
      '  The code changes each time the server starts, until setup is done.',
      '',
    ])
  }

  host.tellUsedFolders(folderPaths(database.db))
  scheduler.start()
  deps.outside.resume()
  const server = http.createServer(createRequestListener(deps))
  if (env.box) takeFromDoor(server, (socket) => host.attach(socket))
  const address = env.box ? { path: env.box.door } : { port: env.port, host: env.host }
  server.listen(address, () => {
    log.info('Listening', { version: VERSION, address: env.box?.door ?? `${env.host}:${env.port}`, config: env.configDir })
  })

  let stopping = false
  const shutdown = (signal: string) => {
    if (stopping) return
    stopping = true
    log.info('Shutting down', { signal })
    scheduler.stop()
    clearInterval(manifestTimer)
    void deps.outside.shutdown()
    host.close()
    server.close(() => {
      database.close()
      process.exit(0)
    })
    // Don't hang on keep-alive connections forever.
    setTimeout(() => {
      database.close()
      process.exit(0)
    }, 5000).unref()
  }
  process.on('SIGTERM', () => shutdown('SIGTERM'))
  process.on('SIGINT', () => shutdown('SIGINT'))
  if (env.stopWithStdin) {
    process.stdin.on('end', () => shutdown('stdin closed'))
    process.stdin.on('error', () => shutdown('stdin closed'))
    process.stdin.resume()
  }
}

/**
 * Windows gives a program in a box a temporary folder of its own choice, which isn't always there.
 * What a server that crashed left behind goes at the next start.
 */
function useOwnTemporaryFolder(configDir: string): void {
  const folder = path.join(configDir, 'tmp')
  fs.rmSync(folder, { recursive: true, force: true })
  fs.mkdirSync(folder, { recursive: true })
  process.env.TEMP = folder
  process.env.TMP = folder
}

/** The Docker image ships cloudflared in its own place; anywhere else it's looked up on PATH. */
function localTunnel(): LocalTunnel {
  return new LocalTunnel({ binary: fs.existsSync(CLOUDFLARED) ? CLOUDFLARED : 'cloudflared' })
}

function folderPaths(db: Db): string[] {
  return db.select({ path: libraryFolders.path }).from(libraryFolders).all().map((folder) => folder.path)
}

/** Only the account that runs the server can read the file, which is what the code has to prove. */
function createSetupCode(file: string | null): SetupCode {
  if (!file) return new SetupCode()
  const code = new SetupCode(undefined, () => fs.rmSync(file, { force: true }))
  fs.writeFileSync(file, code.display ?? '', { mode: 0o600 })
  return code
}

main()
