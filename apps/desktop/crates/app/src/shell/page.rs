use crate::{
    screens::{AlbumScreen, FilmScreen, NamingScreen, ShowScreen},
    theme::Palette,
};
use gpui_kit::{AnyElement, App, Entity, IntoElement, SharedString, Window};

/// A page opened from the library.
#[derive(Clone)]
pub enum Page {
    Film(Entity<FilmScreen>),
    Show(Entity<ShowScreen>),
    Album(Entity<AlbumScreen>),
    Naming(Entity<NamingScreen>),
}

impl Page {
    pub fn name(&self, cx: &App) -> SharedString {
        match self {
            Self::Film(film) => film.read(cx).name(),
            Self::Show(show) => show.read(cx).name(),
            Self::Album(album) => album.read(cx).name(),
            Self::Naming(_) => "Files",
        }
        .to_owned()
        .into()
    }

    pub fn palette(&self, cx: &App) -> Palette {
        match self {
            Self::Film(film) => film.read(cx).palette(cx),
            Self::Show(show) => show.read(cx).palette(cx),
            Self::Album(album) => album.read(cx).palette(cx),
            Self::Naming(_) => Palette::of(cx),
        }
    }

    pub fn backdrop(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        match self {
            Self::Film(film) => film.update(cx, |film, cx| film.backdrop(window, cx)),
            Self::Show(show) => show.update(cx, |show, cx| show.backdrop(window, cx)),
            Self::Album(_) | Self::Naming(_) => None,
        }
    }

    pub fn view(&self) -> AnyElement {
        match self {
            Self::Film(film) => film.clone().into_any_element(),
            Self::Show(show) => show.clone().into_any_element(),
            Self::Album(album) => album.clone().into_any_element(),
            Self::Naming(naming) => naming.clone().into_any_element(),
        }
    }
}
