import type { LinkedService } from '../api/types'
import { counted, joined } from './words'

/** What the parts of a video add-on are called. */
const RESOURCES: Record<string, string> = {
  catalog: 'Catalogues',
  meta: 'Details',
  stream: 'Streams',
  subtitles: 'Subtitles',
}

/** The same for what a music add-on can do, in the order shown. */
const ABILITIES: Record<string, string> = {
  search: 'Search',
  pages: 'Artists, albums and playlists',
  home: 'Home rows',
  moods: 'Moods and genres',
  podcasts: 'Podcasts',
  stations: 'Live radio',
  radio: 'Similar songs',
  lyrics: 'Lyrics',
  import: 'Playlist import',
}
/** The abilities that come with rows of their own on Home. */
const HOME_ABILITIES = ['home', 'moods', 'podcasts', 'stations']

const TYPES: Record<string, string> = {
  movie: 'Films',
  series: 'Shows',
  channel: 'Channels',
  tv: 'Live TV',
}

const STATUS: Record<LinkedService['status'], string> = {
  online: 'Working',
  error: 'Not responding',
  paused: 'Off',
  unknown: 'Not checked',
}

export const statusOf = ({ status }: Pick<LinkedService, 'status'>): string => STATUS[status]

/** Everything it offers, in words. Empty while its manifest hasn't been read. */
export function offersOf({ addon }: LinkedService): string[] {
  if (!addon) return []
  const resources = addon.resources.flatMap((resource) => RESOURCES[resource] ?? [])
  const abilities = Object.keys(ABILITIES).filter((ability) => addon.abilities.includes(ability))
  return [...resources, ...abilities.map((ability) => ABILITIES[ability]!)]
}

/** The line in the list: `Streams · Subtitles`, `12 catalogues, not on Home · Details`. */
export function brings(service: LinkedService): string {
  if (service.kind === 'provider' && !service.addon) return 'Music'
  const offers = offersOf(service)
  if (offers.length === 0) return 'Not read yet'

  const catalogues = service.addon?.catalogs.length ?? 0
  const home = service.hideCatalogs ? ', not on Home' : ''
  const parts = offers.map((offer) =>
    offer === RESOURCES.catalog && catalogues > 0 ? counted(catalogues, 'catalogue') + home : offer,
  )
  return joined(parts)
}

export const typeName = (type: string): string => TYPES[type] ?? type

/** Whether it adds rows to Home, which can be left out there. */
export function homeRows({ kind, addon }: LinkedService): 'catalogues' | 'music' | null {
  if (!addon) return null
  if (kind === 'addon' && addon.catalogs.length > 0) return 'catalogues'
  return addon.abilities.some((ability) => HOME_ABILITIES.includes(ability)) ? 'music' : null
}

/** Whether apps get links from it, which can go through the server instead. */
export function hasLinks({ addon }: LinkedService): boolean {
  return addon?.resources.some((resource) => resource === 'stream' || resource === 'subtitles') ?? false
}

/** A music provider without a manifest takes its key apart from its address. */
export function takesKey({ kind, addon }: LinkedService): boolean {
  return kind === 'provider' && addon === null
}

/** Names of catalogues by what they list, since there is often one of each name for films and series. */
export function cataloguesByType({ addon }: LinkedService): Array<{ type: string; names: string[] }> {
  const types = new Map<string, string[]>()
  for (const { type, name } of addon?.catalogs ?? []) {
    types.set(type, [...(types.get(type) ?? []), name])
  }
  return [...types].map(([type, names]) => ({ type: typeName(type), names }))
}

/** The ids of a list after one of them has moved, or null when nothing changes. */
export function movedTo(ids: string[], id: string, index: number): string[] | null {
  const from = ids.indexOf(id)
  const to = Math.max(0, Math.min(index, ids.length - 1))
  if (from < 0 || from === to) return null
  const others = ids.filter((other) => other !== id)
  return others.toSpliced(to, 0, id)
}
