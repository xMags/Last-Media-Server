import { type Context, Hono, type Next } from 'hono'
import { z } from 'zod'
import { keyByPublicId, visibleLibraryIds } from '../auth/access.js'
import { type AppDeps, forwardedTrusted } from '../context.js'
import { ApiError } from '../http/errors.js'
import { readJson } from '../http/validate.js'
import { relayedAnswer } from '../links/relayedAnswer.js'
import { libraryArea } from '../media/libraryFile.js'
import { serveFile } from '../media/range.js'
import { audioFormat } from '../music/audioFormat.js'
import { type TrackRow, albumCover, trackById } from '../music/catalog.js'
import { publicOrigin, serverId } from '../surfaces/common.js'
import { isForeignUrl, parseSourceUrl } from '../surfaces/provider.js'
import { COVER_PREFIX, accountAuth, accountShapes } from './common.js'
import { linkedTrackJson } from './linkedShapes.js'
import { STREAM_LINK_TTL_MS, streamToken, verifyStreamToken } from './streamLinks.js'

/**
 * Playing and pictures in Last Music Player's account API. Songs of linked services play
 * through this server too, so the Player never learns where they come from.
 *
 * A stream link names one of our songs as `a-<song id>` and a linked one as
 * `l-<its address, base64url>`. Either is signed, so it opens only what was resolved.
 */

const ALBUM_ID = /^[0-9A-Za-z]{16}$/
const OWN_STREAM = /^a-([0-9A-Za-z]{16})$/
const LINKED_STREAM = /^l-([\w-]{1,3000})$/
const STREAM_PATH = '/v1/stream/'

/** A linked provider's picture, as links/linkedMusic.ts hands it out. */
const LINKED_COVER = /^https:\/\/lms\.invalid\/v1\/artwork\/x-([0-9A-Za-z]{16})\?/

const ResolveBody = z.object({ url: z.string().min(1).max(2048), quality: z.string().max(16).optional() })

/** What a link's signature covers: a song of ours by its bare id, a linked one by the whole stream id. */
const signedName = (streamId: string) => OWN_STREAM.exec(streamId)?.[1] ?? streamId

type StreamTarget = { kind: 'own'; track: TrackRow } | { kind: 'linked'; sourceUrl: string }

export function playbackRoutes(deps: AppDeps) {
  const { db } = deps
  const sid = serverId(deps.secret)
  const { trackJson } = accountShapes(sid)
  const app = new Hono()

  const auth = (c: Context) => accountAuth(deps, c)
  const notFound = () => new ApiError(404, 'not_found', "That isn't on this server.")
  const now = () => deps.now().getTime()

  // ---- Playing ----------------------------------------------------------------

  app.post('/music/resolve', async (c) => {
    const { key, libIds } = auth(c)
    const { url } = await readJson(c, ResolveBody)
    const origin = publicOrigin(c, forwardedTrusted(c, deps))
    const streamUrl = (streamId: string) =>
      `${origin}${STREAM_PATH}${streamId}?media_token=${streamToken(deps.secret, signedName(streamId), key.publicId, now() + STREAM_LINK_TTL_MS)}`
    c.header('cache-control', 'no-store')

    const ref = parseSourceUrl(sid, url)
    const track = ref?.kind === 'track' ? trackById(db, libIds, ref.id) : undefined
    if (track) return c.json({ result: { ...trackJson(track), audio: audioFormat(track), streamUrl: streamUrl(`a-${track.id}`) } })

    const linked = isForeignUrl(sid, url) ? await deps.links.providerResolve(url) : null
    if (!linked) throw notFound()
    // The Player also resolves the next song ahead of time, which gives its add-on a head start.
    void deps.links.prepareSong(url)
    const song = linkedTrackJson({ ...linked.track, sourceUrl: url })
    return c.json({ result: { ...song, streamUrl: streamUrl(`l-${Buffer.from(url).toString('base64url')}`) } })
  })

  /** What a signed stream link opens, for a key that still exists and still sees the song. */
  const streamTarget = (streamId: string, token: string): StreamTarget | null => {
    const keyId = verifyStreamToken(deps.secret, signedName(streamId), token, now())
    const owner = keyId ? keyByPublicId(db, keyId) : undefined
    if (!owner) return null

    const address = LINKED_STREAM.exec(streamId)?.[1]
    if (address) return { kind: 'linked', sourceUrl: Buffer.from(address, 'base64url').toString() }
    const trackId = OWN_STREAM.exec(streamId)?.[1]
    const track = trackId ? trackById(db, visibleLibraryIds(db, owner.user), trackId) : undefined
    return track ? { kind: 'own', track } : null
  }

  /**
   * Signed stream links share /v1/stream/ with the Provider API's key-in-query
   * links (surfaces/provider.ts); a request without `media_token` is theirs.
   */
  app.on(['GET', 'HEAD'], '/stream/:streamId', async (c: Context, next: Next) => {
    const token = c.req.query('media_token')
    if (token === undefined) return next()

    const target = streamTarget(c.req.param('streamId') ?? '', token)
    if (!target) throw new ApiError(403, 'link_invalid', 'This link is no longer valid.')
    const part = { method: c.req.method, range: c.req.header('range'), ifRange: c.req.header('if-range') }
    if (target.kind === 'linked') return relayedAnswer(deps.log, deps.links.openSong(target.sourceUrl, { ...part, signal: c.req.raw.signal }))

    const { path, libraryId } = target.track
    return serveFile(path, { ...part, within: libraryArea(db, deps.env.mediaRoot, libraryId) })
  })

  /** Whether a stream link still plays, for the Player to tell an expired link from a missing song. */
  app.get('/music/stream', (c) => {
    auth(c)
    const link = URL.parse(c.req.query('url') ?? '')
    const token = link?.searchParams.get('media_token')
    if (!link?.pathname.startsWith(STREAM_PATH) || !token) throw notFound()

    const streamId = link.pathname.slice(STREAM_PATH.length)
    if (!streamTarget(streamId, token)) throw new ApiError(403, 'link_invalid', 'This link is no longer valid.')
    return c.body(null, 200)
  })

  // ---- Pictures ---------------------------------------------------------------

  app.on(['GET', 'HEAD'], '/music/art/:coverId', async (c) => {
    const { libIds } = auth(c)
    const cover = c.req.param('coverId')
    const albumId = cover.startsWith(COVER_PREFIX) ? cover.slice(COVER_PREFIX.length) : ''
    if (!ALBUM_ID.test(albumId)) throw notFound()
    const res = await albumCover(db, libIds, albumId, c.req.method, deps.env.mediaRoot)
    if (!res) throw notFound()
    return res
  })

  /** The Player asks here for every picture that has an address of its own, which are those of linked services. */
  app.get('/music/artwork', async (c) => {
    auth(c)
    const address = c.req.query('url') ?? ''
    const { signal } = c.req.raw
    const linkId = LINKED_COVER.exec(address)?.[1]
    const path = linkId && new URL(address).searchParams.get('p')
    const opening = linkId ? deps.links.openCover(linkId, path ?? '', signal) : deps.links.openPicture(address, signal)
    return relayedAnswer(deps.log, opening)
  })

  return app
}
