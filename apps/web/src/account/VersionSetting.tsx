import { InfoIcon } from '../controls/icons'
import { Setting } from '../controls/panels'
import { useServerVersion } from '../state/serverVersion'

export function VersionSetting() {
  const version = useServerVersion()
  if (!version) return null
  return (
    <Setting icon={<InfoIcon />} label="Version">
      <span>{version}</span>
    </Setting>
  )
}
