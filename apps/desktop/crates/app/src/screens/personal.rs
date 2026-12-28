//! The settings that belong to the person at this PC, whoever runs the server.

use crate::{
    controls::{ChoiceBar, button, setting, setting_value},
    preferences::Preferences,
    state::Session,
    theme::{Palette, ThemeChoice},
};
use gpui_kit::{App, ClickEvent, Div, Entity, Window, div, prelude::*, px};
use lms_api::APP_VERSION;

const CHOICE_WIDTH: f32 = 280.0;

pub fn theme_row(preferences: &Entity<Preferences>, palette: Palette, cx: &App) -> Div {
    let current = preferences.read(cx).get().theme;
    let mut choices = ThemeChoice::ALL.into_iter();
    let chosen = choices.position(|choice| choice == current).unwrap_or(0);
    let preferences = preferences.clone();
    let choose = move |index: usize, _: &mut Window, cx: &mut App| {
        preferences.update(cx, |preferences, cx| {
            preferences.change(|r| r.theme = ThemeChoice::ALL[index], cx);
        });
    };
    let names = ThemeChoice::ALL.map(ThemeChoice::label);
    let bar = ChoiceBar::new("theme", names, chosen, palette, choose);
    let control = div().w(px(CHOICE_WIDTH)).child(bar);
    setting("Theme", "On this PC only", palette, control)
}

pub fn password_row(
    palette: Palette,
    change: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let control = button("Change password", palette, change);
    setting("Password", "", palette, control)
}

pub fn version_row(palette: Palette) -> Div {
    setting(
        "App version",
        "",
        palette,
        setting_value(APP_VERSION, palette),
    )
}

pub fn sign_out_row(session: &Entity<Session>, palette: Palette, cx: &App) -> Div {
    let account = session.read(cx).account();
    let name = account.map(|account| account.me.name.clone());
    let session = session.clone();
    let sign_out = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        session.update(cx, |session, cx| session.sign_out(cx));
    };
    let control = button("Sign out", palette, sign_out);
    setting("Signed in", name.unwrap_or_default(), palette, control)
}
