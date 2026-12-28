import { useEffect, useState } from 'react'
import { type ArtworkColour, artworkColour } from '../library/colour'

/** Small, as only the colour counts. Every pixel is looked at. */
const LONGEST_SIDE = 64

const colours = new Map<string, ArtworkColour>()

/** The colour of a poster or cover, or null until it is known. */
export function useArtworkColour(address: string | null): ArtworkColour | null {
  const [, setKnown] = useState<string | null>(null)

  useEffect(() => {
    if (!address || colours.has(address)) return
    let isCurrent = true
    void prepareColour(address).then(() => {
      if (isCurrent) setKnown(address)
    })
    return () => {
      isCurrent = false
    }
  }, [address])

  return (address && colours.get(address)) || null
}

export async function prepareColour(address: string): Promise<void> {
  if (colours.has(address)) return
  const image = new Image()
  image.src = address
  try {
    await image.decode()
    colours.set(address, artworkColour(pixelsOf(image)))
  } catch {
    // Without a picture the page keeps its neutral ground.
  }
}

export function clearColours(): void {
  colours.clear()
}

function pixelsOf(image: HTMLImageElement): Uint8ClampedArray | number[] {
  const { naturalWidth, naturalHeight } = image
  const scale = Math.min(1, LONGEST_SIDE / Math.max(naturalWidth, naturalHeight))
  const [width, height] = [naturalWidth, naturalHeight].map((side) => Math.max(1, Math.round(side * scale)))
  const canvas = document.createElement('canvas')
  canvas.width = width!
  canvas.height = height!
  const context = canvas.getContext('2d', { willReadFrequently: true })
  if (!context) return []
  context.imageSmoothingQuality = 'high'
  context.drawImage(image, 0, 0, width!, height!)
  return context.getImageData(0, 0, width!, height!).data
}
