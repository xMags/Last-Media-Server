import { type CSSProperties, useEffect } from 'react'
import { AccountPage } from '../account/AccountPage'
import { Browse } from '../browse/Browse'
import { type Route, resolve } from '../library/routes'
import { NamingPage, WrongTitlePage } from '../naming/pages'
import { ServerArea } from '../server/ServerArea'
import { useMessage } from '../state/message'
import { useIsAway, useMe } from '../state/session'
import { AlbumPage } from '../titles/AlbumPage'
import { Backdrop } from '../titles/Backdrop'
import { FilmPage } from '../titles/FilmPage'
import { ShowPage } from '../titles/ShowPage'
import { Bar } from './Bar'
import { DomainOffer } from './DomainOffer'
import { replace, usePlace } from './router'
import { useRefreshing } from './useRefreshing'
import { useShortcuts } from './useShortcuts'

/** The heights of the bar and of the strip that can be under it. */
const BAR = 48
const STRIP = 32

/** Everything someone who is signed in sees: the bar, and a page below it. */
export function Shell() {
  const { role } = useMe()
  const place = usePlace()
  const isAway = useIsAway()
  const route = resolve(place.path, role)
  const moveTo = 'moveTo' in route ? route.moveTo : null

  useEffect(() => {
    if (moveTo) replace(moveTo + place.query)
  }, [moveTo, place.query])
  useRefreshing()
  useShortcuts(route)

  if ('moveTo' in route) return null
  const style = { '--page-top': `${isAway ? BAR + STRIP : BAR}px` } as CSSProperties
  return (
    <div style={style}>
      <Backdrop />
      <Bar route={route} isAway={isAway} />
      {role === 'owner' && <DomainOffer route={route} />}
      <main className="content">
        <Page route={route} />
      </main>
      <Message />
    </div>
  )
}

function Page({ route }: { route: Route }) {
  switch (route.page) {
    case 'shelf':
      return <Browse key={route.shelf} shelf={route.shelf} />
    case 'title':
      return <TitlePage key={route.id} {...route} />
    case 'naming':
      return <NamingPage fileId={route.fileId} />
    case 'wrongTitle':
      return <WrongTitlePage filmId={route.filmId} />
    case 'server':
    case 'addon':
      return <ServerArea route={route} />
    case 'account':
      return <AccountPage />
  }
}

function TitlePage({ shelf, id }: Extract<Route, { page: 'title' }>) {
  switch (shelf) {
    case 'films':
      return <FilmPage id={id} />
    case 'shows':
      return <ShowPage id={id} />
    case 'music':
      return <AlbumPage id={id} />
  }
}

function Message() {
  const message = useMessage()
  return (
    <div role="status">{message && <p className="message">{message}</p>}</div>
  )
}
