//! The Last Media Server desktop app.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod controls;
mod fonts;
mod icons;
mod players;
mod preferences;
mod screens;
mod shell;
mod start;
mod state;
mod theme;
mod window;

use anyhow::Result;
use gpui_kit::{App, AppContext, TaskExt, TextRenderingMode, base::apply_system_reduce_motion};
use lms_host::window_title;
use lms_updates::answer_setup;
use preferences::Preferences;
use shell::Shell;
use start::Start;
use std::process::ExitCode;

fn main() -> Result<ExitCode> {
    let launch = answer_setup(start::before_update, start::before_uninstall);
    start::leave_program_folder();
    let start = Start::new(launch)?;
    if let Some(ended) = start.lets_server_in() {
        return Ok(ended);
    }
    if start.installs_update() {
        return Ok(ExitCode::SUCCESS);
    }
    if start.is_host {
        start.local_server().host()?;
        return Ok(ExitCode::SUCCESS);
    }
    start.serve();
    gpui_kit::application()
        .with_assets(icons::IconFiles)
        .run(move |cx| open(start, cx));
    Ok(ExitCode::SUCCESS)
}

fn open(start: Start, cx: &mut App) {
    gpui_kit::init(cx);
    shell::bind_keys(cx);
    apply_system_reduce_motion(cx);
    // Colour fringes stand out on the coloured pages, and greyscale is as sharp here.
    cx.set_text_rendering_mode(TextRenderingMode::Grayscale);
    if let Err(error) = fonts::add_fonts(cx) {
        // Those texts are then shown in a font of Windows.
        eprintln!("Could not load the app's own fonts: {error}");
    }

    let preferences = cx.new(|_| Preferences::open(&start.folder));
    let place = preferences.read(cx).get().window;
    let (last_changes, local_server) = (preferences.clone(), start.local_server());
    cx.on_window_closed(move |cx, _| {
        last_changes.update(cx, |preferences, _| preferences.finish());
        if last_changes.read(cx).get().stops_server_on_close {
            local_server.stop();
        }
        cx.quit();
    })
    .detach();

    let options = window::options(window_title(start.profile.as_deref()), place, cx);
    let opened = gpui_kit::open_window(options, cx, move |window, cx| {
        #[cfg(windows)]
        if let Err(error) = window::fix_caption_buttons(window) {
            // The buttons still work; only the snap menu may miss a quick move.
            eprintln!("Could not take over the caption buttons: {error}");
        }
        cx.new(|cx| Shell::new(preferences, &start, window, cx))
    });
    opened.detach_and_log_err(cx);
}
