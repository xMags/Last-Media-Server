import type { AccessKey, LinkedService, OutsideView, Overview, User } from '../api/types'
import type { ServerPage } from '../library/routes'
import {
  type ServerStatus,
  addonsStatus,
  librariesStatus,
  outsideStatus,
  peopleStatus,
  settingsStatus,
} from '../library/serverStatus'
import { useLibraries } from '../state/libraries'
import { useUnnamed } from '../state/unnamed'
import { useAnswer } from '../state/useAnswer'

/** The tunnel connects and breaks off by itself. Its own page looks more often. */
const TUNNEL_MS = 10_000

/** How each part of the server stands. Null where there is nothing to say, or no answer yet. */
export function useServerStatus(): Record<ServerPage, ServerStatus | null> {
  const { list: libraries } = useLibraries()
  const { waiting } = useUnnamed()
  const { data: overview } = useAnswer<Overview>('/overview')
  const { data: people } = useAnswer<User[]>('/users')
  const { data: apps } = useAnswer<AccessKey[]>('/keys')
  const { data: addons } = useAnswer<LinkedService[]>('/links')
  const { data: outside } = useAnswer<OutsideView>('/outside', { everyMs: TUNNEL_MS })
  return {
    libraries: libraries && librariesStatus(libraries, waiting.length),
    people: people && apps && peopleStatus(people.length, apps.length),
    addons: addons && addonsStatus(addons),
    outside: outside && outsideStatus(outside),
    settings: overview && settingsStatus(overview.version),
  }
}
