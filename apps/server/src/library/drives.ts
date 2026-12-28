import fs from 'node:fs/promises'

/** An unplugged network drive can take minutes to say so. */
const ANSWER_MS = 1500

/** The drives of a Windows PC that answer, as `C:\`. */
export async function listDrives(): Promise<string[]> {
  const letters = Array.from({ length: 26 }, (_, i) => String.fromCharCode(65 + i))
  const drives = await Promise.all(letters.map(async (letter) => {
    const drive = `${letter}:\\`
    return (await answers(drive)) ? drive : null
  }))
  return drives.filter((drive) => drive !== null)
}

async function answers(drive: string): Promise<boolean> {
  let timer: NodeJS.Timeout | undefined
  const tooLate = new Promise<false>((resolve) => {
    timer = setTimeout(() => resolve(false), ANSWER_MS)
  })
  const isThere = fs.access(drive).then(() => true, () => false)
  try {
    return await Promise.race([isThere, tooLate])
  } finally {
    clearTimeout(timer)
  }
}
