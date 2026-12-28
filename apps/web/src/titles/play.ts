import type { WatchingItem } from '../api/types'
import { albumLink, episodeLink, filmLink } from '../library/links'
import { say } from '../state/message'

/** A player that opens takes the focus away from the page within this time. */
const PATIENCE_MS = 2000

type Player = 'Halo' | 'Last Music Player'

let stopWatching: (() => void) | null = null

export function playFilm(playId: string, fileId: string | null): void {
  start('Halo', filmLink(playId, fileId))
}

export function playEpisode(playId: string, fileId: string | null): void {
  start('Halo', episodeLink(playId, fileId))
}

export function playAlbum(albumId: string, trackId: string | null): void {
  start('Last Music Player', albumLink(albumId, trackId))
}

export function resume({ kind, playId, fileId }: WatchingItem): void {
  if (kind === 'film') playFilm(playId, fileId)
  else playEpisode(playId, fileId)
}

function start(player: Player, link: string) {
  stopWatching?.()
  say(`Opening ${player}`)
  stopWatching = watchFocus(() => say(`${player} isn't installed on this device, or it didn't open.`))
  window.location.href = link
}

/** A browser doesn't tell whether a link was opened, only that the page lost the focus. */
function watchFocus(onStayed: () => void): () => void {
  const stop = () => {
    clearTimeout(waiting)
    window.removeEventListener('blur', stop)
    document.removeEventListener('visibilitychange', stop)
  }
  const waiting = setTimeout(() => {
    stop()
    if (document.hasFocus()) onStayed()
  }, PATIENCE_MS)
  window.addEventListener('blur', stop)
  document.addEventListener('visibilitychange', stop)
  return stop
}
