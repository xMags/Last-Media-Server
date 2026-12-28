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
use lms_host::{HOST_ARGUMENT, LocalServer, PROFILE_ARGUMENT, window_title};
use preferences::Preferences;
use shell::Shell;
use std::path::PathBuf;

const FOLDER_NAME: &str = "Last Media Server";

fn main() -> Result<()> {
    let start = Start::from_arguments()?;
    if start.is_host {
        return start.local_server().host();
    }
    gpui_kit::application()
        .with_assets(icons::IconFiles)
        .run(move |cx| open(start, cx));
    Ok(())
}

/// Where the app keeps its files. A profile keeps apart from the usual ones, for trying things.
struct Start {
    folder: PathBuf,
    profile: Option<String>,
    /// Runs the server of this PC in the background instead of opening the window.
    is_host: bool,
}

impl Start {
    /// `--profile NAME` is for people, `--host` only for the app itself.
    fn from_arguments() -> Result<Self> {
        let mut arguments = std::env::args().skip(1);
        let mut profile = None;
        let mut is_host = false;
        while let Some(argument) = arguments.next() {
            is_host |= argument == HOST_ARGUMENT;
            if argument == PROFILE_ARGUMENT {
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
        Ok(Self {
            folder,
            profile,
            is_host,
        })
    }

    fn local_server(&self) -> LocalServer {
        LocalServer::new(&self.folder, self.profile.as_deref())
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

    let local_server = start.local_server();
    let Start {
        folder, profile, ..
    } = start;
    let preferences = cx.new(|_| Preferences::open(&folder));
    let place = preferences.read(cx).get().window;
    let last_changes = preferences.clone();
    cx.on_window_closed(move |cx, _| {
        last_changes.update(cx, |preferences, _| preferences.finish());
        cx.quit();
    })
    .detach();

    let options = window::options(window_title(profile.as_deref()), place, cx);
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        #[cfg(windows)]
        if let Err(error) = window::fix_caption_buttons(window) {
            // The buttons still work; only the snap menu may miss a quick move.
            eprintln!("Could not take over the caption buttons: {error}");
        }
        let profile = profile.as_deref();
        cx.new(|cx| Shell::new(preferences, local_server, &folder, profile, window, cx))
    });
    opened.detach_and_log_err(cx);
}
