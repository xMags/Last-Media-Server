import type { ConnectedApp, KeyApp } from '../api/types'

export const APP_NAMES: Record<ConnectedApp, string> = {
  halo: 'Halo',
  lmp: 'Last Music Player',
  subsonic: 'Subsonic',
  any: 'Any app',
  desktop: 'Desktop app',
}

/** The kinds of app there are ways to connect for. */
export type AppKind = Exclude<KeyApp, 'any'>

/** What someone does in the app, besides entering the address. */
export const SIGN_IN_STEPS: Record<AppKind, string> = {
  halo: 'In Halo, choose Use your own server, enter this address and sign in with your name and password.',
  lmp: 'In Last Music Player, choose Sign in with your own server, enter this address and sign in.',
  subsonic: 'Add a server with this address and your name. The app gets its own key as the password.',
}

/** Something to copy into an app. */
export interface AppDetail {
  label: string
  text: string
  hint?: string
}

/** The address an app is given. Halo and the Player each have a place of their own. */
export function appAddress(app: AppKind, server: string): string {
  const paths: Record<AppKind, string> = { halo: '/halo', lmp: '/music', subsonic: '' }
  return bare(server) + paths[app]
}

/** What to enter besides the key itself, for a key that was just made. `outside` may be empty. */
export function keyDetails(
  app: AppKind,
  key: string,
  person: string,
  { here, outside }: { here: string; outside: string },
): AppDetail[] {
  const server = bare(outside || here)
  if (app === 'halo') return haloDetails(key, here, outside)
  if (app === 'subsonic') {
    return [
      { label: 'Server', text: server },
      { label: 'Username', text: person, hint: 'The key is the password.' },
    ]
  }
  return [
    {
      label: 'Provider URL',
      text: server,
      hint: "In the Player's settings, choose API key, and enter this address and the key.",
    },
    {
      label: 'Playback addon',
      text: `${server}/player`,
      hint: "Or enter this address and the key on the Player's Addons page, to play songs you find from this server.",
    },
  ]
}

function haloDetails(key: string, here: string, outside: string): AppDetail[] {
  const addon = (server: string) => `${bare(server)}/addon/${key}/manifest.json`
  const hint = "Paste it into Halo's add-ons."
  if (!outside) return [{ label: 'Add-on address', text: addon(here), hint }]
  return [
    { label: 'Add-on address', text: addon(outside), hint },
    { label: 'Add-on address at home', text: addon(here) },
  ]
}

/** `lms_••••3f9a`. The desktop app is signed in with a password and has no key. */
export function keyHint(last4: string): string {
  return last4 ? `lms_••••${last4}` : 'Signed in'
}

function bare(address: string): string {
  return address.replace(/\/+$/, '')
}
