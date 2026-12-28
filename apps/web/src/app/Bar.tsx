import { useMemo } from 'react'
import { PageLink } from '../controls/buttons'
import { SearchIcon } from '../controls/icons'
import { Logo } from '../controls/Logo'
import { ACCOUNT, type Route, pathOf } from '../library/routes'
import { searchWords } from '../library/search'
import { SHELF_NAMES, SHELVES, type Shelf, countMatches } from '../library/titles'
import { count } from '../library/words'
import { useCatalogue } from '../state/catalogue'
import { leaveSearch, setSearch, useSearch } from '../state/search'
import { useMe } from '../state/session'
import { Backdrop } from '../titles/Backdrop'
import { SEARCH_FIELD } from './useShortcuts'
import { navigate } from './router'

interface BarProps {
  route: Route
  isAway: boolean
}

export function Bar({ route, isAway }: BarProps) {
  const { role } = useMe()
  const isSearching = useSearch().trim() !== ''
  return (
    <div className="page-top">
      <div className="bar-backdrop">
        <Backdrop />
      </div>
      <header className={isSearching ? 'bar searching' : 'bar'}>
        <Logo />
        <nav aria-label="Library">
          {SHELVES.map((shelf) => (
            <ShelfTab key={shelf} shelf={shelf} isCurrent={shelfAt(route) === shelf} />
          ))}
        </nav>
        <span className="bar-space" />
        <Search route={route} />
        {role === 'owner' ? <ServerTab route={route} /> : <PersonTab route={route} />}
      </header>
      {isAway && <Away />}
    </div>
  )
}

function ShelfTab({ shelf, isCurrent }: { shelf: Shelf; isCurrent: boolean }) {
  const { shelves } = useCatalogue()
  const search = useSearch()
  const words = useMemo(() => searchWords(search), [search])
  const titles = shelves[shelf]
  const matching = useMemo(() => countMatches(titles, words), [titles, words])
  return (
    <PageLink
      className="tab"
      to={pathOf({ page: 'shelf', shelf })}
      aria-label={words.length > 0 ? `${SHELF_NAMES[shelf]}, ${count(matching)} found` : undefined}
      aria-current={isCurrent ? 'page' : undefined}
    >
      {SHELF_NAMES[shelf]}
      {words.length > 0 && <span className="tab-count">{count(matching)}</span>}
    </PageLink>
  )
}

function Search({ route }: { route: Route }) {
  const search = useSearch()
  const change = (typed: string) => {
    setSearch(typed)
    window.scrollTo(0, 0)
    // The results are on a shelf: the one this page belongs to, or films.
    if (typed.trim() && route.page !== 'shelf') {
      navigate(pathOf({ page: 'shelf', shelf: shelfAt(route) ?? 'films' }))
    }
  }
  return (
    <label className="search">
      <SearchIcon />
      <input
        id={SEARCH_FIELD}
        value={search}
        placeholder="Search"
        aria-label="Search the library"
        autoComplete="off"
        spellCheck={false}
        enterKeyHint="search"
        onChange={(event) => change(event.target.value)}
        onKeyDown={(event) => {
          if (event.key !== 'ArrowDown') return
          event.preventDefault()
          leaveSearch()
        }}
      />
    </label>
  )
}

function ServerTab({ route }: { route: Route }) {
  const isCurrent = route.page === 'server' || route.page === 'addon'
  return (
    <PageLink
      className="tab place-tab"
      to="/server/libraries"
      aria-current={isCurrent ? 'page' : undefined}
    >
      Server
    </PageLink>
  )
}

function PersonTab({ route }: { route: Route }) {
  const { name } = useMe()
  const isCurrent = route.page === 'account'
  return (
    <PageLink className="tab place-tab person" to={ACCOUNT} aria-current={isCurrent ? 'page' : undefined}>
      <span className="cut">{name}</span>
    </PageLink>
  )
}

function Away() {
  const { serverName } = useCatalogue()
  return (
    <p className="away" role="status">
      Can't reach {serverName || 'the server'}. Trying again.
    </p>
  )
}

function shelfAt(route: Route): Shelf | null {
  return 'shelf' in route ? route.shelf : null
}
