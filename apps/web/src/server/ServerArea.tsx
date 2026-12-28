import type { ComponentType } from 'react'
import { usePage } from '../app/page'
import { PageLink } from '../controls/buttons'
import { type Route, SERVER_PAGES, type ServerPage, pathOf } from '../library/routes'
import { AddonPage } from './addons/AddonPage'
import { AddonsPage } from './addons/AddonsPage'
import { LibrariesPage } from './libraries/LibrariesPage'
import { OutsidePage } from './outside/OutsidePage'
import { PeoplePage } from './people/PeoplePage'
import { SettingsPage } from './settings/SettingsPage'

const PAGES: Record<ServerPage, { name: string; Page: ComponentType }> = {
  libraries: { name: 'Libraries', Page: LibrariesPage },
  people: { name: 'People and apps', Page: PeoplePage },
  addons: { name: 'Add-ons', Page: AddonsPage },
  outside: { name: 'Outside access', Page: OutsidePage },
  settings: { name: 'Settings', Page: SettingsPage },
}

/** The owner's pages about the server, with a list of them at the side. */
export function ServerArea({ route }: { route: Extract<Route, { page: 'server' | 'addon' }> }) {
  const section = route.page === 'server' ? route.section : 'addons'
  return (
    <div className="server">
      <nav className="server-pages" aria-label="Server">
        {SERVER_PAGES.map((page) => (
          <PageLink
            key={page}
            to={pathOf({ page: 'server', section: page })}
            aria-current={page === section ? 'page' : undefined}
          >
            {PAGES[page].name}
          </PageLink>
        ))}
      </nav>
      <div>
        {route.page === 'addon' ? (
          <AddonPage key={route.id} id={route.id} />
        ) : (
          <SectionPage key={section} section={section} />
        )}
      </div>
    </div>
  )
}

function SectionPage({ section }: { section: ServerPage }) {
  const { name, Page } = PAGES[section]
  usePage(name)
  return <Page />
}
