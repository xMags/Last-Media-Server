import { describe, expect, it } from 'vitest'
import { type Rgb, albumPage, artworkColour, filmPage } from '../src/library/colour'

/** Pixels in parts, each a colour and how often it appears. */
function picture(...parts: Array<[Rgb, number]>): number[] {
  return parts.flatMap(([colour, times]) => Array.from({ length: times }, () => [...colour, 255]).flat())
}

describe('artwork colour', () => {
  it('takes the strongest hue', () => {
    const pixels = picture([[20, 40, 160], 700], [[150, 60, 40], 200], [[90, 90, 90], 600])
    const [red, green, blue] = filmPage(artworkColour(pixels))
    expect(blue).toBeGreaterThan(Math.max(red, green))
    expect(blue).toBeLessThan(40)
  })

  it('stays neutral for black and white', () => {
    const grey = picture([[30, 30, 30], 500], [[200, 199, 198], 500])
    for (const pixels of [grey, []]) {
      const [red, green, blue] = filmPage(artworkColour(pixels))
      expect(Math.abs(red - blue)).toBeLessThanOrEqual(1)
      expect(Math.abs(red - green)).toBeLessThanOrEqual(1)
    }
  })

  it('keeps white text readable on every page', () => {
    for (let hue = 0; hue < 360; hue += 10) {
      const colour = { hue, saturation: 0.3 }
      expect(Math.max(...filmPage(colour))).toBeLessThanOrEqual(31)
      expect(Math.max(...albumPage(colour, true))).toBeLessThanOrEqual(40)
      expect(Math.min(...albumPage(colour, false))).toBeGreaterThanOrEqual(230)
    }
  })
})
