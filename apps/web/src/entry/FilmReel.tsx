import { useEffect, useRef } from 'react'

const BUSY_SPEED = 4

/** The reel behind the sleeve and the film that runs off it. They run faster while something is awaited. */
export function FilmReel({ isBusy }: { isBusy: boolean }) {
  const film = useRef<HTMLDivElement>(null)
  const reel = useRef<HTMLDivElement>(null)

  useEffect(() => {
    // Changing the time a turn takes in the styles would make the reel jump.
    for (const part of [film.current, reel.current]) {
      for (const animation of part?.getAnimations({ subtree: true }) ?? []) {
        if (isEndless(animation)) animation.updatePlaybackRate(isBusy ? BUSY_SPEED : 1)
      }
    }
  }, [isBusy])
  return (
    <>
      <div ref={film} className="film" aria-hidden="true" />
      <div ref={reel} className="reel" aria-hidden="true">
        <div className="reel-film" />
        <img className="reel-face" src="/sign-in/reel.svg" alt="" />
        <div className="reel-light" />
      </div>
    </>
  )
}

function isEndless(animation: Animation): boolean {
  return animation.effect?.getTiming().iterations === Number.POSITIVE_INFINITY
}
