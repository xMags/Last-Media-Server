import { useEffect, useRef } from 'react'
import { useBackdrop } from '../state/theme'

/** The picture is gone after this much scrolling. */
const FADE_DISTANCE = 320

/** The wide picture behind the top of a page. It stays in place and fades while scrolling. */
export function Backdrop() {
  const address = useBackdrop()
  const picture = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!address) return
    const fade = () => {
      const opacity = Math.max(0, 1 - window.scrollY / FADE_DISTANCE)
      if (picture.current) picture.current.style.opacity = String(opacity)
    }
    fade()
    window.addEventListener('scroll', fade, { passive: true })
    return () => window.removeEventListener('scroll', fade)
  }, [address])

  if (!address) return null
  return (
    <div ref={picture} className="backdrop" aria-hidden="true">
      <img key={address} src={address} alt="" onError={(event) => event.currentTarget.remove()} />
    </div>
  )
}
