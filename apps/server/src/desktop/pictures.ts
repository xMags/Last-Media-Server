import { createHash } from 'node:crypto'
import type { albums, episodes, titles } from '../db/schema.js'

/**
 * Addresses of pictures for a signed-in person. `v` changes with the picture behind an
 * address, so the app can keep a copy for as long as the address stays the same.
 */

export const PICTURES_PATH = '/api/library/pictures'

type Title = Pick<typeof titles.$inferSelect, 'publicId' | 'poster' | 'background'>

/** The media file a picture comes from when there is none beside it or in the catalogue. */
export interface FrameFile {
  publicId: string
  size: number
  mtimeMs: number
}

export function posterAddress(title: Title, frame: FrameFile | null): string | null {
  if (title.poster) return titlePicture(title.publicId, 'poster.jpg', title.poster)
  return frame && titlePicture(title.publicId, 'frame.jpg', frameVersion(frame))
}

export function backdropAddress(title: Title, frame: FrameFile | null): string | null {
  if (title.background) return titlePicture(title.publicId, 'background.jpg', title.background)
  return frame && titlePicture(title.publicId, 'frame-wide.jpg', frameVersion(frame))
}

export function episodeAddress(title: Title, episode: Pick<typeof episodes.$inferSelect, 'season' | 'episode' | 'thumbnail'>): string | null {
  if (!episode.thumbnail) return null
  return titlePicture(title.publicId, `s${episode.season}e${episode.episode}.jpg`, episode.thumbnail)
}

/** `song` is the file whose own picture is the cover, for an album without a cover file. */
export function coverAddress(album: Pick<typeof albums.$inferSelect, 'publicId' | 'coverPath'>, song: FrameFile | null): string | null {
  const source = album.coverPath ?? (song && frameVersion(song))
  return source && `${PICTURES_PATH}/albums/${album.publicId}/cover?v=${version(source)}`
}

const titlePicture = (titleId: string, file: string, source: string) => `${PICTURES_PATH}/titles/${titleId}/${file}?v=${version(source)}`
const frameVersion = (file: FrameFile) => `${file.publicId}:${file.size}:${file.mtimeMs}`
const version = (source: string) => createHash('sha256').update(source).digest('hex').slice(0, 10)
