import { type Context, Hono } from 'hono'
import type { AppDeps } from '../context.js'
import { ApiError } from '../http/errors.js'
import type { LinkedArtistPage } from '../links/musicAddonCatalog.js'
import { firstOf } from '../links/refreshingCache.js'
import { type ArtistRow, albumsOfArtist, artistById, artistByName, tracksOfArtist } from '../music/catalog.js'
import { serverId } from '../surfaces/common.js'
import { parseSourceUrl } from '../surfaces/provider.js'
import { type ArtistPage, OWN_TOP_SONGS, artistPageById, artistPageByIdentity, artistSection, linkedArtistPage, ownArtistPage, withLinkedPage } from './artistPage.js'
import { accountAuth, accountShapes, countryFrom } from './common.js'

/**
 * The artist pages of Last Music Player's account API: by id (`/catalog/artists/<id>`, from
 * Home rows) and by identity (`/catalog/artists/detail?name=`, from search and the library).
 */

const ID = /^[0-9A-Za-z]{16}$/
const MAX_SONGS = 5000
/** An own artist's page doesn't wait longer than this for what a linked service adds. */
const LINKED_WAIT_MS = 5_000

/** `pictureOf` is the picture of an artist in the own library. */
export function artistRoutes(deps: AppDeps, pictureOf: (libIds: number[], artist: ArtistRow) => string | undefined) {
  const { db } = deps
  const sid = serverId(deps.secret)
  const shapes = accountShapes(sid)
  const app = new Hono()
  const auth = (c: Context) => accountAuth(deps, c)
  const notFound = () => new ApiError(404, 'not_found', "That isn't on this server.")
  const musicFor = (c: Context) => deps.linkedMusic.forCountry(countryFrom(c))

  const ownPage = async (c: Context, libIds: number[], artist: ArtistRow, songLimit: number): Promise<ArtistPage> => {
    const own = ownArtistPage(shapes, {
      artist,
      picture: pictureOf(libIds, artist),
      songs: tracksOfArtist(db, libIds, artist.id, songLimit),
      releases: albumsOfArtist(db, libIds, artist.id),
    })
    const linked = await firstOf(musicFor(c).artistPageNamed(artist.name), LINKED_WAIT_MS)
    return linked ? withLinkedPage(own, linked) : own
  }

  // ---- By identity ------------------------------------------------------------
  // Registered before the pages by id, which would otherwise take "detail" as an id.

  const ownArtistFrom = (c: Context, libIds: number[]): ArtistRow | undefined => {
    const catalogId = c.req.query('catalogId')
    if (catalogId) return ID.test(catalogId) ? artistById(db, libIds, catalogId) : undefined
    const address = c.req.query('sourceUrl')
    if (address) {
      const ref = parseSourceUrl(sid, address)
      return ref?.kind === 'artist' ? artistById(db, libIds, ref.id) : undefined
    }
    const name = c.req.query('name')?.trim()
    if (!name) throw new ApiError(400, 'invalid_request', 'Send one of catalogId, sourceUrl or name.')
    return artistByName(db, libIds, name)
  }

  const linkedArtistFrom = async (c: Context): Promise<LinkedArtistPage | null> => {
    const catalogId = c.req.query('catalogId')
    const name = c.req.query('name')?.trim()
    if (catalogId) return musicFor(c).artist(catalogId)
    return name ? musicFor(c).artistPageNamed(name) : null
  }

  const pageByIdentity = async (c: Context, songLimit: number): Promise<ArtistPage> => {
    const { libIds } = auth(c)
    const own = ownArtistFrom(c, libIds)
    if (own) return ownPage(c, libIds, own, songLimit)
    const linked = await linkedArtistFrom(c)
    if (!linked) throw notFound()
    return linkedArtistPage(linked)
  }

  app.get('/music/catalog/artists/detail', async (c) => {
    const page = await pageByIdentity(c, OWN_TOP_SONGS)
    return c.json({ ...artistPageByIdentity(page), stale: false, fetchedAt: deps.now().toISOString() })
  })

  /** "See all" on an artist page. */
  app.get('/music/catalog/artists/detail/view/:section', async (c) => {
    const limit = Math.min(200, Math.max(1, Number.parseInt(c.req.query('limit') ?? '100', 10) || 100))
    const section = artistSection(await pageByIdentity(c, limit), c.req.param('section'))
    if (!section) throw notFound()
    return c.json({ resourceType: section.resourceType, items: section.onIdentityPages.slice(0, limit) })
  })

  /** An artist by name, for a song's artist link. Only our own: the Player goes on to ask for the page by name or id. */
  app.get('/music/catalog/artists/resolve', (c) => {
    const { libIds } = auth(c)
    const name = c.req.query('name')?.trim()
    const artist = name ? artistByName(db, libIds, name) : undefined
    if (!artist) throw notFound()
    return c.json({ artist: shapes.artistItem(artist, pictureOf(libIds, artist)) })
  })

  // ---- By id ------------------------------------------------------------------

  const pageById = async (c: Context, id: string, songLimit: number): Promise<ArtistPage> => {
    const { libIds } = auth(c)
    const own = ID.test(id) ? artistById(db, libIds, id) : undefined
    if (own) return ownPage(c, libIds, own, songLimit)
    const linked = await musicFor(c).artist(id)
    if (!linked) throw notFound()
    return linkedArtistPage(linked)
  }

  app.get('/music/catalog/artists/:id', async (c) => c.json(artistPageById(await pageById(c, c.req.param('id'), OWN_TOP_SONGS))))

  /** "See all" on an artist page opened from Home, a page at a time. */
  app.get('/music/catalog/artists/:id/view/:section', async (c) => {
    const offset = Math.max(0, Number.parseInt(c.req.query('offset') ?? '0', 10) || 0)
    const limit = Math.min(100, Math.max(1, Number.parseInt(c.req.query('limit') ?? '50', 10) || 50))
    const section = artistSection(await pageById(c, c.req.param('id'), MAX_SONGS), c.req.param('section'))
    if (!section) throw notFound()
    const next = offset + limit
    const { resourceType, onIdPages: items } = section
    return c.json({ resourceType, items: items.slice(offset, next), ...(next < items.length && { nextOffset: next }) })
  })

  return app
}
