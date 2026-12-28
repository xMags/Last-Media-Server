import { useSaving } from '../../controls/Dialog'
import { type SettingsChange, changeSettings } from '../../state/settings'

/** Saves one setting as soon as it is changed. */
export function useSettingChange() {
  const { isBusy, problem, run } = useSaving()
  const change = (next: SettingsChange) => void run(() => changeSettings(next))
  return { isBusy, problem, change }
}
