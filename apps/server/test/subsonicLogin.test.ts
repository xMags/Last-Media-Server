import { createHash } from 'node:crypto'
import { describe, expect, it, vi } from 'vitest'
import { makeServer } from './helpers.js'

const password = 'café + tea & 水'
const encoded = 'enc:' + Buffer.from(password).toString('hex')
const credentials = new URLSearchParams({ u: 'ada', p: password }).toString()
const wrongPassword = { status: 'failed', error: { code: 40 } }

describe('Subsonic account passwords', () => {
  it('checks plain and hex passwords over HTTP without opening sessions or creating keys', async () => {
    const s = makeServer()
    const cookie = await s.claim('Ada', password)
    const server = await s.listen()
    const ping = await fetch(`${server}/rest/ping.view?${credentials}&f=json&v=1.16.1&c=test`)
    expect(ping.headers.has('set-cookie')).toBe(false)
    expect(ping.headers.get('cache-control')).toBe('no-store')
    expect(await ping.json()).toMatchObject({ 'subsonic-response': { status: 'ok' } })

    const profile = await fetch(`${server}/rest/getUser`, {
      method: 'POST',
      body: new URLSearchParams({ u: 'Ada', p: encoded, c: 'test', v: '1.16.1' }),
    })
    expect(await profile.text()).toContain('<user username="Ada"')
    expect(await (await s.request('/api/keys', { cookie })).json()).toEqual([])
  })

  it('refuses malformed enc: values, wrong passwords and account passwords sent as tokens', async () => {
    const s = makeServer()
    await s.claim('Ada', password)
    const salt = 'random-salt'
    const token = createHash('md5').update(password + salt).digest('hex')
    for (const auth of [`p=${encoded}f`, `p=${encoded}zz`, 'p=wrong', `s=${salt}&t=${token}`]) {
      expect(await call(s, 'ping', `u=Ada&${auth}`)).toMatchObject(wrongPassword)
    }
    expect(await call(s, 'ping', 'u=unknown&p=wrong')).toMatchObject(wrongPassword)
  })

  it('honours a password change even if it happens during verification', async () => {
    const s = makeServer()
    const cookie = await s.claim('Ada', password)
    const check = s.deps.passwordSignIn.check.bind(s.deps.passwordSignIn)
    vi.spyOn(s.deps.passwordSignIn, 'check').mockImplementationOnce(async (...args) => {
      const result = await check(...args)
      const changed = await s.request('/api/auth/password', {
        cookie,
        body: { current: password, next: 'new passphrase' },
      })
      expect(changed.status).toBe(204)
      return result
    })

    expect(await call(s, 'ping', credentials)).toMatchObject(wrongPassword)
    expect(await call(s, 'ping', credentials)).toMatchObject(wrongPassword)
    expect(await call(s, 'ping', 'u=Ada&p=new+passphrase')).toMatchObject({ status: 'ok' })
  })

  it('lets parallel sync requests share only a matching in-flight password check', async () => {
    const s = makeServer()
    await s.claim('Ada', password)
    const check = vi.spyOn(s.deps.passwordSignIn, 'check')
    const requests = Array.from({ length: 15 }, () => call(s, 'ping', credentials))
    const bad = call(s, 'ping', 'u=Ada&p=wrong')
    for (const reply of await Promise.all(requests)) expect(reply.status).toBe('ok')
    expect(await bad).toMatchObject(wrongPassword)
    expect(check).toHaveBeenCalledTimes(2)

    expect(await call(s, 'ping', credentials)).toMatchObject({ status: 'ok' })
    expect(check).toHaveBeenCalledTimes(3)
  })

  it('shares failed attempts with the console and keeps app keys working during a lockout', async () => {
    const s = makeServer()
    const cookie = await s.claim('Ada', password)
    const { key } = await makeKey(s, cookie, 'subsonic')
    for (let attempt = 0; attempt < 10; attempt++) {
      expect(await call(s, 'ping', 'u=Ada&p=wrong')).toMatchObject(wrongPassword)
    }
    const blocked = await s.request(`/rest/ping?${credentials}&f=json`)
    expect(Number(blocked.headers.get('retry-after'))).toBeGreaterThan(0)
    expect((await blocked.json())['subsonic-response']).toMatchObject(wrongPassword)
    const consoleLogin = await s.request('/api/auth/login', { body: { name: 'Ada', password } })
    expect(consoleLogin.status).toBe(429)
    expect(await call(s, 'ping', `u=Ada&p=${key}`)).toMatchObject({ status: 'ok' })
  })
})

describe('OpenSubsonic login', () => {
  it('advertises sign-in methods before login and keeps account and library calls private', async () => {
    const s = makeServer()
    const discovery = await call(s, 'getOpenSubsonicExtensions.view', 'v=1.16.1&c=test')
    expect(discovery.status).toBe('ok')
    expect(discovery.openSubsonicExtensions).toContainEqual({ name: 'apiKeyAuthentication', versions: [1] })
    for (const method of ['ping', 'getUser', 'getMusicFolders', 'stream']) {
      expect(await call(s, method, '')).toMatchObject({ status: 'failed', error: { code: 10 } })
    }
  })

  it('returns only the key owner name and stops accepting revoked or unrelated keys', async () => {
    const s = makeServer()
    const cookie = await s.claim('Ada', password)
    for (const app of ['any', 'subsonic']) {
      const { id, key } = await makeKey(s, cookie, app)
      const auth = `apiKey=${key}`
      expect((await call(s, 'tokenInfo.view', auth)).tokenInfo).toEqual({ username: 'Ada' })
      const xml = await s.request(`/rest/tokenInfo?${auth}`)
      expect(await xml.text()).toContain('<tokenInfo username="Ada"/>')
      await s.request(`/api/me/keys/${id}`, { method: 'DELETE', cookie })
      expect((await call(s, 'tokenInfo', auth)).error.code).toBe(44)
    }
    const { key } = await makeKey(s, cookie, 'lmp')
    for (const auth of [`apiKey=${key}`, 'apiKey=', credentials]) {
      expect((await call(s, 'tokenInfo', auth)).error.code).toBe(44)
    }
  })

  it('accepts an any-app key directly but requires a dedicated key for salted tokens', async () => {
    const s = makeServer()
    const cookie = await s.claim('Ada', password)
    const { key } = await makeKey(s, cookie, 'any')
    const token = createHash('md5').update(key + 'test-salt').digest('hex')
    expect(await call(s, 'ping', `u=ada&p=${key}`)).toMatchObject({ status: 'ok' })
    expect(await call(s, 'ping', `u=ada&t=${token}&s=test-salt`)).toMatchObject(wrongPassword)
  })

  it('rejects mixed login methods even across the query and form', async () => {
    const s = makeServer()
    const cookie = await s.claim('Ada', password)
    const { key } = await makeKey(s, cookie, 'subsonic')
    for (const body of ['u=', 'p=wrong', 't=wrong', 's=salt']) {
      const response = await s.request(`/rest/ping?apiKey=${key}&f=json`, {
        headers: { 'content-type': 'application/x-www-form-urlencoded' },
        body,
      })
      expect((await response.json())['subsonic-response'].error.code).toBe(43)
    }
    expect((await call(s, 'ping', `u=Ada&p=${key}&t=bad&s=salt`)).error.code).toBe(43)
  })
})

type Server = ReturnType<typeof makeServer>

async function call(s: Server, method: string, query: string) {
  const response = await s.request(`/rest/${method}?f=json&${query}`)
  return (await response.json())['subsonic-response']
}

async function makeKey(s: Server, cookie: string, app: string) {
  const response = await s.request('/api/me/keys', { cookie, body: { app, label: 'Phone' } })
  expect(response.status).toBe(201)
  return response.json()
}
