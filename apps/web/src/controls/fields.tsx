import { type InputHTMLAttributes, type ReactNode, type Ref, useId } from 'react'

interface FieldProps extends InputHTMLAttributes<HTMLInputElement> {
  label: string
  /** Shown under the field. */
  hint?: ReactNode
  ref?: Ref<HTMLInputElement>
}

/** A text field with its label above it. */
export function Field({ label, hint, className = '', ...rest }: FieldProps) {
  const id = useId()
  return (
    <div className={`labelled ${className}`}>
      <label htmlFor={id}>{label}</label>
      <input id={id} className="field" autoComplete="off" spellCheck={false} {...rest} />
      {hint && <p className="hint">{hint}</p>}
    </div>
  )
}

interface ToggleProps {
  label: string
  isOn: boolean
  onChange: (isOn: boolean) => void
  disabled?: boolean
}

export function Checkbox({ label, isOn, onChange, disabled }: ToggleProps) {
  return (
    <span className="checkbox">
      <input
        type="checkbox"
        aria-label={label}
        checked={isOn}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
    </span>
  )
}

/** A checkbox with its words beside it. */
export function CheckRow({ label, isOn, onChange, disabled }: ToggleProps) {
  return (
    <label className="check-row">
      <input
        type="checkbox"
        checked={isOn}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
      <span>{label}</span>
    </label>
  )
}

export function Switch({ label, isOn, onChange, disabled }: ToggleProps) {
  return (
    <span className="switch">
      <input
        type="checkbox"
        role="switch"
        aria-label={label}
        checked={isOn}
        disabled={disabled}
        onChange={(event) => onChange(event.target.checked)}
      />
    </span>
  )
}

export interface Choice<T> {
  value: T
  name: string
}

interface ChoiceBarProps<T> {
  label: string
  choices: Array<Choice<T>>
  value: T
  onChange: (value: T) => void
  disabled?: boolean
}

/** A few choices side by side. */
export function ChoiceBar<T>({ label, choices, value, onChange, disabled }: ChoiceBarProps<T>) {
  return (
    <div className="choice-bar" role="group" aria-label={label}>
      {choices.map((choice) => (
        <button
          key={choice.name}
          type="button"
          aria-pressed={choice.value === value}
          disabled={disabled}
          onClick={() => onChange(choice.value)}
        >
          {choice.name}
        </button>
      ))}
    </div>
  )
}
