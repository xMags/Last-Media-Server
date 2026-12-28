import type { ReactNode } from 'react'
import type { User } from '../api/types'
import { when } from '../library/dates'
import { type StoragePart, hereToday, storage } from '../library/glance'
import type { ServerPage } from '../library/routes'
import { SHELF_NAMES } from '../library/titles'
import { size } from '../library/words'
import { useLibraries } from '../state/libraries'
import { useAnswer } from '../state/useAnswer'

const MOST_PEOPLE = 3

/** How full the server is and who was here, which the page of people tells by itself. */
export function GlanceBoxes({ section }: { section: ServerPage }) {
  const { list: libraries } = useLibraries()
  const { data: people } = useAnswer<User[]>('/users')
  const parts = storage(libraries ?? [])
  const here = hereToday(people ?? [])
  return (
    <div className="glance-boxes">
      {parts.length > 0 && <StorageBox parts={parts} />}
      {section !== 'people' && here.length > 0 && <HereTodayBox people={here} />}
    </div>
  )
}

function StorageBox({ parts }: { parts: StoragePart[] }) {
  const total = parts.reduce((sum, part) => sum + part.bytes, 0)
  return (
    <GlanceBox name="Storage" tally={size(total)}>
      <div className="storage-bar" aria-hidden="true">
        {parts.map(({ shelf, bytes }) => (
          <span key={shelf} className={`storage-${shelf}`} style={{ width: `${(bytes / total) * 100}%` }} />
        ))}
      </div>
      <ul>
        {parts.map(({ shelf, bytes }) => (
          <li key={shelf}>
            <span className={`storage-mark storage-${shelf}`} />
            <span className="glance-name">{SHELF_NAMES[shelf]}</span>
            <span className="quiet">{size(bytes)}</span>
          </li>
        ))}
      </ul>
    </GlanceBox>
  )
}

function HereTodayBox({ people }: { people: User[] }) {
  const more = people.length - MOST_PEOPLE
  return (
    <GlanceBox name="Here today">
      <ul className="glance-people">
        {people.slice(0, MOST_PEOPLE).map((person) => (
          <li key={person.id}>
            <span className="initial" aria-hidden="true">
              {[...person.name][0]?.toUpperCase()}
            </span>
            <span className="glance-name">{person.name}</span>
            <span className="quiet">{when(person.lastActiveAt)}</span>
          </li>
        ))}
      </ul>
      {more > 0 && <p className="quiet">and {more} more</p>}
    </GlanceBox>
  )
}

interface GlanceBoxProps {
  name: string
  tally?: string
  children: ReactNode
}

function GlanceBox({ name, tally, children }: GlanceBoxProps) {
  return (
    <section className="glance-box" aria-label={name}>
      <p className="glance-heading">
        <b>{name}</b>
        {tally && <span className="quiet">{tally}</span>}
      </p>
      {children}
    </section>
  )
}
