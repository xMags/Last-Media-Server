/** The catalogue cuts descriptions off here, often in the middle of a word (`a terrible fu...`). */
const LONGEST_DESCRIPTION = 230

/** Ends such a description at a whole word. */
export function endAtWord(description: string | null): string | null {
  if (!description || description.length < LONGEST_DESCRIPTION) return description
  return description.replace(/\s+\S*\.{3}$/, '…')
}
