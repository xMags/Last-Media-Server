import type { ReactNode } from 'react'
import { useSaving } from '../../controls/Dialog'
import type { Choice } from '../../controls/fields'
import { Menu } from '../../controls/Menu'
import { Setting } from '../../controls/panels'

interface ChoiceSettingProps<T> {
  icon: ReactNode
  label: string
  hint?: string
  choices: Array<Choice<T>>
  value: T
  isLocked: boolean
  onSave: (value: T) => Promise<void>
}

/** One of many choices, saved as soon as it is made. */
export function ChoiceSetting<T extends string | number>(props: ChoiceSettingProps<T>) {
  const { icon, label, hint, choices, value, isLocked, onSave } = props
  const { isBusy, problem, run } = useSaving()
  const isListed = choices.some((choice) => choice.value === value)
  // What was set in another way is still shown, as the server writes it.
  const all = isListed ? choices : [...choices, { value, name: String(value) }]
  return (
    <Setting icon={icon} label={label} hint={hint} problem={problem}>
      <Menu
        look="field"
        label={label}
        choices={all}
        value={value}
        disabled={isLocked || isBusy}
        onChange={(next) => void run(() => onSave(next))}
      />
    </Setting>
  )
}
