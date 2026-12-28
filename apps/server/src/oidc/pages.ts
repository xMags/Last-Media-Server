/**
 * The few pages the built-in sign-in service shows in a browser: sign in,
 * sign out, a TV's code, and errors. Plain server-rendered HTML with no script,
 * so the strict content policy below holds. Their look, `/sign-in/sign-in.css`, is one of the web
 * page's files (`apps/web/public/sign-in`).
 */
import { VERSION } from '../version.js'

/** No script, nothing from elsewhere, never framed. */
export const PAGE_CSP = "default-src 'none'; style-src 'self'; font-src 'self'; img-src 'self'; base-uri 'none'; frame-ancestors 'none'"

/** The same drawing as `controls/Logo.tsx` in apps/web. */
const LOGO = `<svg class="logo" viewBox="32 16 193 224" fill="currentColor" aria-hidden="true">
<path d="M32 36A20 20 0 0 1 62.3 18.9L148.4 70.7A5 5 0 0 1 145.8 80L37 80A5 5 0 0 1 32 75Z"/>
<path d="M32 101A5 5 0 0 1 37 96L189 96A5 5 0 0 1 191.5 96.7L215 110.9A20 20 0 0 1 215 145.1L191.5 159.3A5 5 0 0 1 189 160L37 160A5 5 0 0 1 32 155Z"/>
<path d="M32 181A5 5 0 0 1 37 176L145.8 176A5 5 0 0 1 148.4 185.3L62.3 237.1A20 20 0 0 1 32 220Z"/>
</svg>`

/** The same parts as `entry/FilmReel.tsx` in apps/web. */
const FILM_REEL = `<div class="film" aria-hidden="true"></div>
<div class="reel" aria-hidden="true">
<div class="reel-film"></div>
<img class="reel-face" src="/sign-in/reel.svg" alt="">
<div class="reel-light"></div>
</div>`

export const PAGE_HEADERS: Record<string, string> = {
  'content-type': 'text/html; charset=utf-8',
  'content-security-policy': PAGE_CSP,
  'x-content-type-options': 'nosniff',
  // Not no-referrer: with that, browsers send `Origin: null` on the page's own form, and the
  // sign-in refuses forms whose origin isn't this server. same-origin still sends nothing elsewhere.
  'referrer-policy': 'same-origin',
  'cache-control': 'no-store',
  'x-frame-options': 'DENY',
}

export function escapeHtml(value: string): string {
  return value.replace(/[&<>"']/g, (ch) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[ch] ?? ch)
}

interface AppSignIn {
  serverName: string
  appName: string
  /** Where the form is sent, and where Cancel leads. */
  action: string
  abort: string
}

export function signInPage(opts: AppSignIn & { name?: string; error?: string }): string {
  const { serverName, appName, name = '', error } = opts
  const focusOn = name ? 'password' : 'name'
  const autofocus = (field: string) => (field === focusOn ? 'autofocus' : '')
  return page(
    'Sign in',
    serverName,
    `<h1 class="unseen">Sign in</h1>
${whatTheAppWants(appName, serverName)}
<form method="post" action="${escapeHtml(opts.action)}">
<label>Name<input name="name" value="${escapeHtml(name)}" autocomplete="username" required maxlength="64" ${autofocus('name')}></label>
<label>Password<input name="password" type="password" autocomplete="current-password" required maxlength="256" ${autofocus('password')}></label>
${problem(error)}
<div class="actions">
<button type="submit" class="button main">Sign in</button>
<a class="button" href="${escapeHtml(opts.abort)}">Cancel</a>
</div>
</form>`,
  )
}

export function confirmPage(opts: AppSignIn & { name: string }): string {
  const { serverName, appName, name } = opts
  return page(
    `Continue to ${appName}`,
    serverName,
    `<h1>Continue as ${escapeHtml(name)}?</h1>
${whatTheAppWants(appName, serverName)}
<form method="post" action="${escapeHtml(opts.action)}">
<div class="actions">
<button type="submit" class="button main" autofocus>Continue</button>
<a class="button" href="${escapeHtml(opts.abort)}">Cancel</a>
</div>
</form>`,
  )
}

/** `form` is the library's own sign-out form (it carries its anti-forgery field); the buttons submit it. */
export function signOutPage(serverName: string, form: string): string {
  return page(
    'Sign out',
    serverName,
    `<h1>Sign out?</h1>
<p>This signs you out of <b>${escapeHtml(serverName)}</b> in this browser.</p>
${form}
<div class="actions">
<button type="submit" class="button main danger" form="op.logoutForm" name="logout" value="yes" autofocus>Sign out</button>
<button type="submit" class="button" form="op.logoutForm">Stay signed in</button>
</div>`,
  )
}

/**
 * Where a TV's code is typed. `form` is the library's own code form (it
 * carries its anti-forgery field and the code box); the button submits it.
 */
export function deviceCodePage(serverName: string, form: string, error?: string): string {
  return page(
    'Sign in a TV',
    serverName,
    `<h1 class="unseen">Sign in a TV</h1>
<p>Enter the code shown on your TV.</p>
${form}
${problem(error)}
<div class="actions">
<button type="submit" class="button main" form="op.deviceInputForm">Continue</button>
</div>`,
  )
}

/**
 * Asked before a TV's sign-in goes on, so a code someone else sent can't
 * sign their device in to this account unnoticed. `form` is the library's
 * confirmation form; both buttons submit it, Cancel with `abort`.
 */
export function deviceConfirmPage(opts: { serverName: string; appName: string; userCode: string; form: string }): string {
  return page(
    `Sign in ${opts.appName} on a TV`,
    opts.serverName,
    `<h1>Sign in ${escapeHtml(opts.appName)} on your TV?</h1>
<p>Continue only if your TV shows this code. If you didn't start this, cancel.</p>
<div class="code">${escapeHtml(opts.userCode)}</div>
${opts.form}
<div class="actions">
<button type="submit" class="button main" form="op.deviceConfirmForm" autofocus>Continue</button>
<button type="submit" class="button" form="op.deviceConfirmForm" name="abort" value="yes">Cancel</button>
</div>`,
  )
}

export function messagePage(serverName: string, title: string, text: string): string {
  return page(title, serverName, `<h1>${escapeHtml(title)}</h1><p>${escapeHtml(text)}</p>`)
}

function page(title: string, serverName: string, body: string): string {
  return `<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="robots" content="noindex">
<link rel="icon" type="image/svg+xml" href="/favicon.svg">
<title>${escapeHtml(`${title} · ${serverName}`)}</title>
<link rel="stylesheet" href="/sign-in/sign-in.css">
</head>
<body>
<div class="stage">
<div class="deck">
${FILM_REEL}
<main class="sleeve">
<div class="sleeve-line">${LOGO}<span>${escapeHtml(serverName)}</span></div>
<p class="wordmark">Last <span>Media</span></p>
${body}
<div class="sleeve-line sleeve-foot"><span class="sleeve-status">Connected</span><span>Version ${VERSION}</span></div>
</main>
</div>
</div>
</body>
</html>`
}

function whatTheAppWants(appName: string, serverName: string): string {
  return `<p><b>${escapeHtml(appName)}</b> wants to use your account on <b>${escapeHtml(serverName)}</b>.</p>`
}

function problem(text: string | undefined): string {
  return text ? `<p class="problem" role="alert">${escapeHtml(text)}</p>` : ''
}
