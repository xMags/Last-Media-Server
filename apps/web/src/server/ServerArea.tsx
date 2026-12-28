import type { ComponentType } from 'react'
import { usePage } from '../app/page'
import { PageLink } from '../controls/buttons'
import { AddonsIcon, GlobeIcon, LibrariesIcon, PeopleIcon, SettingsIcon } from '../controls/icons'
import type { ServerStatus } from '../library/serverStatus'
import { type Route, SERVER_PAGES, type ServerPage, pathOf } from '../library/routes'
import { AddonPage } from './addons/AddonPage'
import { AddonsPage } from './addons/AddonsPage'
import { GlanceBoxes } from './GlanceBoxes'
import { LibrariesPage } from './libraries/LibrariesPage'
import { OutsidePage } from './outside/OutsidePage'
import { PeoplePage } from './people/PeoplePage'
import { SettingsPage } from './settings/SettingsPage'
import { useServerStatus } from './useServerStatus'

interface PageFacts {
  name: string
  Icon: ComponentType
  Page: ComponentType
  /** Whether it goes without the whole width of the window. */
  isColumn?: boolean
}

const PAGES: Record<ServerPage, PageFacts> = {
  libraries: { name: 'Libraries', Icon: LibrariesIcon, Page: LibrariesPage },
  people: { name: 'People and apps', Icon: PeopleIcon, Page: PeoplePage },
  addons: { name: 'Add-ons', Icon: AddonsIcon, Page: AddonsPage },
  outside: { name: 'Outside access', Icon: GlobeIcon, Page: OutsidePage, isColumn: true },
  settings: { name: 'Settings', Icon: SettingsIcon, Page: SettingsPage, isColumn: true },
}

/** The owner's pages about the server, with a list of them and how each one stands at the side. */
export function ServerArea({ route }: { route: Extract<Route, { page: 'server' | 'addon' }> }) {
  const section = route.page === 'server' ? route.section : 'addons'
  const status = useServerStatus()
  const isColumn = route.page === 'addon' || PAGES[section].isColumn
  return (
    <div className="server">
      <div className="server-side">
        <nav className="server-pages" aria-label="Server">
          {SERVER_PAGES.map((page) => (
            <PageLink
              key={page}
              to={pathOf({ page: 'server', section: page })}
              aria-current={page === section ? 'page' : undefined}
            >
              <PageName page={page} status={status[page]} />
            </PageLink>
          ))}
        </nav>
        <GlanceBoxes section={section} />
      </div>
      <div className={isColumn ? 'middle-column' : undefined}>
        {route.page === 'addon' ? (
          <AddonPage key={route.id} id={route.id} />
        ) : (
          <SectionPage key={section} section={section} />
        )}
      </div>
    </div>
  )
}

const TONES: Record<ServerStatus['tone'], string> = { plain: '', waiting: 'warn', failing: 'problem' }

function PageName({ page, status }: { page: ServerPage; status: ServerStatus | null }) {
  const { name, Icon } = PAGES[page]
  return (
    <>
      <Icon />
      <span className="server-page-name">
        {name}
        {status && <span className={`server-page-status ${TONES[status.tone]}`}>{status.text}</span>}
      </span>
    </>
  )
}

function SectionPage({ section }: { section: ServerPage }) {
  const { name, Page } = PAGES[section]
  usePage(name)
  return <Page />
}
