import path from 'node:path'

export const VIDEO_EXTENSIONS = new Set(['.mkv', '.mp4', '.m4v', '.avi', '.mov', '.webm', '.ts', '.m2ts', '.wmv', '.mpg', '.mpeg', '.flv'])
/** Smallest .ts file taken as video (an MPEG transport stream); smaller ones are almost always TypeScript source. */
export const MIN_TS_BYTES = 1024 * 1024

/** Whether a file with a video extension really is one: `.ts` is shared with TypeScript, so small ones are skipped. */
export function isVideoSize(ext: string, size: number): boolean {
  return ext !== '.ts' || size >= MIN_TS_BYTES
}

export const SUBTITLE_EXTENSIONS = new Set(['.srt', '.vtt', '.ass', '.ssa'])

/** Release tags that end a title in scene-style names. */
const JUNK = new RegExp(
  '\\b(' +
    [
      '2160p', '1080p', '1080i', '720p', '576p', '480p', '4k', 'uhd', 'hdr', 'hdr10', 'dv', 'dovi',
      'bluray', 'blu-ray', 'bdrip', 'brrip', 'remux', 'web-?dl', 'web-?rip', 'webrip', 'hdtv', 'dvdrip', 'dvd',
      'x264', 'x265', 'h\\.?264', 'h\\.?265', 'hevc', 'avc', 'av1', 'xvid', '10bit', '8bit',
      'aac', 'ac3', 'eac3', 'dts', 'truehd', 'atmos', 'ddp?5\\.1', '5\\.1', '7\\.1',
      'proper', 'repack', 'extended', 'unrated', 'remastered', 'imax', 'internal', 'multi', 'subbed', 'dubbed',
    ].join('|') +
    ')\\b',
  'i',
)

const YEAR = /(?:^|[\s(\[])((?:19|20)\d{2})(?=$|[\s)\]])/g

export interface MovieGuess {
  kind: 'movie'
  title: string
  year: number | null
}

export interface EpisodeGuess {
  kind: 'episode'
  show: string
  year: number | null
  season: number | null
  episode: number | null
  episodeEnd: number | null
}

/** Dots and underscores to spaces, bracketed tags removed, whitespace collapsed. */
function clean(raw: string): string {
  return raw
    .replace(/[._]+/g, ' ')
    .replace(/\[[^\]]*\]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
}

/** Splits "Title (2019) 1080p" into a title and a year, dropping everything after the year or the first release tag. */
export function splitTitleYear(raw: string): { title: string; year: number | null } {
  const text = clean(raw)
  let year: number | null = null
  let cut = text.length
  // The last plausible year wins, so "2001 A Space Odyssey 1968" keeps "2001" in the title.
  for (const m of text.matchAll(YEAR)) {
    const idx = m.index + m[0].indexOf(m[1]!)
    if (idx === 0) continue
    year = Number(m[1])
    cut = idx
  }
  const junk = JUNK.exec(text)
  if (junk && junk.index > 0 && junk.index < cut) {
    cut = junk.index
    if (year !== null && text.indexOf(String(year)) > cut) year = null
  }
  const title = text
    .slice(0, cut)
    .replace(/[\s([\-]+$/g, '')
    .trim()
  return { title, year }
}

/** A film: the file name, or its folder when the file name says too little (e.g. "movie.mkv"). */
export function parseMovie(filePath: string): MovieGuess {
  const base = path.parse(filePath).name
  const fromFile = splitTitleYear(base)
  if (fromFile.year !== null && fromFile.title) return { kind: 'movie', ...fromFile }
  const folder = splitTitleYear(path.basename(path.dirname(filePath)))
  if (folder.title && folder.year !== null) return { kind: 'movie', ...folder }
  return { kind: 'movie', title: fromFile.title || folder.title, year: fromFile.year }
}

const SXE = /\bs(\d{1,2})[\s._-]?e(\d{1,3})(?:[\s._-]?(?:e|-e?)(\d{1,3}))?/i
const NXN = /\b(\d{1,2})x(\d{2,3})(?:[-x](\d{2,3}))?\b/i
const SEASON_DIR = /^(?:season|series|s)[\s._-]*(\d{1,2})$/i
const SPECIALS_DIR = /^(?:specials?|extras?)$/i
const EPISODE_ONLY = /(?:^|\b)(?:e|ep|episode)[\s._-]*(\d{1,3})\b|^(\d{1,3})(?=[\s._-]|$)/i

interface NamedTitle {
  title: string
  year: number | null
}

/**
 * An episode, from a path relative to the library folder:
 * `Show (2020)/Season 01/Show.S01E02.mkv`, `Show/S01E02E03.mkv`, `Show.1x02.mkv`.
 */
export function parseEpisode(relativePath: string): EpisodeGuess {
  const { dirs, file } = splitPath(relativePath)
  const { titleInFile, ...numbers } = episodeNumbers(dirs, file)
  const folders = showFolders(dirs)
  const named = splitTitleYear(titleInFile)

  // The folder that says the same as the file, since the show may lie in a folder of many. When
  // none does, the top folder is the show.
  const folder = folders.find((f) => isSameTitle(f, named)) ?? folders.find((f) => isNearlySameTitle(f, named)) ?? folders[0]
  const { title, year } = folder ?? named
  return { kind: 'episode', show: title, year, ...numbers }
}

/**
 * An episode among films, or null when the name doesn't clearly say it is one. The folders
 * there are more often a genre or a collection than a show, so the name of the file counts more.
 */
export function parseEpisodeAmongFilms(relativePath: string): EpisodeGuess | null {
  const { dirs, file } = splitPath(relativePath)
  const { titleInFile, ...numbers } = episodeNumbers(dirs, file)
  const isNumbered = SXE.test(file) || (dirs.some((d) => SEASON_DIR.test(d)) && numbers.episode !== null)
  if (!isNumbered) return null

  const folders = showFolders(dirs)
  const named = splitTitleYear(titleInFile)
  const { title, year } = folders.find((f) => isSameTitle(f, named)) ?? (named.title ? named : (folders.at(-1) ?? named))
  return title ? { kind: 'episode', show: title, year, ...numbers } : null
}

/** The show as the file itself calls it, which its folder may spell in another way. */
export function showInFileName(filePath: string): NamedTitle | null {
  const { dirs, file } = splitPath(filePath)
  const named = splitTitleYear(episodeNumbers(dirs, file).titleInFile)
  return named.title ? named : null
}

function splitPath(filePath: string): { dirs: string[]; file: string } {
  const parts = filePath.split(/[\\/]/).filter(Boolean)
  return { dirs: parts.slice(0, -1), file: path.parse(parts.at(-1) ?? '').name }
}

function episodeNumbers(dirs: string[], file: string) {
  const inFile = SXE.exec(file) ?? NXN.exec(file)
  if (inFile) {
    const episode = Number(inFile[2])
    const last = inFile[3] ? Number(inFile[3]) : episode
    return { season: Number(inFile[1]), episode, episodeEnd: Math.max(episode, last), titleInFile: file.slice(0, inFile.index) }
  }

  let season: number | null = null
  for (const dir of dirs) {
    const inFolder = SEASON_DIR.exec(dir)
    if (inFolder) season = Number(inFolder[1])
    else if (SPECIALS_DIR.test(dir)) season = 0
  }
  const alone = EPISODE_ONLY.exec(clean(file))
  const episode = alone ? Number(alone[1] ?? alone[2]) : null
  return { season, episode, episodeEnd: episode, titleInFile: '' }
}

/** The folders that may be a show, from the top one down. */
function showFolders(dirs: string[]): NamedTitle[] {
  return dirs.filter((dir) => !SEASON_DIR.test(dir) && !SPECIALS_DIR.test(dir)).map(splitTitleYear)
}

function isSameTitle(a: NamedTitle, b: NamedTitle): boolean {
  return normalizeTitle(a.title) === normalizeTitle(b.title)
}

/** Whether one goes on where the other ends: `3 Body Problems` and `3 Body Problem`. */
function isNearlySameTitle(a: NamedTitle, b: NamedTitle): boolean {
  const [one, other] = [normalizeTitle(a.title), normalizeTitle(b.title)]
  if (!one || !other) return false
  return one.startsWith(other) || other.startsWith(one)
}

/** Lower-case, accents and punctuation removed: how titles are compared. */
export function normalizeTitle(title: string): string {
  return title
    .normalize('NFKD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/&/g, ' and ')
    .replace(/[^a-z0-9]+/g, ' ')
    .trim()
}

export function matchKey(title: string, year: number | null): string {
  return `${normalizeTitle(title)}|${year ?? ''}`
}

const LANG2TO3: Record<string, string> = {
  en: 'eng', de: 'ger', fr: 'fre', es: 'spa', it: 'ita', pt: 'por', nl: 'dut', sv: 'swe', no: 'nor', da: 'dan',
  fi: 'fin', pl: 'pol', ru: 'rus', uk: 'ukr', cs: 'cze', hu: 'hun', ro: 'rum', el: 'gre', tr: 'tur', ar: 'ara',
  he: 'heb', hi: 'hin', bn: 'ben', ja: 'jpn', ko: 'kor', zh: 'chi', th: 'tha', vi: 'vie', id: 'ind', ms: 'may',
}
const LANG_NAMES: Record<string, string> = {
  english: 'eng', german: 'ger', french: 'fre', spanish: 'spa', italian: 'ita', portuguese: 'por', dutch: 'dut',
  russian: 'rus', japanese: 'jpn', korean: 'kor', chinese: 'chi', hindi: 'hin', bengali: 'ben', arabic: 'ara',
}
const LANG3 = new Set(Object.values(LANG2TO3).concat(['deu', 'fra', 'nld', 'ces', 'ron', 'ell', 'zho', 'msa']))

export interface SubtitleGuess {
  lang: string
  forced: boolean
}

/**
 * Language and forced flag from what follows the video's name:
 * `Film.en.srt`, `Film.eng.forced.srt`, `Film.English.srt`.
 */
export function parseSubtitleTags(videoBase: string, subtitleFile: string): SubtitleGuess | null {
  const subBase = path.parse(subtitleFile).name
  if (!subBase.toLowerCase().startsWith(videoBase.toLowerCase())) return null
  const tags = subBase
    .slice(videoBase.length)
    .split(/[.\s_-]+/)
    .filter(Boolean)
    .map((t) => t.toLowerCase())
  let lang = 'und'
  let forced = false
  for (const t of tags) {
    if (t === 'forced') forced = true
    else if (LANG2TO3[t]) lang = LANG2TO3[t]
    else if (LANG3.has(t)) lang = t
    else if (LANG_NAMES[t]) lang = LANG_NAMES[t]
  }
  return { lang, forced }
}
