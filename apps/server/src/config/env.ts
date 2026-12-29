import path from 'node:path'
import { z } from 'zod'

/**
 * Only what must be known before the database opens. Everything the owner may
 * change at runtime lives in the settings table and the console instead.
 */
const EnvSchema = z.object({
  LMS_CONFIG_DIR: z.string().min(1).default('/config'),
  LMS_MEDIA_ROOT: z.string().min(1).optional(),
  LMS_HOST: z.string().min(1).default('0.0.0.0'),
  LMS_PORT: z.coerce.number().int().min(1).max(65535).default(4810),
  LMS_LOG_LEVEL: z.enum(['debug', 'info', 'warn', 'error']).default('info'),
  LMS_SETUP_CODE_FILE: z.string().min(1).optional(),
  LMS_DOOR: z.string().min(1).optional(),
  LMS_ALLOWED_FILE: z.string().min(1).optional(),
  LMS_STOP_WITH_STDIN: z.enum(['0', '1']).default('0'),
})

/** How the server reaches out of its box, and what it may see. */
export interface Box {
  /** The pipe that connections come in by, as nobody on the PC can connect to a port in the box. */
  door: string
  /** Where the app writes what the owner has allowed. */
  allowedFile: string
}

export interface Env {
  configDir: string
  /** The folder every library has to be in. Null on Windows, where any folder of the PC may be picked. */
  mediaRoot: string | null
  /** What the server runs in, which decides how the owner reaches other folders. */
  runsIn: 'docker' | 'windows'
  host: string
  port: number
  logLevel: 'debug' | 'info' | 'warn' | 'error'
  /** Where the setup code is also written, for an app on the same PC to read. */
  setupCodeFile: string | null
  /** Windows has no polite way to stop a program from outside, so the one that started it closes its input. */
  stopWithStdin: boolean
  /** Set in the Windows app, which runs the server in a box of Windows'. */
  box: Box | null
}

export function loadEnv(source: NodeJS.ProcessEnv = process.env, platform = process.platform): Env {
  const parsed = EnvSchema.safeParse(source)
  if (!parsed.success) {
    const issues = parsed.error.issues.map((i) => `${i.path.join('.')}: ${i.message}`).join('; ')
    throw new Error(`Invalid environment: ${issues}`)
  }
  const e = parsed.data
  const isWindows = platform === 'win32'
  const mediaRoot = e.LMS_MEDIA_ROOT ?? (isWindows ? null : '/media')
  return {
    configDir: path.resolve(e.LMS_CONFIG_DIR),
    mediaRoot: mediaRoot && path.resolve(mediaRoot),
    runsIn: isWindows ? 'windows' : 'docker',
    host: e.LMS_HOST,
    port: e.LMS_PORT,
    logLevel: e.LMS_LOG_LEVEL,
    setupCodeFile: e.LMS_SETUP_CODE_FILE ?? null,
    stopWithStdin: e.LMS_STOP_WITH_STDIN === '1',
    box: boxOf(e.LMS_DOOR, e.LMS_ALLOWED_FILE),
  }
}

function boxOf(door: string | undefined, allowedFile: string | undefined): Box | null {
  if (!door && !allowedFile) return null
  // With only one of them the server would run without its walls, or without a way in.
  if (!door || !allowedFile) throw new Error('Invalid environment: LMS_DOOR and LMS_ALLOWED_FILE belong together')
  return { door, allowedFile }
}
