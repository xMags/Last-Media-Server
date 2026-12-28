import { useState } from 'react'
import { send } from '../api/client'
import type { MyPage } from '../api/types'
import { usePage } from '../app/page'
import { AppsTable } from '../connect/AppsTable'
import { ConnectDialog, type MadeKey } from '../connect/ConnectDialog'
import { Button } from '../controls/buttons'
import { Problem } from '../controls/Dialog'
import { ServerIcon } from '../controls/icons'
import { Section, Setting } from '../controls/panels'
import { useIsAway, useMe } from '../state/session'
import { type Answer, useAnswer } from '../state/useAnswer'
import { PasswordSetting } from './PasswordSetting'
import { SignOutSetting } from './SignOutSetting'
import { ThemeSetting } from './ThemeSetting'
import { VersionSetting } from './VersionSetting'

/** What someone can see and change about their own account. */
export function AccountPage() {
  const { name } = useMe()
  const mine = useAnswer<MyPage>('/me')
  usePage(name)
  return (
    <div className="account">
      <h1>{name}</h1>
      <Problem text={mine.problem} />
      <MyApps mine={mine} />
      <Section title="Settings">
        <div className="box settings">
          <ThemeSetting />
          <PasswordSetting />
          {mine.data && (
            <Setting icon={<ServerIcon />} label="Server">
              {mine.data.serverName}
            </Setting>
          )}
          <VersionSetting />
          <SignOutSetting />
        </div>
      </Section>
    </div>
  )
}

function MyApps({ mine: { data, reload } }: { mine: Answer<MyPage> }) {
  const [isConnecting, setIsConnecting] = useState(false)
  const isAway = useIsAway()
  if (!data) return null
  return (
    <Section
      title="Your apps"
      actions={
        <Button look="main" onClick={() => setIsConnecting(true)} disabled={isAway}>
          Connect an app
        </Button>
      }
    >
      <AppsTable apps={data.keys} path="/me/keys" onChanged={() => void reload()} />
      {isConnecting && (
        <ConnectDialog
          people={[{ id: '', name: data.name }]}
          outside={data.outsideUrl}
          limit={keyLimit(data)}
          makeKey={async ({ app, label }) => {
            const made = await send<MadeKey>('POST', '/me/keys', { app, label })
            void reload()
            return made
          }}
          onClose={() => setIsConnecting(false)}
        />
      )}
    </Section>
  )
}

/** The owner has no limit, and a sign-in of the desktop app isn't a key. */
function keyLimit({ role, keys, keyLimit }: MyPage): string | null {
  const made = keys.filter((key) => key.app !== 'desktop').length
  if (role === 'owner' || made < keyLimit) return null
  return `You've reached ${keyLimit} keys. Disconnect an app you no longer use to make another.`
}
