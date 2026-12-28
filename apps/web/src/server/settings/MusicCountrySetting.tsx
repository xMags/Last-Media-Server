import { ChartsIcon } from '../../controls/icons'
import { countries } from '../../library/countries'
import { useIsAway } from '../../state/session'
import { changeSettings, useSettings } from '../../state/settings'
import { ChoiceSetting } from './ChoiceSetting'

const CHOICES = [
  { value: '', name: 'The whole world' },
  ...countries().map(({ code, name }) => ({ value: code, name })),
]

/** Whose charts music add-ons show: one choice for all of them. An app with its own country uses that. */
export function MusicCountrySetting() {
  const { settings } = useSettings()
  const isAway = useIsAway()
  if (!settings) return null
  return (
    <ChoiceSetting
      icon={<ChartsIcon />}
      label="Music charts from"
      choices={CHOICES}
      value={settings.musicCountry}
      isLocked={isAway}
      onSave={(musicCountry) => changeSettings({ musicCountry })}
    />
  )
}
