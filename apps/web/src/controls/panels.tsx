import { type InputHTMLAttributes, type KeyboardEvent, type ReactNode, useEffect, useState } from 'react'
import { errorText } from '../api/client'
import { Problem } from './Dialog'
import { Switch } from './fields'

interface SectionProps {
  title: string
  /** Beside the title, in words. */
  tally?: string | null
  /** A line under the title. */
  about?: string
  /** Buttons at the right. */
  actions?: ReactNode
  /** Whether the page is about this, and not only a part of it. */
  isPage?: boolean
  children: ReactNode
}

export function Section({ title, tally, about, actions, isPage, children }: SectionProps) {
  const Heading = isPage ? 'h1' : 'h2'
  return (
    <section className="panel-section" aria-label={title}>
      <div className="panel-heading">
        <Heading>{title}</Heading>
        {tally && <span className="quiet">{tally}</span>}
        {actions && <div className="panel-actions">{actions}</div>}
      </div>
      {about && <p className="panel-about">{about}</p>}
      {children}
    </section>
  )
}

interface BoxTableProps {
  /** Names of the columns. An empty one is for buttons. */
  columns: string[]
  /** Whether its rows have a quieter line below the first. */
  isTall?: boolean
  children: ReactNode
}

/** A table with lines between its cells. It scrolls sideways by itself where it doesn't fit. */
export function BoxTable({ columns, isTall, children }: BoxTableProps) {
  return (
    <div className="box">
      <table className={isTall ? 'box-table tall' : 'box-table'}>
        <thead>
          <tr>
            {columns.map((name, index) => (
              <th key={name || index} scope="col">
                {name || <span className="hidden-label">Actions</span>}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>{children}</tbody>
      </table>
    </div>
  )
}

interface SettingProps {
  /** A line icon in front of its name. */
  icon?: ReactNode
  label: string
  hint?: ReactNode
  problem?: string | null
  children?: ReactNode
}

/** What it is on the left, and its control on the right. */
export function Setting({ icon, label, hint, problem, children }: SettingProps) {
  return (
    <div className="setting">
      <div className="setting-about">
        {icon}
        <div>
          <p>{label}</p>
          {hint && <div className="hint">{hint}</div>}
          <Problem text={problem ?? null} />
        </div>
      </div>
      {children && <div className="setting-control">{children}</div>}
    </div>
  )
}

interface SwitchSettingProps extends Omit<SettingProps, 'children'> {
  isOn: boolean
  onChange: (isOn: boolean) => void
  disabled?: boolean
}

export function SwitchSetting({ isOn, onChange, disabled, ...rest }: SwitchSettingProps) {
  return (
    <Setting {...rest}>
      <Switch label={rest.label} isOn={isOn} onChange={onChange} disabled={disabled} />
    </Setting>
  )
}

interface TextSettingProps extends Omit<InputHTMLAttributes<HTMLInputElement>, 'onChange'> {
  icon?: ReactNode
  label: string
  hint?: ReactNode
  value: string
  onSave: (value: string) => Promise<unknown>
}

/** Saved on Enter or when leaving the field. What the server refuses goes back to how it was. */
export function TextSetting({ icon, label, hint, value, onSave, ...rest }: TextSettingProps) {
  const [typed, setTyped] = useState(value)
  const [problem, setProblem] = useState<string | null>(null)
  useEffect(() => setTyped(value), [value])

  const save = async () => {
    const next = typed.trim()
    setTyped(next || value)
    if (!next || next === value) return
    setProblem(null)
    try {
      await onSave(next)
    } catch (error) {
      setTyped(value)
      setProblem(errorText(error))
    }
  }
  const onKeyDown = (event: KeyboardEvent<HTMLInputElement>) => {
    if (event.key === 'Enter') event.currentTarget.blur()
    if (event.key !== 'Escape') return
    // Escape gives up the change here, and doesn't leave the page.
    event.preventDefault()
    setTyped(value)
  }
  return (
    <Setting icon={icon} label={label} hint={hint} problem={problem}>
      <input
        className="field"
        aria-label={label}
        autoComplete="off"
        spellCheck={false}
        value={typed}
        onChange={(event) => setTyped(event.target.value)}
        onBlur={() => void save()}
        onKeyDown={onKeyDown}
        {...rest}
      />
    </Setting>
  )
}
