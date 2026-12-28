//! One file for each screen. They show what the owners in `state` know and pass on clicks.

mod account;
mod album;
mod browse;
mod film;
mod hero;
mod page_frame;
mod show;
mod sign_in;

use gpui_kit::{App, ClickEvent, Context, Div, EventEmitter, ParentElement, Window, div};
use lms_api::Error;
use lms_library::Shelf;

pub use account::AccountScreen;
pub use album::AlbumScreen;
pub use browse::{Browse, Sources};
pub use film::FilmScreen;
pub use show::ShowScreen;
pub use sign_in::SignInScreen;

/// What a screen asks of the window it is in.
#[derive(Clone, Debug, PartialEq)]
pub enum ScreenEvent {
    /// Everything the page needs to be shown is there.
    Ready,
    Open {
        shelf: Shelf,
        id: String,
    },
    Play(PlayRequest),
    Back,
}

/// Something to be started in one of the players.
#[derive(Clone, Debug, PartialEq)]
pub enum PlayRequest {
    Film {
        play_id: String,
        file_id: Option<String>,
    },
    Episode {
        play_id: String,
    },
    Album {
        id: String,
        track_id: Option<String>,
    },
}

/// A click that passes `event` on to the window.
fn ask<T: EventEmitter<ScreenEvent>>(
    event: ScreenEvent,
    cx: &Context<T>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<T> {
    let screen = cx.weak_entity();
    move |_, _, cx| {
        // A screen that is gone has nothing left to ask for.
        screen.update(cx, |_, cx| cx.emit(event.clone())).ok();
    }
}

/// Why a page has no details. The window itself already says when the server is away.
fn problem(error: &Error) -> Option<Div> {
    (!error.is_connection()).then(|| div().child(error.to_string()))
}
