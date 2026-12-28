import type { FileDetails, FilmPage as Film } from '../api/types'
import { openFromHere, usePage, usePageWidth } from '../app/page'
import { Button, TextLink } from '../controls/buttons'
import { PlayIcon } from '../controls/icons'
import { Tile } from '../controls/Tile'
import { fitTiles } from '../library/grid'
import { TILE_GAP } from '../library/plan'
import { type FilmShelf, pathOf } from '../library/routes'
import { SHELF_NAMES, type Title, moreInGenre } from '../library/titles'
import { filmLine, size, timeLeft } from '../library/words'
import { useCatalogue } from '../state/catalogue'
import { useIsAway, useMe } from '../state/session'
import { useDetails } from './details'
import { Hero } from './Hero'
import { detailsPath, openTitle } from './open'
import { playFilm } from './play'
import { useDarkPage, useListed } from './useTitle'

const SMALLEST_RELATED = 148

interface FilmPageProps {
  shelf: FilmShelf
  id: string
}

/** One film or video: its story, its files and more of its kind. */
export function FilmPage({ shelf, id }: FilmPageProps) {
  const listed = useListed(shelf, id)
  const { page: film, problem } = useDetails<Film>(detailsPath(shelf, id))
  const name = film?.name ?? listed?.name ?? ''
  usePage(name)
  // Behind the title little would show of a picture that is no wider than high.
  const aspect = listed?.aspect ?? null
  const upright = listed && aspect !== null && aspect <= 1 ? { address: listed.picture, aspect } : null
  useDarkPage(film?.poster ?? listed?.picture ?? null, upright ? null : (film?.backdrop ?? null))

  return (
    <article>
      <Hero
        parent={pathOf({ page: 'shelf', shelf })}
        parentName={SHELF_NAMES[shelf]}
        name={name}
        line={lineOf(film, listed)}
        overview={film?.overview ?? null}
        actions={film && <Actions film={film} shelf={shelf} />}
        upright={upright}
      />
      <div className="under-hero">
        {problem && <p>{problem}</p>}
        {film && <Files film={film} />}
        {listed && <Related film={listed} />}
      </div>
    </article>
  )
}

function lineOf(film: Film | null, listed: Title | null): string {
  if (listed?.shelf === 'videos') return listed.caption
  const known = film ?? listed
  return known ? filmLine(known) : ''
}

function Actions({ film, shelf }: { film: Film; shelf: FilmShelf }) {
  const isVideo = shelf === 'videos'
  const isAway = useIsAway()
  const isOwner = useMe().role === 'owner'
  // In a library of videos there is no other title to find.
  const canCorrect = isOwner && film.files.length > 0 && (!isVideo || film.findAs !== null)
  const left = timeLeft(film.progress)
  // The first file is the largest.
  const play = () => playFilm(film.playId, film.files[0]?.id ?? null)
  const correct = () => openFromHere(pathOf({ page: 'wrongTitle', shelf, filmId: film.id }))
  return (
    <>
      <Button look="main" isLarge onClick={play} disabled={isAway}>
        <PlayIcon />
        {left ? 'Resume in Halo' : 'Play in Halo'}
      </Button>
      {canCorrect && (
        <Button isLarge onClick={correct} disabled={isAway}>
          {isVideo ? 'Find title' : 'Wrong title?'}
        </Button>
      )}
      {left && <span className="hero-aside">{left}</span>}
    </>
  )
}

function Files({ film }: { film: Film }) {
  const isAway = useIsAway()
  const hasSeveral = film.files.length > 1
  return (
    <section className="flat-table files" aria-label="Files">
      <table>
        <thead>
          <tr>
            <th scope="col">Picture</th>
            <th scope="col">Sound</th>
            <th scope="col">Subtitles</th>
            <th scope="col">Size</th>
            <th scope="col">File</th>
            {hasSeveral && <td />}
          </tr>
        </thead>
        <tbody>
          {film.files.map((file) => (
            <tr key={file.id}>
              <td className="strong">{file.picture}</td>
              <td>{file.sound.join(', ')}</td>
              <td>{file.subtitles.join(', ')}</td>
              <td>{size(file.sizeBytes)}</td>
              <td className="path">
                {/* The name at the end says more than the folders before it. */}
                <span className="cut-start" title={fullPath(file)}>
                  <bdi>{fullPath(file)}</bdi>
                </span>
              </td>
              {hasSeveral && (
                <td className="right">
                  <TextLink
                    aria-label={`Play this one: ${file.name}`}
                    disabled={isAway}
                    onClick={() => playFilm(film.playId, file.id)}
                  >
                    Play this one
                  </TextLink>
                </td>
              )}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  )
}

function Related({ film }: { film: Title }) {
  const { films } = useCatalogue().shelves
  const { width } = usePageWidth()
  const related = moreInGenre(films, film)
  if (!related) return null

  const fit = fitTiles(width, SMALLEST_RELATED, TILE_GAP)
  return (
    <section>
      <h2 className="row-heading">Also in {related.genre}</h2>
      <div className="tiles">
        {related.others.slice(0, fit.columns).map((other) => (
          <Tile
            key={other.id}
            name={other.name}
            line={other.caption}
            picture={other.picture}
            shape="poster"
            width={fit.tileWidth}
            onClick={() => void openTitle(other)}
          />
        ))}
      </div>
    </section>
  )
}

/** The folder is only told to the owner. */
function fullPath({ folder, name }: FileDetails): string {
  if (!folder) return name
  const separator = folder.includes('\\') ? '\\' : '/'
  return folder.endsWith(separator) ? folder + name : folder + separator + name
}
