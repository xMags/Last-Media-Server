import path from 'node:path'
import { type ProbeInfo, audioTrackLabel } from '../library/probe.js'
import { audioFormat } from '../music/audioFormat.js'

/** Words the desktop app shows as they are. */

const languages = new Intl.DisplayNames('en', { type: 'language' })

export function readProbe(probe: string | null): ProbeInfo | null {
  return probe ? (JSON.parse(probe) as ProbeInfo) : null
}

/** `English DTS-HD MA 5.1` for each sound track. */
export function soundLabels(probe: ProbeInfo | null): string[] {
  const labels = (probe?.audio ?? []).map((track) => [languageName(track.lang), audioTrackLabel({ ...track, lang: null })].filter(Boolean).join(' '))
  return [...new Set(labels)]
}

/** The languages of a file's subtitles, inside it and beside it. */
export function subtitleLabels(probe: ProbeInfo | null, beside: ReadonlyArray<{ lang: string; forced: boolean }>): string[] {
  const inside = (probe?.subtitles ?? []).map((s) => languageName(s.lang) ?? 'Unnamed')
  const files = beside.map((s) => {
    const name = languageName(s.lang) ?? 'Unnamed'
    return s.forced ? `${name} (forced)` : name
  })
  return [...new Set([...files, ...inside])]
}

/** The catalogue cuts descriptions off here, often in the middle of a word (`a terrible fu...`). */
const LONGEST_DESCRIPTION = 230

/** Ends such a description at a whole word. */
export function endAtWord(description: string | null): string | null {
  if (!description || description.length < LONGEST_DESCRIPTION) return description
  return description.replace(/\s+\S*\.{3}$/, '…')
}

interface SongFormat {
  path: string
  codec: string | null
  bitDepth: number | null
  sampleRate: number | null
  bitrate: number | null
}

/** One label for an album: its songs' format, only the codec when they differ in detail, else `Mixed`. */
export function albumFormat(songs: readonly SongFormat[]): string | null {
  const exact = new Set(songs.map((song) => songFormat(song, true)))
  if (exact.size === 1) return [...exact][0] ?? null
  const codecs = new Set(songs.map((song) => songFormat(song, false)))
  return codecs.size === 1 ? ([...codecs][0] ?? null) : 'Mixed'
}

function songFormat(song: SongFormat, detailed: boolean): string | null {
  if (path.extname(song.path).toLowerCase() === '.wv') return 'WavPack'
  const format = audioFormat(song)
  if (!format) return song.codec
  const name = format.codec === 'ape' ? "Monkey's Audio" : format.codec === 'vorbis' || format.codec === 'opus' ? capitalised(format.codec) : format.codec.toUpperCase()
  if (!detailed || !format.lossless || !format.bitDepth || !format.sampleRate) return name
  return `${name} ${format.bitDepth}/${Number((format.sampleRate / 1000).toFixed(1))}`
}

function languageName(code: string | null): string | null {
  if (!code || code === 'und') return null
  try {
    return languages.of(code) ?? code
  } catch {
    // Files can name a language anything at all.
    return code
  }
}

const capitalised = (word: string) => word.charAt(0).toUpperCase() + word.slice(1)
