import type { Library, User } from '../api/types'
import { upcomingDay } from './dates'

export interface Access {
  allLibraries: boolean
  libraryIds: string[]
}

export function canSee({ allLibraries, libraryIds }: Access, libraryId: string): boolean {
  return allLibraries || libraryIds.includes(libraryId)
}

/** What someone sees after one library is ticked or unticked for them. */
export function accessAfter(
  user: Access,
  libraries: Array<Pick<Library, 'id'>>,
  libraryId: string,
  isOn: boolean,
): Access {
  const others = libraries
    .map((library) => library.id)
    .filter((id) => id !== libraryId && canSee(user, id))
  // Someone who sees everything also sees new libraries. That ends once one is taken away.
  return { allLibraries: false, libraryIds: isOn ? [...others, libraryId] : others }
}

/** `All`, `3 of 6`, or `Nothing`. */
export function accessLine(user: Access, libraries: Array<Pick<Library, 'id'>>): string {
  if (user.allLibraries) return 'All'
  const seen = libraries.filter((library) => canSee(user, library.id)).length
  return seen === 0 ? 'Nothing' : `${seen} of ${libraries.length}`
}

/** How far someone is with signing in, or null when there is nothing to say about it. */
export function signInState({ role, passwordSet, inviteExpiresAt }: User): string | null {
  if (role === 'owner') return 'Owner'
  if (inviteExpiresAt) {
    const link = passwordSet ? 'New password link' : 'Invited, link'
    return `${link} valid until ${upcomingDay(inviteExpiresAt)}`
  }
  return passwordSet ? null : 'No password yet, keys only'
}
