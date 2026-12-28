import type { ReactNode } from 'react'
import { BackLink } from '../controls/buttons'
import { useBack } from '../app/useBack'

interface HeroProps {
  /** Where to go when this page was opened directly. */
  parent: string
  parentName: string
  name: string
  line: string
  /** Null until the details arrived. */
  overview: string | null
  actions: ReactNode
}

/** The top of film and show pages: the title over the wide picture. */
export function Hero({ parent, parentName, name, line, overview, actions }: HeroProps) {
  const back = useBack(parent, parentName)
  return (
    <header className="hero">
      <BackLink to={back.to} onClick={back.go} />
      <div className="hero-text">
        <h1>{name}</h1>
        <p className="hero-line">{line}</p>
        {overview && <p className="hero-overview">{overview}</p>}
        <div className="hero-actions">{actions}</div>
      </div>
    </header>
  )
}
