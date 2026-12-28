import type { CSSProperties, ReactNode } from 'react'
import { Artwork } from '../controls/Artwork'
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
  /** An upright picture beside the title, instead of a wide one behind it. */
  upright?: UprightPicture | null
}

export interface UprightPicture {
  address: string | null
  /** Its width by its height. */
  aspect: number
}

/** The top of film and show pages: the title over the wide picture. */
export function Hero({ parent, parentName, name, line, overview, actions, upright }: HeroProps) {
  const back = useBack(parent, parentName)
  return (
    <header className="hero">
      <BackLink to={back.to} onClick={back.go} />
      <div className="hero-body">
        <div className="hero-text">
          <h1>{name}</h1>
          <p className="hero-line">{line}</p>
          {overview && <p className="hero-overview">{overview}</p>}
          <div className="hero-actions">{actions}</div>
        </div>
        {upright && (
          <div className="hero-upright" style={{ '--aspect': upright.aspect } as CSSProperties}>
            <Artwork address={upright.address} name={name} shape="wide" aspect={upright.aspect} hasShadow />
          </div>
        )}
      </div>
    </header>
  )
}
