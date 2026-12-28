use crate::{
    controls::{ChoiceBar, button},
    preferences::Preferences,
    state::{Catalogue, Session},
    theme::{Layout, Palette, ThemeChoice, TypeScale},
};
use gpui_kit::{
    ClickEvent, Context, Div, Entity, IntoElement, Render, Subscription, Window, div, prelude::*,
    px,
};
use lms_api::APP_VERSION;

const WIDTH: f32 = 760.0;
const CONTROL_WIDTH: f32 = 280.0;

/// The person's own page: their server, this PC's theme and signing out.
pub struct AccountScreen {
    session: Entity<Session>,
    catalogue: Entity<Catalogue>,
    preferences: Entity<Preferences>,
    _subscriptions: Vec<Subscription>,
}

impl AccountScreen {
    pub fn new(
        session: Entity<Session>,
        catalogue: Entity<Catalogue>,
        preferences: Entity<Preferences>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![
            cx.observe(&session, |_, _, cx| cx.notify()),
            cx.observe(&preferences, |_, _, cx| cx.notify()),
        ];
        Self {
            session,
            catalogue,
            preferences,
            _subscriptions: subscriptions,
        }
    }
}

impl Render for AccountScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let layout = Layout::new(window.viewport_size().width);
        let Some(account) = self.session.read(cx).account() else {
            return div();
        };
        let (name, address) = (
            account.me.name.clone(),
            account.client.address().to_string(),
        );
        let server = self.catalogue.read(cx).server_name().to_owned();
        let chosen = self.preferences.read(cx).get().theme;
        let chosen = ThemeChoice::ALL
            .into_iter()
            .position(|choice| choice == chosen)
            .unwrap_or(0);
        let preferences = self.preferences.clone();
        let theme = ChoiceBar::new(
            "theme",
            ThemeChoice::ALL.map(ThemeChoice::label),
            chosen,
            palette,
            move |index, _, cx| {
                preferences.update(cx, |preferences, cx| {
                    preferences.change(|r| r.theme = ThemeChoice::ALL[index], cx);
                });
            },
        );
        let sign_out = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.sign_out(cx));
        });

        let rows = div()
            .border_1()
            .border_color(palette.line)
            .rounded(px(8.))
            .child(row("Server", server, palette).child(value(address, palette)))
            .child(
                row("Theme", "On this PC only", palette)
                    .child(div().w(px(CONTROL_WIDTH)).child(theme)),
            )
            .child(row("App version", "", palette).child(value(APP_VERSION.to_owned(), palette)))
            .child(
                row("Signed in", name.clone(), palette)
                    .border_b_0()
                    .child(button("Sign out", palette, sign_out)),
            );

        div().px(px(layout.side)).pt(px(12.)).child(
            div()
                .max_w(px(WIDTH))
                .child(div().h(px(46.)).text_heading().child(name))
                .child(rows),
        )
    }
}

fn row(name: &'static str, hint: impl Into<gpui_kit::SharedString>, palette: Palette) -> Div {
    let hint = hint.into();
    div()
        .min_h(px(56.))
        .px(px(16.))
        .py(px(10.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(24.))
        .border_b_1()
        .border_color(palette.line)
        .child(div().min_w_0().child(name).when(!hint.is_empty(), |text| {
            text.child(div().text_small().text_color(palette.ink3).child(hint))
        }))
}

fn value(text: String, palette: Palette) -> Div {
    div().flex_none().text_color(palette.ink2).child(text)
}
