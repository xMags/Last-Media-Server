/** Letters that are written differently, not only with an accent. */
const FOLDED: Record<string, string> = {
  ß: 'ss',
  ẞ: 'ss',
  æ: 'ae',
  Æ: 'ae',
  œ: 'oe',
  Œ: 'oe',
  ø: 'o',
  Ø: 'o',
  ł: 'l',
  Ł: 'l',
  đ: 'd',
  Đ: 'd',
  ð: 'd',
  Ð: 'd',
  ı: 'i',
  '’': "'",
  '‘': "'",
}
const TO_FOLD = new RegExp(`[${Object.keys(FOLDED).join('')}]`, 'gu')
const LETTER_OR_NUMBER = /[\p{L}\p{N}]/u
const ONLY_ASCII = /^[\x00-\x7f]*$/

/** Text prepared for searching, where accents and case don't matter. */
export function searchText(text: string): string {
  return text
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .replace(TO_FOLD, (letter) => FOLDED[letter] ?? letter)
    .toLowerCase()
}

/** The words of a query, each prepared for `matches`. */
export function searchWords(query: string): string[] {
  return searchText(query).split(/\s+/).filter(Boolean)
}

/**
 * Whether every word begins a word of `text`. Finding it in the middle of words too would list
 * every comedy for "me".
 */
export function matches(text: string, words: string[]): boolean {
  return words.every((word) => hasWordFrom(text, word))
}

function hasWordFrom(text: string, start: string): boolean {
  // Chinese and Japanese, among others, put no spaces between words.
  if (!ONLY_ASCII.test(start)) return text.includes(start)

  for (let at = text.indexOf(start); at >= 0; at = text.indexOf(start, at + 1)) {
    if (at === 0 || !LETTER_OR_NUMBER.test(text[at - 1]!)) return true
  }
  return false
}
