//! The Last Media Server desktop app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod controls;
mod icons;
mod players;
mod preferences;
mod screens;
mod shell;
mod state;
mod theme;
mod window;

use anyhow::{Context as _, Result};
use gpui_kit::{App, AppContext, TaskExt, TextRenderingMode, base::apply_system_reduce_motion};
use preferences::Preferences;
use shell::Shell;
use std::path::PathBuf;

const FOLDER_NAME: &str = "Last Media Server";

fn main() -> Result<()> {
    let start = Start::from_arguments()?;
    gpui_kit::application()
        .with_assets(icons::IconFiles)
        .run(move |cx| open(start, cx));
    Ok(())
}

/// Where the app keeps its files. A profile keeps apart from the usual ones, for trying things.
struct Start {
    folder: PathBuf,
    profile: Option<String>,
}

impl Start {
    /// `--profile NAME` is the only argument.
    fn from_arguments() -> Result<Self> {
        let mut arguments = std::env::args().skip(1);
        let mut profile = None;
        while let Some(argument) = arguments.next() {
            if argument == "--profile" {
                profile = arguments.next().filter(|name| is_plain(name));
                profile
                    .as_ref()
                    .context("--profile needs a name of letters and numbers")?;
            }
        }
        let local = std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is not set")?;
        let mut folder = PathBuf::from(local).join(FOLDER_NAME);
        if let Some(profile) = &profile {
            folder = folder.join("profiles").join(profile);
        }
        Ok(Self { folder, profile })
    }
}

fn is_plain(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|letter| letter.is_ascii_alphanumeric())
}

fn open(start: Start, cx: &mut App) {
    gpui_kit::init(cx);
    shell::bind_keys(cx);
    apply_system_reduce_motion(cx);
    // Colour fringes stand out on the coloured pages, and greyscale is as sharp here.
    cx.set_text_rendering_mode(TextRenderingMode::Grayscale);

    let Start { folder, profile } = start;
    let preferences = cx.new(|_| Preferences::open(&folder));
    let place = preferences.read(cx).get().window;
    let last_changes = preferences.clone();
    cx.on_window_closed(move |cx, _| {
        last_changes.update(cx, |preferences, _| preferences.finish());
        cx.quit();
    })
    .detach();

    let options = window::options(place, cx);
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        #[cfg(windows)]
        if let Err(error) = window::fix_caption_buttons(window) {
            // The buttons still work; only the snap menu may miss a quick move.
            eprintln!("Could not take over the caption buttons: {error}");
        }
        cx.new(|cx| Shell::new(preferences, &folder, profile.as_deref(), window, cx))
    });
    opened.detach_and_log_err(cx);
}
