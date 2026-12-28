use super::{
    picture_files::PictureFiles,
    session::{Session, SessionEvent},
};
use gpui_kit::{AppContext, Context, Entity, RenderImage, Subscription, Task};
use image::{DynamicImage, Frame, ImageReader, Limits, RgbaImage, imageops::FilterType};
use lms_api::{Client, Error};
use lms_library::ArtworkColour;
use std::{
    collections::{HashMap, HashSet},
    io::Cursor,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

const MOST_LOADS: usize = 6;
const LARGEST_MEMORY: usize = 160 * 1024 * 1024;
/// Sizes are rounded up to this, so resizing the window doesn't load everything anew each time.
const SIZE_STEP: u32 = 16;
const LARGEST_SIDE: u32 = 10_000;
/// Copies on disk are counted again after this many new ones.
const WRITES_BETWEEN_TRIMS: usize = 500;
const FADE: Duration = Duration::from_millis(150);

/// A size on the screen, in the screen's own pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PictureSize {
    width: u32,
    height: u32,
    /// The whole picture inside this size, instead of cropped to fill it.
    is_whole: bool,
}

impl PictureSize {
    pub fn new(width: f32, height: f32, scale: f32) -> Self {
        let wide = (width * scale).ceil().max(1.0) as u32;
        let rounded = wide.next_multiple_of(SIZE_STEP);
        let height = (height / width * rounded as f32).round().max(1.0) as u32;
        Self {
            width: rounded,
            height,
            is_whole: false,
        }
    }

    pub fn whole(self, is_whole: bool) -> Self {
        Self { is_whole, ..self }
    }

    fn covers(self, other: Self) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

/// A picture ready to draw.
#[derive(Clone)]
pub struct Picture {
    pub image: Arc<RenderImage>,
    ready_at: Instant,
}

impl Picture {
    /// How much of it shows, while it fades in.
    pub fn opacity(&self) -> f32 {
        (self.ready_at.elapsed().as_secs_f32() / FADE.as_secs_f32()).min(1.0)
    }
}

struct Kept {
    picture: Picture,
    size: PictureSize,
    bytes: usize,
    last_used: u64,
}

type Wanted = (Arc<str>, PictureSize);

/// Owns every picture: downloads, shrinking, and the copies in memory and on disk. Views ask
/// for what they show while they are drawn. What isn't asked for in the newest frame any more
/// is not loaded.
pub struct Pictures {
    session: Entity<Session>,
    client: Option<Client>,
    files: PictureFiles,
    kept: HashMap<Arc<str>, Vec<Kept>>,
    bytes: usize,
    colours: HashMap<Arc<str>, ArtworkColour>,
    /// Pictures the server doesn't have or that can't be read.
    missing: HashSet<Arc<str>>,
    frame: u64,
    wanted: Vec<Wanted>,
    wanted_later: Vec<Wanted>,
    loading: HashMap<Wanted, Task<()>>,
    writes: usize,
    trimming: Option<Task<()>>,
    _session: Subscription,
}

struct Loaded {
    image: Arc<RenderImage>,
    bytes: usize,
    colour: ArtworkColour,
    was_written: bool,
}

impl Pictures {
    pub fn new(folder: PathBuf, session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let on_session = cx.subscribe(&session, |this, session, event, cx| match event {
            SessionEvent::SignedIn => {
                this.client = session
                    .read(cx)
                    .account()
                    .map(|account| account.client.clone());
            }
            SessionEvent::SignedOut => this.clear(cx),
            SessionEvent::Returned => cx.notify(),
        });
        let mut pictures = Self {
            session,
            client: None,
            files: PictureFiles::new(folder),
            kept: HashMap::new(),
            bytes: 0,
            colours: HashMap::new(),
            missing: HashSet::new(),
            frame: 0,
            wanted: Vec::new(),
            wanted_later: Vec::new(),
            loading: HashMap::new(),
            writes: 0,
            trimming: None,
            _session: on_session,
        };
        pictures.trim_files(cx);
        pictures
    }

    /// Starts a new round of asking. Called once for every frame, before the views.
    pub fn begin_frame(&mut self, cx: &mut Context<Self>) {
        self.frame += 1;
        self.wanted.clear();
        self.wanted_later.clear();
        // Runs once the frame is drawn and everything it shows has been asked for.
        let this = cx.entity();
        cx.defer(move |cx| this.update(cx, |this, cx| this.load_wanted(cx)));
    }

    /// The picture at `address`, loading it if it isn't there. Until the right size is ready
    /// another size of the same picture stands in.
    pub fn get(&mut self, address: &str, size: PictureSize) -> Option<Picture> {
        let frame = self.frame;
        let sizes = self.kept.get_mut(address);
        let best = sizes.and_then(|sizes| {
            let fits = sizes.iter().position(|kept| kept.size == size);
            let best = fits.or_else(|| {
                let larger = |kept: &&Kept| kept.size.covers(size);
                let largest = sizes.iter().map(|kept| kept.size.width).max()?;
                let width = sizes
                    .iter()
                    .filter(larger)
                    .map(|kept| kept.size.width)
                    .min();
                sizes
                    .iter()
                    .position(|kept| kept.size.width == width.unwrap_or(largest))
            })?;
            let kept = &mut sizes[best];
            kept.last_used = frame;
            Some((kept.picture.clone(), kept.size == size))
        });

        if !best.as_ref().is_some_and(|(_, is_exact)| *is_exact) {
            self.wanted.push((address.into(), size));
        }
        best.map(|(picture, _)| picture)
    }

    /// Asks for a picture that will probably be shown soon.
    pub fn prepare(&mut self, address: &str, size: PictureSize) {
        let is_kept = self
            .kept
            .get(address)
            .is_some_and(|sizes| sizes.iter().any(|kept| kept.size == size));
        if !is_kept {
            self.wanted_later.push((address.into(), size));
        }
    }

    pub fn is_missing(&self, address: &str) -> bool {
        self.missing.contains(address)
    }

    /// The colour of an artwork, known once any size of it was loaded.
    pub fn colour(&self, address: &str) -> Option<ArtworkColour> {
        self.colours.get(address).copied()
    }

    fn load_wanted(&mut self, cx: &mut Context<Self>) {
        let Some(client) = self
            .client
            .clone()
            .filter(|_| !self.session.read(cx).is_away())
        else {
            return;
        };
        let wanted = std::mem::take(&mut self.wanted);
        let later = std::mem::take(&mut self.wanted_later);
        for wanted in wanted.into_iter().chain(later) {
            if self.loading.len() >= MOST_LOADS {
                return;
            }
            if self.loading.contains_key(&wanted) || self.missing.contains(&wanted.0) {
                continue;
            }
            self.load(client.clone(), wanted, cx);
        }
    }

    fn load(&mut self, client: Client, wanted: Wanted, cx: &mut Context<Self>) {
        let files = self.files.clone();
        let (address, size) = wanted.clone();
        let work = cx.background_spawn(async move { load(&client, &files, &address, size) });
        let key = wanted.clone();
        let task = cx.spawn(async move |this, cx| {
            let loaded = work.await;
            this.update(cx, |this, cx| {
                this.loading.remove(&wanted);
                this.take(wanted, loaded, cx);
                // Drawing again asks for whatever is still missing.
                cx.notify();
            })
            .ok();
        });
        self.loading.insert(key, task);
    }

    fn take(&mut self, wanted: Wanted, loaded: Result<Loaded, Error>, cx: &mut Context<Self>) {
        let (address, size) = wanted;
        let loaded = match loaded {
            Ok(loaded) => loaded,
            // The session waits for the server; the picture is asked for again after that.
            Err(error @ (Error::Unreachable | Error::SignedOut)) => {
                self.session
                    .update(cx, |session, cx| session.report(&error, cx));
                return;
            }
            Err(_) => {
                self.missing.insert(address);
                return;
            }
        };
        self.colours.insert(address.clone(), loaded.colour);
        self.count_write(loaded.was_written, cx);

        let is_replacement = self.kept.contains_key(&address);
        let now = Instant::now();
        // Another size of the same picture takes its place without fading.
        let ready_at = if is_replacement {
            now.checked_sub(FADE).unwrap_or(now)
        } else {
            now
        };
        self.bytes += loaded.bytes;
        self.kept.entry(address).or_default().push(Kept {
            picture: Picture {
                image: loaded.image,
                ready_at,
            },
            size,
            bytes: loaded.bytes,
            last_used: self.frame,
        });
        self.make_room(cx);
    }

    fn make_room(&mut self, cx: &mut Context<Self>) {
        if self.bytes <= LARGEST_MEMORY {
            return;
        }
        let mut ages: Vec<_> = self
            .kept
            .iter()
            .flat_map(|(address, sizes)| {
                sizes
                    .iter()
                    .map(|kept| (kept.last_used, address.clone(), kept.size))
            })
            // What is on screen stays, whatever it takes.
            .filter(|(last_used, ..)| *last_used < self.frame)
            .collect();
        ages.sort_by_key(|(last_used, ..)| *last_used);

        for (_, address, size) in ages {
            if self.bytes <= LARGEST_MEMORY {
                return;
            }
            self.drop_kept(&address, size, cx);
        }
    }

    fn drop_kept(&mut self, address: &str, size: PictureSize, cx: &mut Context<Self>) {
        let Some(sizes) = self.kept.get_mut(address) else {
            return;
        };
        if let Some(index) = sizes.iter().position(|kept| kept.size == size) {
            let kept = sizes.swap_remove(index);
            self.bytes -= kept.bytes;
            cx.drop_image(kept.picture.image, None);
        }
        if sizes.is_empty() {
            self.kept.remove(address);
        }
    }

    fn count_write(&mut self, was_written: bool, cx: &mut Context<Self>) {
        self.writes += usize::from(was_written);
        if self.writes >= WRITES_BETWEEN_TRIMS {
            self.writes = 0;
            self.trim_files(cx);
        }
    }

    fn trim_files(&mut self, cx: &mut Context<Self>) {
        let files = self.files.clone();
        self.trimming = Some(cx.background_spawn(async move {
            if let Err(error) = files.trim() {
                eprintln!("Could not tidy the copies of pictures: {error}");
            }
        }));
    }

    /// Leaves nothing of the person who signed out.
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.client = None;
        self.loading.clear();
        self.wanted.clear();
        self.wanted_later.clear();
        self.missing.clear();
        self.colours.clear();
        self.bytes = 0;
        for kept in self.kept.drain().flat_map(|(_, sizes)| sizes) {
            cx.drop_image(kept.picture.image, None);
        }
        let files = self.files.clone();
        self.trimming = Some(cx.background_spawn(async move {
            if let Err(error) = files.clear() {
                eprintln!("Could not remove the copies of pictures: {error}");
            }
        }));
    }
}

/// Reads a picture from disk or the server and shrinks it to `size`.
fn load(
    client: &Client,
    files: &PictureFiles,
    address: &str,
    size: PictureSize,
) -> Result<Loaded, Error> {
    if let Some(copy) = files.read(address) {
        match shrink(&copy, size) {
            Some((image, colour)) => return Ok(loaded(image, colour, false)),
            None => files.forget(address),
        }
    }

    let bytes = client.picture(address)?;
    let (image, colour) = shrink(&bytes, size).ok_or(Error::Unreadable)?;
    // Without a copy it is downloaded again next time, nothing worse.
    let was_written = files.write(address, &bytes).is_ok();
    Ok(loaded(image, colour, was_written))
}

fn loaded(image: RgbaImage, colour: ArtworkColour, was_written: bool) -> Loaded {
    let bytes = image.len();
    let image = Arc::new(RenderImage::new(vec![Frame::new(image)]));
    Loaded {
        image,
        bytes,
        colour,
        was_written,
    }
}

/// The picture shrunk to `size`, in the order of colours GPUI draws, and the
/// colour of the whole. `None` when it can't be read.
fn shrink(bytes: &[u8], size: PictureSize) -> Option<(RgbaImage, ArtworkColour)> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(LARGEST_SIDE);
    limits.max_image_height = Some(LARGEST_SIDE);
    reader.limits(limits);
    let picture = reader.decode().ok()?;

    let small = if size.is_whole {
        shrink_whole(&picture, size)
    } else {
        shrink_to_fill(&picture, size)
    };
    let mut small = small.into_rgba8();
    for pixel in small.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let colour = ArtworkColour::from_bgra(&small);
    Some((small, colour))
}

// Drawing a small picture larger is the screen's work; it costs no memory there.

fn shrink_whole(picture: &DynamicImage, size: PictureSize) -> DynamicImage {
    let width = size.width.min(picture.width());
    let height = size.height.min(picture.height());
    picture.resize(width, height, FilterType::CatmullRom)
}

fn shrink_to_fill(picture: &DynamicImage, size: PictureSize) -> DynamicImage {
    let grow = f64::from(size.width) / f64::from(picture.width());
    let grow = grow
        .max(f64::from(size.height) / f64::from(picture.height()))
        .max(1.0);
    let width = (f64::from(size.width) / grow).round().max(1.0) as u32;
    let height = (f64::from(size.height) / grow).round().max(1.0) as u32;
    picture.resize_to_fill(width, height, FilterType::CatmullRom)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgba};

    fn png(width: u32, height: u32) -> Vec<u8> {
        let mut bytes = Cursor::new(Vec::new());
        let red = RgbaImage::from_pixel(width, height, Rgba([200, 10, 20, 255]));
        red.write_to(&mut bytes, ImageFormat::Png).unwrap();
        bytes.into_inner()
    }

    fn pixels(width: u32, height: u32) -> PictureSize {
        PictureSize {
            width,
            height,
            is_whole: false,
        }
    }

    #[test]
    fn rounds_sizes_up_and_keeps_the_shape() {
        let size = PictureSize::new(170.4, 255.6, 1.25);
        assert_eq!(size, pixels(224, 336));
    }

    #[test]
    fn shrinks_and_reorders_colours() {
        let size = pixels(32, 48);
        let (small, _) = shrink(&png(400, 500), size).unwrap();
        assert_eq!(small.dimensions(), (32, 48));
        assert_eq!(small.get_pixel(5, 5).0, [20, 10, 200, 255]);
    }

    #[test]
    fn keeps_all_of_a_whole_picture() {
        let size = pixels(96, 54).whole(true);
        let (small, _) = shrink(&png(270, 480), size).unwrap();
        assert_eq!(small.dimensions(), (30, 54));
        let (small, _) = shrink(&png(40, 20), size).unwrap();
        assert_eq!(small.dimensions(), (40, 20));
    }

    #[test]
    fn never_grows_a_picture() {
        let size = pixels(320, 480);
        let (small, _) = shrink(&png(80, 200), size).unwrap();
        assert_eq!(small.dimensions(), (80, 120));
    }

    #[test]
    fn refuses_what_is_no_picture() {
        assert!(shrink(b"<html>", pixels(8, 8)).is_none());
        assert!(shrink(&png(10_001, 1), pixels(8, 8)).is_none());
    }
}
