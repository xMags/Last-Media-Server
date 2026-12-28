//! The settings that belong to the person at this PC, whoever runs the server.

use crate::{
    controls::{CONTROL_WIDTH, ChoiceBar, button, setting, setting_value},
    icons::Icon,
    preferences::Preferences,
    state::{Session, UpdateStep, Updates},
    theme::{Palette, ThemeChoice},
};
use gpui_kit::{App, ClickEvent, Div, Entity, Stateful, Window, div, prelude::*, px};
use lms_api::APP_VERSION;

pub fn theme_row(preferences: &Entity<Preferences>, palette: Palette, cx: &App) -> Stateful<Div> {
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
    let bar = ChoiceBar::new("Theme", names, chosen, palette, choose);
    let control = div().w(px(CONTROL_WIDTH)).child(bar);
    setting(Icon::Moon, "Theme", "On this PC only", palette, control)
}

pub fn password_row(
    palette: Palette,
    change: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let control = button("Change password", palette, change);
    setting(Icon::Lock, "Password", "", palette, control)
}

/// The version of the app, and the way to a newer one that was put off.
pub fn version_row(updates: &Entity<Updates>, palette: Palette, cx: &App) -> Stateful<Div> {
    let waiting = updates.read(cx).waiting();
    let hint = waiting.map(|(version, _)| format!("Version {version} is ready"));
    let install = waiting.map(|(_, step)| {
        let updates = updates.clone();
        let install = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            updates.update(cx, Updates::install);
        };
        let is_installing = step == UpdateStep::Installing;
        button("Restart to update", palette, install).disabled(is_installing)
    });
    let control = div()
        .flex()
        .items_center()
        .gap(px(16.))
        .child(setting_value(APP_VERSION, palette))
        .children(install);
    setting(
        Icon::AppWindow,
        "App version",
        hint.unwrap_or_default(),
        palette,
        control,
    )
}

pub fn sign_out_row(session: &Entity<Session>, palette: Palette, cx: &App) -> Stateful<Div> {
    let account = session.read(cx).account();
    let name = account.map(|account| account.me.name.clone());
    let session = session.clone();
    let sign_out = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        session.update(cx, |session, cx| session.sign_out(cx));
    };
    let control = button("Sign out", palette, sign_out).removing();
    setting(
        Icon::Person,
        "Signed in",
        name.unwrap_or_default(),
        palette,
        control,
    )
}
