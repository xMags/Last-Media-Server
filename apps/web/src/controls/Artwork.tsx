import { type CSSProperties, type ReactNode, useState } from 'react'
import type { Shape } from '../library/plan'

/** Narrower than this and the name wouldn't fit in the place of a missing picture. */
const SMALLEST_WITH_NAME = 100

interface ArtworkProps {
  address: string | null
  name: string
  shape: Shape
  /** Its width by its height, when that isn't the usual one of `shape`. */
  aspect?: number
  /** Shows all of a picture of another shape, with room beside it, instead of filling the place. */
  isWhole?: boolean
  /** Leave out to fill the place around it. */
  width?: number
  hasShadow?: boolean
  children?: ReactNode
}

/** A poster, cover or wide picture in its place, whether it is loaded yet or not. */
export function Artwork(props: ArtworkProps) {
  const { address, name, shape, aspect, isWhole, width, hasShadow, children } = props
  const [loaded, setLoaded] = useState<string | null>(null)
  const [failed, setFailed] = useState<string | null>(null)
  const isMissing = address === null || failed === address
  const showsName = isMissing && (width ?? SMALLEST_WITH_NAME) >= SMALLEST_WITH_NAME
  const style: CSSProperties = { width, aspectRatio: aspect }

  const states = [isWhole && 'whole', hasShadow && !isMissing && 'shadow', loaded === address && 'loaded']
  return (
    <span className={['artwork', shape, ...states.filter(Boolean)].join(' ')} style={style}>
      {!isMissing && (
        <img
          key={address}
          src={address}
          alt=""
          draggable={false}
          decoding="async"
          // A picture the browser still has must not fade in again.
          ref={(image) => {
            if (image?.complete && image.naturalWidth > 0) setLoaded(address)
          }}
          onLoad={() => setLoaded(address)}
          onError={() => setFailed(address)}
        />
      )}
      {showsName && <span className="artwork-name">{name}</span>}
      {children}
    </span>
  )
}
