import type { AnchorHTMLAttributes, ButtonHTMLAttributes, MouseEvent, ReactNode } from 'react'
import { currentPlace, navigate } from '../app/router'
import { BackIcon } from './icons'

type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement>

interface TextButtonProps extends ButtonProps {
  /** `main` is the one action a page or dialog is about. */
  look?: 'plain' | 'main' | 'danger'
  isLarge?: boolean
}

export function Button({ look = 'plain', isLarge, className = '', ...rest }: TextButtonProps) {
  const size = isLarge ? 'large' : ''
  return <button type="button" className={`button ${look} ${size} ${className}`} {...rest} />
}

interface IconButtonProps extends ButtonProps {
  label: string
  isDanger?: boolean
  /** Only for one of several that can be on. */
  isOn?: boolean
}

export function IconButton({ label, isDanger, isOn, ...rest }: IconButtonProps) {
  return (
    <button
      type="button"
      className={isDanger ? 'icon-button danger' : 'icon-button'}
      aria-label={label}
      title={label}
      aria-pressed={isOn}
      {...rest}
    />
  )
}

/** Looks like text until the pointer is on it. */
export function TextLink({ className = '', ...rest }: ButtonProps) {
  return <button type="button" className={`text-link ${className}`} {...rest} />
}

export function BackLink({ to, onClick }: { to: string; onClick: () => void }) {
  return (
    <button type="button" className="back-link" aria-label={`Back to ${to}`} onClick={onClick}>
      <BackIcon />
      <span className="cut">{to}</span>
    </button>
  )
}

/** A link to a page of ours, which can still be opened in a tab of its own. */
export function PageLink({ to, ...rest }: AnchorHTMLAttributes<HTMLAnchorElement> & { to: string }) {
  const open = (event: MouseEvent) => {
    if (opensElsewhere(event)) return
    event.preventDefault()
    if (to !== currentPlace().path) navigate(to)
  }
  return <a href={to} onClick={open} {...rest} />
}

function opensElsewhere(event: MouseEvent): boolean {
  return event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey
}

export function OutsideLink({ href, children }: { href: string; children: ReactNode }) {
  return (
    <a className="outside-link" href={href} target="_blank" rel="noreferrer">
      {children}
    </a>
  )
}
