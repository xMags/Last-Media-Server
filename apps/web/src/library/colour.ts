/** Pixels looked at per picture. More doesn't change the colour that comes out. */
const SAMPLES = 4096
const HUE_STEPS = 24
const HIGHEST_SATURATION = 0.3
/** Below this share of coloured pixels a picture counts as black and white. */
const FAINTEST_COLOUR = 0.02
const NEUTRAL_SATURATION = 0.02
const NEUTRAL_HUE = 45

const PAGE_LIGHTNESS = 0.092
/** Yellow at the usual lightness looks olive. */
const YELLOW_LIGHTNESS = 0.085
const YELLOWS = { from: 40, to: 75 }
const ALBUM_DARK_LIGHTNESS = 0.12
const ALBUM_LIGHT_LIGHTNESS = 0.93

/** The strongest hue of an artwork, from which a page takes its ground. */
export interface ArtworkColour {
  /** In degrees. */
  hue: number
  /** From 0 to 1. */
  saturation: number
}

/** Red, green and blue from 0 to 255. */
export type Rgb = [number, number, number]

const NEUTRAL: ArtworkColour = { hue: NEUTRAL_HUE, saturation: NEUTRAL_SATURATION }

/** Reads pixels of four bytes each, in the order red, green, blue, alpha. */
export function artworkColour(pixels: Uint8ClampedArray | number[]): ArtworkColour {
  const every = Math.max(1, Math.floor(pixels.length / 4 / SAMPLES))
  const weights = new Array<number>(HUE_STEPS).fill(0)
  const saturations = new Array<number>(HUE_STEPS).fill(0)
  let seen = 0

  for (let at = 0; at + 3 < pixels.length; at += every * 4) {
    const { hue, saturation, lightness } = toHsl(pixels[at]!, pixels[at + 1]!, pixels[at + 2]!)
    seen += 1
    // Colour hardly shows in very dark and very light places.
    const weight = saturation * (1 - Math.abs(2 * lightness - 1))
    const step = Math.floor((hue / 360) * HUE_STEPS) % HUE_STEPS
    weights[step]! += weight
    saturations[step]! += weight * saturation
  }

  const coloured = weights.reduce((sum, weight) => sum + weight, 0)
  if (seen === 0 || coloured / seen < FAINTEST_COLOUR) return NEUTRAL

  // The share of the strongest hue calms the ground of a picture with many colours.
  const strongest = weights.lastIndexOf(Math.max(...weights))
  const share = weights[strongest]! / coloured
  const saturation = (saturations[strongest]! / weights[strongest]!) * Math.sqrt(share)
  return {
    hue: ((strongest + 0.5) * 360) / HUE_STEPS,
    saturation: Math.min(saturation, HIGHEST_SATURATION),
  }
}

/** The ground of a film or show page, dark in both themes. */
export function filmPage(colour: ArtworkColour): Rgb {
  const isYellow =
    colour.hue >= YELLOWS.from && colour.hue < YELLOWS.to && colour.saturation > NEUTRAL_SATURATION
  return atLightness(colour, isYellow ? YELLOW_LIGHTNESS : PAGE_LIGHTNESS)
}

export function albumPage(colour: ArtworkColour, isDark: boolean): Rgb {
  return atLightness(colour, isDark ? ALBUM_DARK_LIGHTNESS : ALBUM_LIGHT_LIGHTNESS)
}

export function cssColour([red, green, blue]: Rgb): string {
  return `rgb(${red} ${green} ${blue})`
}

function atLightness({ hue, saturation }: ArtworkColour, lightness: number): Rgb {
  const chroma = (1 - Math.abs(2 * lightness - 1)) * saturation
  const sector = hue / 60
  const middle = chroma * (1 - Math.abs((sector % 2) - 1))
  const base = lightness - chroma / 2
  const byte = (part: number) => Math.round((part + base) * 255)
  const [red, green, blue] = sectorParts(Math.floor(sector), chroma, middle)
  return [byte(red), byte(green), byte(blue)]
}

function sectorParts(sector: number, chroma: number, middle: number): Rgb {
  switch (sector) {
    case 0:
      return [chroma, middle, 0]
    case 1:
      return [middle, chroma, 0]
    case 2:
      return [0, chroma, middle]
    case 3:
      return [0, middle, chroma]
    case 4:
      return [middle, 0, chroma]
    default:
      return [chroma, 0, middle]
  }
}

/** Hue in degrees, saturation and lightness from 0 to 1. */
function toHsl(redByte: number, greenByte: number, blueByte: number) {
  const [red, green, blue] = [redByte / 255, greenByte / 255, blueByte / 255]
  const highest = Math.max(red, green, blue)
  const lowest = Math.min(red, green, blue)
  const lightness = (highest + lowest) / 2
  const chroma = highest - lowest
  if (chroma === 0) return { hue: 0, saturation: 0, lightness }

  const saturation = Math.min(1, chroma / (1 - Math.abs(2 * lightness - 1)))
  return { hue: hueSector(red, green, blue, highest, chroma) * 60, saturation, lightness }
}

function hueSector(red: number, green: number, blue: number, highest: number, chroma: number) {
  if (highest === red) return ((green - blue) / chroma + 6) % 6
  if (highest === green) return (blue - red) / chroma + 2
  return (red - green) / chroma + 4
}
