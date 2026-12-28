import { useState } from 'react'
import { Button } from '../controls/buttons'
import { FILL_IN_HERE, domainHere } from '../library/outside'
import type { Route } from '../library/routes'
import { useIsAway } from '../state/session'
import { useSettings } from '../state/settings'
import { navigate } from './router'

const KEY = 'lms-domain-banner-dismissed'

/**
 * Offers the domain this page was opened at as the server's address for apps: a proxy or
 * tunnel evidently leads here already.
 */
export function DomainOffer({ route }: { route: Route }) {
  const { settings } = useSettings()
  const [declined, setDeclined] = useState(readDeclined)
  const isAway = useIsAway()
  const domain = domainHere(window.location)

  const isOutsidePage = route.page === 'server' && route.section === 'outside'
  if (!domain || !settings || isAway || isOutsidePage) return null
  if (declined === domain || settings.outsideUrl === domain) return null

  const decline = () => {
    setDeclined(domain)
    try {
      localStorage.setItem(KEY, domain)
    } catch {
      // Storage is blocked: the offer returns when the page is loaded again.
    }
  }
  return (
    <div className="domain-offer" role="status">
      <p>You opened this page at {domain}. Should apps use this address too?</p>
      <Button onClick={() => navigate(`/server/outside?${FILL_IN_HERE}`)}>Set up</Button>
      <Button onClick={decline}>Not now</Button>
    </div>
  )
}

function readDeclined(): string | null {
  try {
    return localStorage.getItem(KEY)
  } catch {
    return null
  }
}
