/** Talks to the server's /api routes. Errors arrive as `{code, message}`. */

export class ApiError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message)
  }

  /** The server didn't answer at all. */
  get isUnreachable(): boolean {
    return this.code === UNREACHABLE
  }
}

/** An answer, or `isSame` when nothing changed since the one with this tag. */
export type Fresh<T> = { isSame: true } | { isSame: false; answer: T; tag: string | null }

const UNREACHABLE = 'unreachable'
const FAILED = "That didn't work. Try again."

type Listener = (event: 'answered' | 'unreachable' | 'signedOut') => void
const listeners = new Set<Listener>()

/** Tells what every request learns about the connection and the sign-in. */
export function onConnection(listener: Listener): () => void {
  listeners.add(listener)
  return () => listeners.delete(listener)
}

export async function get<T>(path: string): Promise<T> {
  return (await request('GET', path)).json() as Promise<T>
}

export async function getFresh<T>(path: string, tag: string | null): Promise<Fresh<T>> {
  const response = await request('GET', path, { headers: tag ? { 'if-none-match': tag } : {} })
  if (response.status === 304) return { isSame: true }
  return { isSame: false, answer: (await response.json()) as T, tag: response.headers.get('etag') }
}

export async function send<T = void>(
  method: 'POST' | 'PUT' | 'PATCH' | 'DELETE',
  path: string,
  body?: unknown,
): Promise<T> {
  const init: RequestInit = {}
  if (method !== 'DELETE') {
    init.headers = { 'content-type': 'application/json' }
    init.body = JSON.stringify(body ?? {})
  }
  const response = await request(method, path, init)
  if (response.status === 204) return undefined as T
  return response.json() as Promise<T>
}

export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : FAILED
}

async function request(method: string, path: string, init: RequestInit = {}): Promise<Response> {
  let response: Response
  try {
    response = await fetch(`/api${path}`, { ...init, method, credentials: 'same-origin' })
  } catch {
    throw unreachable()
  }
  if (response.ok || response.status === 304) {
    tell('answered')
    return response
  }

  const problem = (await response.json().catch(() => null)) as { code?: string; message?: string } | null
  // The server always says what is wrong. Without that, something in front of it answered.
  if (!problem?.code && response.status >= 500) throw unreachable()

  tell(response.status === 401 && problem?.code === 'signed_out' ? 'signedOut' : 'answered')
  throw new ApiError(response.status, problem?.code ?? 'error', problem?.message ?? FAILED)
}

function unreachable(): ApiError {
  tell('unreachable')
  return new ApiError(0, UNREACHABLE, "Can't reach the server.")
}

function tell(event: Parameters<Listener>[0]) {
  for (const listener of listeners) listener(event)
}
