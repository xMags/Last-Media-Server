import type { FormEvent, ReactNode } from 'react'
import { Button } from '../controls/buttons'
import { Problem } from '../controls/Dialog'
import { Logo } from '../controls/Logo'

interface EntryPageProps {
  title: string
  text?: string
  children?: ReactNode
}

/** A page for someone who isn't signed in: the logo, a title and a narrow column below it. */
export function EntryPage({ title, text, children }: EntryPageProps) {
  return (
    <main className="entry">
      <Logo />
      <h1>{title}</h1>
      {text && <p>{text}</p>}
      {children}
    </main>
  )
}

interface EntryFormProps {
  action: string
  isBusy: boolean
  problem: string | null
  onSubmit: () => void
  children: ReactNode
}

export function EntryForm({ action, isBusy, problem, onSubmit, children }: EntryFormProps) {
  const submit = (event: FormEvent) => {
    event.preventDefault()
    onSubmit()
  }
  // The server and these pages say what is missing, in words of their own.
  return (
    <form onSubmit={submit} noValidate>
      {children}
      <Problem text={problem} />
      <Button look="main" isLarge type="submit" disabled={isBusy}>
        {action}
      </Button>
    </form>
  )
}
