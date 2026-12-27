import { isSameName } from '../links/songNames.js'

/** A title from an upload often goes on with the film, the actors and the label: "Song | Film | Singer". */
const TITLE_PARTS = /[|｜]/
const HASHTAG = /(^|\s)#(?=[\p{N}_]*\p{L})[\p{L}\p{N}_]+/gu
const GUEST_CREDIT = /\s(?:feat\.|ft\.|featuring)\s.*?(?=\s[-–—]\s|$)/i
/** Brackets a title starts with are part of its name: "(I Can't Get No) Satisfaction". */
const INNERMOST_BRACKETS = /(?<=\S)\s*[([【][^()[\]【】]*[)\]】]/g
const AROUND_DASH = /^(.+?)\s+([-–—])\s+(.+)$/
const RECORDING_NOTE = /\b(?:remaster(?:ed)?|remix|version|edit|lyrical|official (?:music |lyric )?(?:video|audio))\b|^title track$/i
const ARTIST_BREAK = /[,;&]|\s(?:feat|ft|featuring|with|x)\b\.?/i

/**
 * A song's name for a heading such as "More like …", where only the name matters:
 * "Song – A Tagline | Film (Remix)" becomes "Song". The artist decides which side of
 * "Artist - Song" is the song.
 */
export function shortSongName(title: string, artist: string): string {
  const upload = title.split(TITLE_PARTS).find((part) => part.trim()) ?? title
  const name = withoutBrackets(upload.replace(HASHTAG, '')).replace(GUEST_CREDIT, '').trim()
  return songIn(name, artist) || title
}

function withoutBrackets(name: string): string {
  const shorter = name.replace(INNERMOST_BRACKETS, '')
  return shorter === name ? name.trim() : withoutBrackets(shorter)
}

function songIn(name: string, artist: string): string {
  const [, before, dash, after] = AROUND_DASH.exec(name) ?? []
  if (!before || !dash || !after) return name

  const isArtist = (part: string) => artist.split(ARTIST_BREAK).some((each) => isSameName(each, part))
  if (isArtist(before)) return after
  return isArtist(after) || isTagline(dash, after) ? before : name
}

/** Long dashes set off a tagline. A hyphen may also join a film and its song, so there only words about the recording count. */
function isTagline(dash: string, part: string): boolean {
  return dash !== '-' || RECORDING_NOTE.test(part)
}
