import type { FormEvent, ReactNode } from 'react'
import { Button } from '../controls/buttons'
import { Problem } from '../controls/Dialog'
import { Logo } from '../controls/Logo'
import { useServerVersion } from '../state/serverVersion'
import { FilmReel } from './FilmReel'

interface EntryPageProps {
  title: string
  /** Only read aloud, where the rest of the page says it already. */
  isTitleUnseen?: boolean
  text: string
  status?: string
  isBusy?: boolean
  children?: ReactNode
}

/** A page for someone who isn't signed in. Its look is in `public/sign-in/sign-in.css`. */
export function EntryPage(props: EntryPageProps) {
  const { title, isTitleUnseen, text, status = 'Connected', isBusy = false, children } = props
  const version = useServerVersion()
  return (
    <div className="stage">
      <div className="deck">
        <FilmReel isBusy={isBusy} />
        <main className="sleeve">
          <div className="sleeve-line">
            <Logo />
            <span>{window.location.host}</span>
          </div>
          <p className="wordmark">
            Last <span>Media</span>
          </p>
          <h1 className={isTitleUnseen ? 'unseen' : undefined}>{title}</h1>
          <p>{text}</p>
          {children}
          <div className="sleeve-line sleeve-foot">
            <span className={isBusy ? 'sleeve-status busy' : 'sleeve-status'}>
              {isBusy ? 'Spinning up' : status}
            </span>
            {version && <span>Version {version}</span>}
          </div>
        </main>
      </div>
    </div>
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
      <Button look="main" type="submit" disabled={isBusy}>
        {action}
      </Button>
    </form>
  )
}
