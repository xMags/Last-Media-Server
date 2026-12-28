import type { AlbumPage as Album, Track } from '../api/types'
import { usePage } from '../app/page'
import { useBack } from '../app/useBack'
import { Artwork } from '../controls/Artwork'
import { BackLink, Button } from '../controls/buttons'
import { PlayIcon } from '../controls/icons'
import { albumPage, cssColour } from '../library/colour'
import { joined, length, clipLength, spokenLine } from '../library/words'
import { useIsAway } from '../state/session'
import { usePageLook, useTheme } from '../state/theme'
import { useArtworkColour } from './colours'
import { useDetails } from './details'
import { detailsPath } from './open'
import { playAlbum } from './play'
import { useListed } from './useTitle'

/** One album and its songs, on the colour of its cover. */
export function AlbumPage({ id }: { id: string }) {
  const listed = useListed('music', id)
  const { page: album, problem } = useDetails<Album>(detailsPath('music', id))
  const isAway = useIsAway()
  const back = useBack('/music', 'Music')
  const name = album?.name ?? listed?.name ?? ''
  const cover = album?.cover ?? listed?.picture ?? null
  usePage(name)
  useCoverGround(cover)

  const known = {
    year: album?.year ?? listed?.year,
    durationSec: album?.durationSec ?? listed?.durationSec ?? null,
    format: album?.format ?? listed?.format,
  }
  const lasts = known.durationSec === null ? null : length(known.durationSec)
  return (
    <article>
      <div className="page-back">
        <BackLink to={back.to} onClick={back.go} />
      </div>
      <div className="album">
        <Artwork address={cover} name={name} shape="cover" hasShadow />
        <div>
          <h1>{name}</h1>
          <p className="album-artist">{album?.artist ?? listed?.by}</p>
          <p className="album-line">{joined([known.year?.toString(), lasts, known.format])}</p>
          <div className="album-actions">
            <Button look="main" isLarge onClick={() => playAlbum(id, null)} disabled={isAway}>
              <PlayIcon />
              Play in Last Music Player
            </Button>
          </div>
          {problem && <p>{problem}</p>}
          {album && <Songs album={album} />}
        </div>
      </div>
    </article>
  )
}

function useCoverGround(cover: string | null) {
  const colour = useArtworkColour(cover)
  const isDark = useTheme() === 'dark'
  const ground = colour && cssColour(albumPage(colour, isDark))
  usePageLook({ theme: null, ground, backdrop: null })
}

function Songs({ album }: { album: Album }) {
  const hasDiscs = album.discs.length > 1
  return (
    <section className="flat-table songs" aria-label="Songs">
      <table>
        {album.discs.map((disc) => (
          <tbody key={disc.number}>
            {hasDiscs && (
              <tr className="disc">
                <th colSpan={3} scope="rowgroup">
                  Disc {disc.number}
                </th>
              </tr>
            )}
            {disc.tracks.map((track) => (
              <SongLine key={track.id} albumId={album.id} track={track} />
            ))}
          </tbody>
        ))}
      </table>
    </section>
  )
}

function SongLine({ albumId, track }: { albumId: string; track: Track }) {
  const isAway = useIsAway()
  const duration = track.durationSec === null ? null : clipLength(track.durationSec)
  return (
    <tr className="playable">
      <td className="number">{track.number}</td>
      <td className="strong">
        <button
          type="button"
          className="row-button"
          aria-label={`Play ${spokenLine([track.number?.toString(), track.name, track.artist, duration])}`}
          disabled={isAway}
          onClick={() => playAlbum(albumId, track.id)}
        >
          {track.name}
          {track.artist && <span className="song-artist">{track.artist}</span>}
        </button>
      </td>
      <td className="length right">{duration}</td>
    </tr>
  )
}
