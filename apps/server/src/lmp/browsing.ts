import { type Context, Hono } from 'hono'
import type { AppDeps } from '../context.js'
import { ApiError } from '../http/errors.js'
import { accountAuth, countryFrom } from './common.js'
import { linkedPlaylistItem } from './linkedShapes.js'
import { linkedStations } from './listening.js'

/**
 * The parts of Last Music Player's account API that only linked music add-ons can fill:
 * podcasts, live radio, the playlists behind a mood, and what to pass over in a video.
 */

const MAX_NAME_LENGTH = 200

export function browsingRoutes(deps: AppDeps) {
  const app = new Hono()
  const musicFor = (c: Context) => {
    accountAuth(deps, c)
    return deps.linkedMusic.forCountry(countryFrom(c))
  }

  app.get('/music/podcasts', async (c) => c.json({ podcasts: (await musicFor(c).podcasts()).map(linkedPlaylistItem) }))

  /** The stations of a country, or of any country by the name in `q`. */
  app.get('/music/stations', async (c) => {
    const music = musicFor(c)
    const name = (c.req.query('q') ?? '').trim().slice(0, MAX_NAME_LENGTH)
    return c.json({ stations: linkedStations(await (name ? music.stationsNamed(name) : music.stations())) })
  })

  app.get('/music/catalog/moods/:id', async (c) => {
    const mood = await musicFor(c).mood(c.req.param('id'))
    if (!mood) throw new ApiError(404, 'not_found', "That isn't on this server.")
    return c.json({ title: mood.title, playlists: mood.playlists.map(linkedPlaylistItem) })
  })

  app.get('/music/skips', async (c) => c.json({ skips: await musicFor(c).skips(c.req.query('sourceUrl') ?? '') }))

  return app
}
