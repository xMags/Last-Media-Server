import type { ReactNode } from 'react'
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
  /** Beside the title: a poster, or an upright video in its own shape. */
  picture: SidePicture | null
  /** Whether there is a wide one behind it. A narrow window then has no room for the other. */
  isPictureBehind: boolean
}

export interface SidePicture {
  address: string
  /** Its width by its height. */
  aspect: number
}

/** The top of film and show pages: the title beside its poster, over the wide picture. */
export function Hero(props: HeroProps) {
  const { parent, parentName, name, line, overview, actions, picture, isPictureBehind } = props
  const back = useBack(parent, parentName)
  return (
    <header className="hero">
      <BackLink to={back.to} onClick={back.go} />
      <div className={isPictureBehind ? 'title-column hero-body over-picture' : 'title-column hero-body'}>
        {picture && (
          <div className="hero-picture">
            <Artwork address={picture.address} name={name} shape="poster" aspect={picture.aspect} hasShadow />
          </div>
        )}
        <div className="hero-text">
          <h1>{name}</h1>
          <p className="hero-line">{line}</p>
          {overview && <p className="hero-overview">{overview}</p>}
          <div className="hero-actions">{actions}</div>
        </div>
      </div>
    </header>
  )
}

const POSTER_ASPECT = 2 / 3

export function posterBeside(address: string | null): SidePicture | null {
  return address ? { address, aspect: POSTER_ASPECT } : null
}
