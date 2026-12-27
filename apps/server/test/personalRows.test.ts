import { describe, expect, it } from 'vitest'
import { broadcastAddress } from '../src/links/musicAddress.js'
import { type Answer, FAR_ALBUM, FAR_SONG, REMOTE_BAND, SONG, type Shelf, page, setup, song } from './songbird.js'

/** The Home rows a linked add-on fills for one person: lmp/personalRows.ts. */

const TODAY = new Date('2026-05-10T12:00:00Z')
const TITLES = ['More like Far Song', 'New from artists you love', 'More mixes for you']

const farSong = { title: 'Far Song', artist: 'Remote Band feat. A Guest', sourceUrl: SONG, artistCatalogId: page('artist', 'UC1') }
const newAlbum = { ...FAR_ALBUM, id: 'al-2', title: 'Newer', year: 2026 }

/** What goes with a seed: songs named after it, one of which the listener has already. */
const radio: Answer = ({ body }) => {
  const seed = body as { songId?: string; artistId?: string; title?: string }
  const name = seed.songId ?? seed.artistId ?? seed.title
  return Response.json({ songs: [{ ...song('own', 'Opening'), artists: ['Harbour Lights'] }, song(`${name}-1`), song(`${name}-2`)] })
}

const listenerAnswers: Record<string, Answer> = {
  '/v1/radio': radio,
  '/v1/artists/UC1': () => Response.json({ ...REMOTE_BAND, songs: [FAR_SONG], albums: [newAlbum, FAR_ALBUM], singles: [] }),
}

async function setupListener() {
  let now = TODAY
  const server = await setup(listenerAnswers, () => now)
  const { call, read, askedPaths } = server
  let plays = 0
  const play = (track: object) => call('/music/history/batch', { events: [{ eventId: `event-${++plays}`, track, playedAt: now.getTime() + plays }] })
  const shelves = async () => ((await read('/music/catalog/discovery')) as { shelves: Shelf[] }).shelves
  const personal = async () => (await shelves()).filter((shelf) => shelf.id.startsWith('personal-'))
  const radioCalls = () => askedPaths().filter((path) => path === '/v1/radio').length
  return { ...server, play, shelves, personal, radioCalls, setNow: (date: Date) => (now = date) }
}

describe('Home rows for one person', () => {
  it('stay away until they have played something', async () => {
    const { personal, play, radioCalls } = await setupListener()
    expect(await personal()).toEqual([])
    await play({ title: 'First talk', artist: 'Far Talk', sourceUrl: broadcastAddress('songbird', 'episodes', 'ep-1') })
    expect(await personal()).toEqual([])
    expect(radioCalls()).toBe(0)
  })

  it("come between this server's rows and the add-on's own", async () => {
    const { shelves, play } = await setupListener()
    await play(farSong)
    const titles = (await shelves()).map((shelf) => shelf.title)
    expect(titles.slice(0, 6)).toEqual(['Albums', 'Artists', ...TITLES, 'Top songs'])
  })

  it('hold similar songs, this year’s releases and mixes that open in full', async () => {
    const { personal, play, read, call } = await setupListener()
    await play(farSong)
    const [similar, releases, mixes] = await personal()
    expect(similar!.items.map((item) => item.title)).toEqual(['Opening', 'yt-abc-1', 'yt-abc-2'])
    expect(releases!.items).toMatchObject([{ title: 'Newer', releaseDate: '2026' }])
    expect(mixes!.items).toMatchObject([{ title: 'Discovery Mix' }, { title: 'Remote Band Mix', artworkUrl: REMOTE_BAND.artworkUrl }])
    expect(await read('/music/catalog/shelves/personal-similar')).toMatchObject({ items: similar!.items })

    const open = (mix: Record<string, unknown>) => read(`/music/catalog/playlists/${encodeURIComponent(String(mix.catalogId))}`)
    // What the listener has already is no discovery.
    expect((await open(mixes!.items[0]!)).tracks).toMatchObject([{ title: 'yt-abc-1' }, { title: 'yt-abc-2' }])
    expect((await open(mixes!.items[1]!)).tracks).toMatchObject([{ title: 'Opening' }, { title: 'UC1-1' }, { title: 'UC1-2' }])
    expect((await call('/music/catalog/playlists/mix!unknown')).status).toBe(404)
  })

  it('go by name for songs of this server', async () => {
    const { personal, play, read, asked } = await setupListener()
    const { tracks } = await read('/music/library')
    await play(tracks.find((track: { title: string }) => track.title === 'Undertow'))
    expect((await personal())[0]).toMatchObject({ title: 'More like Undertow' })
    expect(asked.map((request) => request.body)).toContainEqual({ title: 'Undertow', artists: ['Harbour Lights'] })
  })

  it('take the song before when nothing goes with the last one', async () => {
    const { personal, play, read, answers } = await setupListener()
    answers['/v1/radio'] = (asked) => ((asked.body as { title?: string }).title ? new Response('unknown', { status: 404 }) : radio(asked))
    const { tracks } = await read('/music/library')
    await play(farSong)
    await play(tracks[0])
    expect((await personal())[0]).toMatchObject({ title: 'More like Far Song' })
  })

  it('follow the last song at once, and are otherwise chosen again the next day', async () => {
    const { personal, play, radioCalls, setNow } = await setupListener()
    await play(farSong)
    await personal()
    const before = radioCalls()
    await personal()
    expect(radioCalls()).toBe(before)

    await play({ ...farSong, title: 'Next Song – An Anthem | Far Film', sourceUrl: SONG.replace('yt-abc', 'yt-next') })
    await personal()
    expect((await personal())[0]!.title).toBe('More like Next Song')
    expect(radioCalls()).toBe(before + 1)

    setNow(new Date('2026-05-11T12:00:00Z'))
    await personal()
    expect(radioCalls()).toBeGreaterThan(before + 1)
  })

  it('stay away when the owner keeps the add-on off Home', async () => {
    const { personal, play, change } = await setupListener()
    await play(farSong)
    expect(await personal()).toHaveLength(TITLES.length)
    await change({ hideCatalogs: true })
    expect(await personal()).toEqual([])
  })
})
