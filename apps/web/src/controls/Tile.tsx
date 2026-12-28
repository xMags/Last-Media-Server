import type { ButtonHTMLAttributes, Ref } from 'react'
import type { Shape } from '../library/plan'
import { Artwork } from './Artwork'

interface TileProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  name: string
  line: string
  picture: string | null
  shape: Shape
  width: number
  /** From 0 to 1, for something stopped halfway. */
  progress?: number | null
  ref?: Ref<HTMLButtonElement>
}

/** A picture with a name and a line under it, all one button. */
export function Tile({ name, line, picture, shape, width, progress, ...rest }: TileProps) {
  return (
    <button type="button" className="tile" style={{ width }} {...rest}>
      <Artwork address={picture} name={name} shape={shape} hasShadow={shape !== 'wide'}>
        {progress != null && (
          <span className="progress">
            <span style={{ width: `${progress * 100}%` }} />
          </span>
        )}
      </Artwork>
      <span className="tile-name cut">{name}</span>
      <span className="tile-line cut">{line}</span>
    </button>
  )
}
