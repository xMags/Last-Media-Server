//! One file for each screen. They show what the owners in `state` know and pass on clicks.

mod account;
mod album;
mod browse;
mod episode_list;
mod file_details;
mod film;
mod hero;
mod naming;
mod page_frame;
mod personal;
mod server;
mod show;
mod sign_in;

use crate::{
    controls::{heading, said},
    players::PlayRequest,
    theme::TypeScale,
};
use gpui_kit::{
    App, ClickEvent, Context, Div, EventEmitter, ParentElement, SharedString, Styled, Window, div,
    px,
};
use lms_api::Error;
use lms_library::Shelf;

pub use account::AccountScreen;
pub use album::AlbumScreen;
pub use browse::{Browse, Sources};
pub use film::FilmScreen;
pub use naming::{NamingRequest, NamingScreen};
pub use server::ServerScreen;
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
    Name(NamingRequest),
    /// Opens the libraries with the dialog for a new one.
    AddFolder,
    Play(PlayRequest),
    /// Shows a message for a moment.
    Say(SharedString),
    /// What the page is about is no longer something it can show.
    Gone,
    Back,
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
    (!error.is_connection()).then(|| div().child(said(error.to_string())))
}

/// The name of a part of a page, with the room above and below it.
fn section_heading(name: impl Into<SharedString>) -> Div {
    div()
        .pt(px(36.))
        .pb(px(14.))
        .child(heading(name, 2).py(px(5.)).text_heading())
}
