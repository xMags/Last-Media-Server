/**
 * The links that start something in one of the players. They carry only ids: the player finds
 * them on the server it is signed in to.
 */

/** Starts a film in Halo. Without a file, Halo asks which one to play. */
export function filmLink(playId: string, fileId: string | null): string {
  return withPart(`halo://play/movie/${playId}`, '?', 'file', fileId)
}

/** Starts an episode in Halo. Its id is the show's, followed by `:season:episode`. */
export function episodeLink(playId: string, fileId: string | null): string {
  const showId = playId.split(':').slice(0, -2).join(':') || playId
  return withPart(`halo://play/series/${showId}?video=${playId}`, '&', 'file', fileId)
}

/** Starts an album in Last Music Player, from its beginning or from one song. */
export function albumLink(albumId: string, trackId: string | null): string {
  return withPart(`lastmusicplayer://play/album/${albumId}`, '?', 'track', trackId)
}

function withPart(link: string, separator: string, name: string, value: string | null): string {
  return value === null ? link : `${link}${separator}${name}=${value}`
}
