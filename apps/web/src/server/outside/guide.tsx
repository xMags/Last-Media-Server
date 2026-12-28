import { type ReactNode, useState } from 'react'
import type { OutsideCheckResult, OutsideView } from '../../api/types'
import { Button } from '../../controls/buttons'
import { Problem, useSaving } from '../../controls/Dialog'
import { domainOf } from '../../library/outside'
import type { Outside } from './useOutside'

export interface GuideProps {
  view: OutsideView
  outside: Outside
  isLocked: boolean
  address: string
  onAddress: (address: string) => void
  /** The last step is left out while an address already works. */
  showsCheck: boolean
  onChecked: () => void
}

export function Step({ title, children }: { title: string; children: ReactNode }) {
  return (
    <li>
      <h3>{title}</h3>
      {children}
    </li>
  )
}

/** Values to fill in somewhere else. */
export function Values({ values }: { values: Array<[name: string, value: ReactNode]> }) {
  return (
    <dl className="values">
      {values.map(([name, value]) => (
        <div key={name}>
          <dt>{name}</dt>
          <dd>{value}</dd>
        </div>
      ))}
    </dl>
  )
}

/** What helps only when something goes wrong, folded away until then. */
export function MoreHelp({ children }: { children: ReactNode }) {
  return (
    <details className="more-help">
      <summary>If something doesn't match</summary>
      <ul>{children}</ul>
    </details>
  )
}

export function AddressField({ label, address, onAddress }: AddressFieldProps) {
  return (
    <input
      className="field"
      aria-label={label}
      placeholder="media.example.com"
      inputMode="url"
      autoComplete="off"
      autoCapitalize="none"
      spellCheck={false}
      maxLength={512}
      value={address}
      onChange={(event) => onAddress(event.target.value)}
    />
  )
}

interface AddressFieldProps {
  label: string
  address: string
  onAddress: (address: string) => void
}

/** The last step: proves that the address leads here, and then gives it to the apps. */
export function CheckAddress({ view, outside, isLocked, address, onChecked, children }: CheckProps) {
  const { isBusy, problem, run } = useSaving()
  const [result, setResult] = useState<OutsideCheckResult | null>(null)
  const domain = domainOf(address)
  const isWaiting = view.mode === 'tunnel' && view.tunnel.state !== 'connected'

  const check = () => {
    setResult(null)
    void run(async () => {
      const next = await outside.check(domain)
      setResult(next)
      if (next.ok) onChecked()
    })
  }
  return (
    <form
      onSubmit={(event) => {
        event.preventDefault()
        if (domain) check()
      }}
    >
      <p>
        {isWaiting
          ? 'Wait until the tunnel is connected, then check your address.'
          : 'The server calls itself through the internet at your address.'}
      </p>
      <div className="step-row">
        {children}
        <Button look="main" type="submit" disabled={isLocked || isBusy || !domain}>
          {isBusy ? 'Checking…' : 'Check and use'}
        </Button>
      </div>
      <Problem text={problem ?? (result && !result.ok ? result.message : null)} />
    </form>
  )
}

interface CheckProps extends Pick<GuideProps, 'view' | 'outside' | 'isLocked' | 'address' | 'onChecked'> {
  /** The address, or the field for it. */
  children: ReactNode
}
