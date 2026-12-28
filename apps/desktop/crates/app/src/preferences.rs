use crate::theme::ThemeChoice;
use gpui_kit::{App, AppContext, Context, Task};
use lms_library::{Shelf, Sort};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

const FILE_NAME: &str = "preferences.json";
/// Dragging a slider or the window writes once, not on every step.
const WRITE_DELAY: Duration = Duration::from_millis(400);

/// What the app remembers on this PC. Never the sign-in, which Windows keeps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Remembered {
    pub address: Option<String>,
    pub name: Option<String>,
    pub theme: ThemeChoice,
    pub window: Option<WindowPlace>,
    /// Closing the window also stops the server of this PC, instead of leaving it in the tray.
    pub stops_server_on_close: bool,
    films: ShelfView,
    shows: ShelfView,
    videos: ShelfView,
    music: ShelfView,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximised: bool,
}

/// How one part of the library is shown.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ShelfView {
    sort: Option<String>,
    size: Option<usize>,
    pub list: bool,
}

impl ShelfView {
    pub fn sort(&self) -> Sort {
        self.sort
            .as_deref()
            .and_then(Sort::from_key)
            .unwrap_or_default()
    }

    pub fn set_sort(&mut self, sort: Sort) {
        self.sort = Some(sort.key().to_owned());
    }

    /// The poster size as a step from 0 to `steps - 1`.
    pub fn size_step(&self, steps: usize, default: usize) -> usize {
        self.size.unwrap_or(default).min(steps - 1)
    }

    pub fn set_size_step(&mut self, step: usize) {
        self.size = Some(step);
    }
}

impl Remembered {
    pub fn shelf(&self, shelf: Shelf) -> &ShelfView {
        match shelf {
            Shelf::Films => &self.films,
            Shelf::Shows => &self.shows,
            Shelf::Videos => &self.videos,
            Shelf::Music => &self.music,
        }
    }

    fn shelf_mut(&mut self, shelf: Shelf) -> &mut ShelfView {
        match shelf {
            Shelf::Films => &mut self.films,
            Shelf::Shows => &mut self.shows,
            Shelf::Videos => &mut self.videos,
            Shelf::Music => &mut self.music,
        }
    }

    /// Damaged or missing files count as nothing remembered.
    fn read(file: &Path) -> Self {
        fs::read(file)
            .ok()
            .and_then(|text| serde_json::from_slice(&text).ok())
            .unwrap_or_default()
    }

    /// Replaces the file in one step, so a crash never leaves half of it.
    fn write(&self, file: &Path) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = file.with_extension("new");
        fs::write(&new, serde_json::to_vec_pretty(self)?)?;
        fs::rename(new, file)
    }
}

/// Owns what is remembered and writes changes a moment after the last one.
pub struct Preferences {
    file: PathBuf,
    remembered: Remembered,
    writing: Option<Task<()>>,
}

impl Preferences {
    pub fn open(folder: &Path) -> Self {
        let file = folder.join(FILE_NAME);
        Self {
            remembered: Remembered::read(&file),
            file,
            writing: None,
        }
    }

    pub fn get(&self) -> &Remembered {
        &self.remembered
    }

    pub fn change(&mut self, change: impl FnOnce(&mut Remembered), cx: &mut Context<Self>) {
        let mut changed = self.remembered.clone();
        change(&mut changed);
        if changed == self.remembered {
            return;
        }
        self.remembered = changed;
        self.writing = Some(self.write_later(cx));
        cx.notify();
    }

    pub fn change_shelf(
        &mut self,
        shelf: Shelf,
        change: impl FnOnce(&mut ShelfView),
        cx: &mut Context<Self>,
    ) {
        self.change(|remembered| change(remembered.shelf_mut(shelf)), cx);
    }

    /// Writes at once if something is still waiting to be written.
    pub fn finish(&mut self) {
        if self.writing.take().is_some() {
            report_write(self.remembered.write(&self.file));
        }
    }

    fn write_later(&self, cx: &mut Context<Self>) -> Task<()> {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(WRITE_DELAY).await;
            let Ok(write) = this.update(cx, |this, cx: &mut Context<Self>| this.write_now(cx))
            else {
                return;
            };
            write.await;
            // The window may be gone by now, and with it the need to know.
            this.update(cx, |this, _| this.writing = None).ok();
        })
    }

    fn write_now(&self, cx: &App) -> Task<()> {
        let (remembered, file) = (self.remembered.clone(), self.file.clone());
        cx.background_spawn(async move { report_write(remembered.write(&file)) })
    }
}

/// Losing a preference is no reason to interrupt anyone.
fn report_write(result: io::Result<()>) {
    if let Err(error) = result {
        eprintln!("Could not save the preferences: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_wrote() {
        let folder = std::env::temp_dir().join(format!("lms-preferences-{}", std::process::id()));
        let file = folder.join(FILE_NAME);
        let mut remembered = Remembered {
            name: Some("Mira".into()),
            ..Default::default()
        };
        remembered.shelf_mut(Shelf::Music).set_sort(Sort::Year);
        remembered.shelf_mut(Shelf::Music).set_size_step(9);

        remembered.write(&file).unwrap();
        let read = Remembered::read(&file);
        assert_eq!(read, remembered);
        assert_eq!(read.shelf(Shelf::Music).sort(), Sort::Year);
        assert_eq!(read.shelf(Shelf::Music).size_step(5, 2), 4);

        fs::write(&file, "{ damaged").unwrap();
        assert_eq!(Remembered::read(&file), Remembered::default());
        fs::remove_dir_all(folder).unwrap();
    }
}
