import { useEffect, useState } from 'react'
import { InfoIcon } from '../controls/icons'
import { Setting } from '../controls/panels'
import { useIsAway } from '../state/session'

export function VersionSetting() {
  const version = useServerVersion()
  if (!version) return null
  return (
    <Setting icon={<InfoIcon />} label="Version">
      <span>{version}</span>
    </Setting>
  )
}

/** Told to anyone at the server's own address, outside its other routes. */
function useServerVersion(): string | null {
  const isAway = useIsAway()
  const [version, setVersion] = useState<string | null>(null)

  useEffect(() => {
    if (isAway) return
    let isCurrent = true
    readVersion().then(
      (answer) => isCurrent && setVersion(answer),
      // The page is complete without it.
      () => undefined,
    )
    return () => {
      isCurrent = false
    }
  }, [isAway])
  return version
}

async function readVersion(): Promise<string> {
  const response = await fetch('/health')
  const { version } = (await response.json()) as { version: string }
  return version
}
