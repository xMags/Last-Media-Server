import { useEffect } from 'react'
import { EntryPage } from '../entry/EntryForm'
import { InvitePage } from '../entry/InvitePage'
import { SetUpPage } from '../entry/SetUpPage'
import { SignInPage } from '../entry/SignInPage'
import { inviteToken } from '../library/routes'
import { startSession, useSession } from '../state/session'
import { usePlace } from './router'
import { Shell } from './Shell'

export function App() {
  const token = inviteToken(usePlace().path)
  // An invite link needs no sign-in, so it is shown whatever the state of this browser.
  return token ? <InvitePage token={token} /> : <Main />
}

function Main() {
  const session = useSession()
  useEffect(startSession, [])

  switch (session.kind) {
    case 'starting':
      return null
    case 'unreachable':
      return <EntryPage title="Can't reach the server" text="Trying again." status="No connection" />
    case 'setup':
      return <SetUpPage />
    case 'signedOut':
      return <SignInPage hasEnded={session.hasEnded} />
    case 'signedIn':
      return <Shell />
  }
}
