import { useRef } from 'react'
import type { FilmPage } from '../api/types'
import { goBack, replace } from '../app/router'
import { fileOfFilm, waitingFile } from '../library/naming'
import { type FilmShelf, pathOf } from '../library/routes'
import { SHELF_NAMES, shelfOf } from '../library/titles'
import { filesNeedAName } from '../library/words'
import { useUnnamed, waitingOn } from '../state/unnamed'
import { useDetails } from '../titles/details'
import { detailsPath } from '../titles/open'
import { NamingForm } from './NamingForm'

/** One of the files that wait for a name. After it comes the next one of its shelf. */
export function NamingPage({ fileId }: { fileId: string }) {
  const { isLoaded, waiting } = useUnnamed()
  const passed = useRef(new Set<string>())
  // A file leaves the list when it is named, and is still shown until the next one is.
  const last = useRef(waiting.find((file) => file.id === fileId))
  const item = waiting.find((file) => file.id === fileId) ?? matching(last.current, fileId)
  last.current = item

  if (!item) return isLoaded ? <Gone text="This file has a name by now." /> : null

  const shelf = shelfOf(item.library.kind)
  const queue = waitingOn(shelf, waiting)
  const parent = pathOf({ page: 'shelf', shelf })
  const goOn = () => {
    passed.current.add(fileId)
    const next = queue.find((file) => !passed.current.has(file.id))
    if (next) replace(pathOf({ page: 'naming', fileId: next.id }))
    else goBack(parent)
  }
  return (
    <NamingForm
      key={fileId}
      file={waitingFile(item)}
      above={filesNeedAName(Math.max(1, queue.length))}
      parent={parent}
      parentName={SHELF_NAMES[shelf]}
      isWaiting
      onDone={goOn}
    />
  )
}

/** Gives a film or video another title, by way of its file. */
export function WrongTitlePage({ shelf, filmId }: { shelf: FilmShelf; filmId: string }) {
  const { page: film, problem } = useDetails<FilmPage>(detailsPath(shelf, filmId))
  const shown = useRef(film)
  // The film's page changes as soon as it has its new title; the form is about the old one.
  shown.current ??= film
  if (!shown.current) return problem && <Gone text={problem} />

  const file = fileOfFilm(shown.current)
  if (!file) return <Gone text="This film has no files." />
  const parent = pathOf({ page: 'title', shelf, id: filmId })
  return (
    <NamingForm
      file={file}
      above={`Now called ${shown.current.name}`}
      parent={parent}
      parentName={shown.current.name}
      isWaiting={false}
      onDone={() => goBack(pathOf({ page: 'shelf', shelf }))}
    />
  )
}

function matching<T extends { id: string }>(item: T | undefined, id: string): T | undefined {
  return item?.id === id ? item : undefined
}

function Gone({ text }: { text: string }) {
  return <p className="empty-page">{text}</p>
}
