import type { OutsideMode, OutsideView } from '../api/types'

/** Asks for the domain a page was opened at to be filled in. A link can't name one itself. */
export const FILL_IN_HERE = 'here'

/** Where the owner's own proxy runs, which decides how it reaches this server. */
export type ProxyPlace = 'docker' | 'host' | 'other'

const EXAMPLE = 'media.example.com'
const UNKNOWN_HOST = "<this computer's address>"
const IP_ADDRESS = /^\d{1,3}(\.\d{1,3}){3}$/

type Host = Pick<Location, 'hostname' | 'port' | 'origin'>

/** The domain a page is open at, or null for an address that only works at home. */
export function domainHere({ hostname, origin }: Host): string | null {
  const isDomain = hostname.includes('.') && !IP_ADDRESS.test(hostname) && !hostname.includes(':')
  return isDomain && !hostname.endsWith('.local') ? origin : null
}

/** `media.example.com` out of whatever was typed or pasted. */
export function domainOf(typed: string): string {
  const [domain = ''] = withoutScheme(typed.trim()).split(/[/?#]/)
  return domain.toLowerCase()
}

export function withoutScheme(address: string): string {
  return address.replace(/^https?:\/\//i, '')
}

/** Where a proxy sends requests so that they arrive here. */
export function proxyTarget(place: ProxyPlace, serverPort: number, here: Host): string {
  // The server can be reached at another port than it listens on. At a domain there is none to see.
  const port = Number(here.port) || serverPort
  if (place === 'docker') return `host.docker.internal:${port}`
  if (place === 'host') return `localhost:${port}`

  const isIpAddress = IP_ADDRESS.test(here.hostname) && !here.hostname.startsWith('127.')
  const isAtHome = isIpAddress || here.hostname.endsWith('.local')
  return `${isAtHome ? here.hostname : UNKNOWN_HOST}:${port}`
}

export function caddyFile(domain: string, target: string): string {
  return `${domain || EXAMPLE} {
\treverse_proxy ${target}
}`
}

export function nginxSite(domain: string, target: string): string {
  return `server {
    listen 80;
    server_name ${domain || EXAMPLE};

    location / {
        proxy_pass http://${target};
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-Proto $scheme;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_buffering off;
    }
}`
}

/** The name of the DNS record for a domain: `media` for `media.example.com`. */
export function recordName(domain: string): string {
  const parts = domain.split('.')
  return parts.length > 2 ? parts[0]! : 'media'
}

/** Choosing another way in only pauses this one, so its address and token are still there. */
export function pausedLine({ mode, saved, tunnel }: OutsideView, way: OutsideMode): string | null {
  if (way === 'off' || way === mode) return null
  const isSetUp = saved[way] !== '' || (way === 'tunnel' && tunnel.tokenSet)
  if (!isSetUp) return null
  return saved[way] ? `Paused, ${withoutScheme(saved[way])}` : 'Paused'
}
