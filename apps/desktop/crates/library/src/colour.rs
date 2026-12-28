/// Pixels looked at per picture. More doesn't change the colour that comes out.
const SAMPLES: usize = 4096;
const HUE_STEPS: usize = 24;
const HIGHEST_SATURATION: f32 = 0.30;
/// Below this share of coloured pixels a picture counts as black and white.
const FAINTEST_COLOUR: f32 = 0.02;
const NEUTRAL_SATURATION: f32 = 0.02;

const PAGE_LIGHTNESS: f32 = 0.092;
/// Yellow at the usual lightness looks olive.
const YELLOW_LIGHTNESS: f32 = 0.085;
const YELLOWS: std::ops::Range<f32> = 40.0..75.0;
const ALBUM_DARK_LIGHTNESS: f32 = 0.12;
const ALBUM_LIGHT_LIGHTNESS: f32 = 0.93;

/// A page's ground as 0xRRGGBB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageColour(pub u32);

/// The strongest hue of an artwork, from which a page takes its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArtworkColour {
    /// In degrees.
    hue: f32,
    saturation: f32,
}

impl ArtworkColour {
    /// Reads pixels of four bytes each, in the order blue, green, red, alpha.
    pub fn from_bgra(pixels: &[u8]) -> Self {
        let every = (pixels.len() / 4 / SAMPLES).max(1);
        let mut weights = [0.0f32; HUE_STEPS];
        let mut saturations = [0.0f32; HUE_STEPS];
        let mut seen = 0.0f32;

        for pixel in pixels.as_chunks::<4>().0.iter().step_by(every) {
            let (hue, saturation, lightness) = to_hsl(pixel[2], pixel[1], pixel[0]);
            seen += 1.0;
            // Colour hardly shows in very dark and very light places.
            let weight = saturation * (1.0 - (2.0 * lightness - 1.0).abs());
            let step = (hue / 360.0 * HUE_STEPS as f32) as usize % HUE_STEPS;
            weights[step] += weight;
            saturations[step] += weight * saturation;
        }

        let strongest = (0..HUE_STEPS).max_by(|&a, &b| weights[a].total_cmp(&weights[b]));
        let strongest = strongest.unwrap_or_default();
        let coloured: f32 = weights.iter().sum();
        if seen == 0.0 || coloured / seen < FAINTEST_COLOUR {
            return Self {
                hue: 45.0,
                saturation: NEUTRAL_SATURATION,
            };
        }

        // The share of the strongest hue calms the ground of a picture with many colours.
        let share = weights[strongest] / coloured;
        let saturation = saturations[strongest] / weights[strongest] * share.sqrt();
        Self {
            hue: (strongest as f32 + 0.5) * 360.0 / HUE_STEPS as f32,
            saturation: saturation.min(HIGHEST_SATURATION),
        }
    }

    /// The ground of a film or show page, dark in both themes.
    pub fn film_page(self) -> PageColour {
        let is_yellow = YELLOWS.contains(&self.hue) && self.saturation > NEUTRAL_SATURATION;
        self.at(if is_yellow {
            YELLOW_LIGHTNESS
        } else {
            PAGE_LIGHTNESS
        })
    }

    pub fn album_page(self, is_dark: bool) -> PageColour {
        self.at(if is_dark {
            ALBUM_DARK_LIGHTNESS
        } else {
            ALBUM_LIGHT_LIGHTNESS
        })
    }

    fn at(self, lightness: f32) -> PageColour {
        let chroma = (1.0 - (2.0 * lightness - 1.0).abs()) * self.saturation;
        let sector = self.hue / 60.0;
        let middle = chroma * (1.0 - (sector % 2.0 - 1.0).abs());
        let (red, green, blue) = match sector as u32 {
            0 => (chroma, middle, 0.0),
            1 => (middle, chroma, 0.0),
            2 => (0.0, chroma, middle),
            3 => (0.0, middle, chroma),
            4 => (middle, 0.0, chroma),
            _ => (chroma, 0.0, middle),
        };
        let base = lightness - chroma / 2.0;
        let byte = |part: f32| ((part + base) * 255.0).round() as u32;
        PageColour(byte(red) << 16 | byte(green) << 8 | byte(blue))
    }
}

/// Hue in degrees, saturation and lightness from 0 to 1.
fn to_hsl(red: u8, green: u8, blue: u8) -> (f32, f32, f32) {
    let [red, green, blue] = [red, green, blue].map(|part| f32::from(part) / 255.0);
    let highest = red.max(green).max(blue);
    let lowest = red.min(green).min(blue);
    let lightness = (highest + lowest) / 2.0;
    let chroma = highest - lowest;
    if chroma == 0.0 {
        return (0.0, 0.0, lightness);
    }

    let sector = if highest == red {
        ((green - blue) / chroma).rem_euclid(6.0)
    } else if highest == green {
        (blue - red) / chroma + 2.0
    } else {
        (red - green) / chroma + 4.0
    };
    let saturation = chroma / (1.0 - (2.0 * lightness - 1.0).abs());
    (sector * 60.0, saturation.min(1.0), lightness)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(parts: &[([u8; 3], usize)]) -> Vec<u8> {
        let mut pixels = Vec::new();
        for ([red, green, blue], count) in parts {
            pixels.extend([*blue, *green, *red, 255].repeat(*count));
        }
        pixels
    }

    fn parts(colour: PageColour) -> [u32; 3] {
        [colour.0 >> 16, colour.0 >> 8 & 0xff, colour.0 & 0xff]
    }

    #[test]
    fn takes_the_strongest_hue() {
        let blue = picture(&[
            ([20, 40, 160], 700),
            ([150, 60, 40], 200),
            ([90, 90, 90], 600),
        ]);
        let [red, green, blue] = parts(ArtworkColour::from_bgra(&blue).film_page());
        assert!(blue > red && blue > green, "{red} {green} {blue}");
        assert!(blue < 40, "too light: {blue}");
    }

    #[test]
    fn stays_neutral_for_black_and_white() {
        let grey = picture(&[([30, 30, 30], 500), ([200, 199, 198], 500)]);
        for colour in [
            ArtworkColour::from_bgra(&grey).film_page(),
            ArtworkColour::from_bgra(&[]).film_page(),
        ] {
            let [red, green, blue] = parts(colour);
            assert!(red.abs_diff(blue) <= 1 && red.abs_diff(green) <= 1);
        }
    }

    #[test]
    fn keeps_white_text_readable_on_every_page() {
        for hue in 0..36 {
            let colour = ArtworkColour {
                hue: hue as f32 * 10.0,
                saturation: 0.30,
            };
            let brightest = |colour| parts(colour).into_iter().max().unwrap();
            assert!(brightest(colour.film_page()) <= 31);
            assert!(brightest(colour.album_page(true)) <= 40);
            assert!(parts(colour.album_page(false)).into_iter().min().unwrap() >= 230);
        }
    }
}
