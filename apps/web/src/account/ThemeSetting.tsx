import { ChoiceBar } from '../controls/fields'
import { MoonIcon } from '../controls/icons'
import { Setting } from '../controls/panels'
import { type ThemeChoice, chooseTheme, useThemeChoice } from '../state/theme'

const THEMES: Array<{ value: ThemeChoice; name: string }> = [
  { value: 'system', name: 'System' },
  { value: 'light', name: 'Light' },
  { value: 'dark', name: 'Dark' },
]

export function ThemeSetting() {
  return (
    <Setting icon={<MoonIcon />} label="Theme" hint="In this browser only">
      <ChoiceBar label="Theme" choices={THEMES} value={useThemeChoice()} onChange={chooseTheme} />
    </Setting>
  )
}
