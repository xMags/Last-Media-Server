//! What is shown about a server on this PC, before anyone can sign in to it.

use super::{SignInScreen, page};
use crate::{
    controls::{button, key_stop, main_button},
    theme::{Palette, TypeScale},
};
use gpui_kit::{App, ClickEvent, Context, Div, IntoElement, Role, Window, div, prelude::*, px};

const OPTION_RADIUS: f32 = 8.0;

impl SignInScreen {
    pub(super) fn choice(&self, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let run_here = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.run_here(cx));
        });
        let connect = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.wants_address = true;
            cx.notify();
        });
        page(
            "Choose your server",
            "It holds your films, shows, videos and music.",
            palette,
        )
        .child(option_row(
            "Run the server on this PC",
            "For media on this PC and its drives. The server keeps running when you close \
                 the app, and starts when you sign in to Windows.",
            palette,
            run_here,
        ))
        .child(option_row(
            "Connect to a server",
            "For a server that runs somewhere else, for example in Docker.",
            palette,
            connect,
        ))
    }

    pub(super) fn starting_here(&self, cx: &Context<Self>) -> Div {
        let hint = "This takes a few seconds, the first time a little longer.";
        page("Starting the server", hint, Palette::of(cx))
    }

    pub(super) fn failed_here(&self, taken_port: Option<u16>, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let try_again = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.run_here(cx));
        });
        let open_log = cx.listener(|this, _: &ClickEvent, _, cx| {
            let log = this.session.read(cx).local_server().log_file();
            cx.open_with_system(&log);
        });
        let buttons = div()
            .pt(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(main_button("Try again", palette, try_again))
            .when(taken_port.is_none(), |buttons| {
                buttons.child(button("Open the log", palette, open_log))
            })
            .child(self.other_server(cx));
        let reason = match taken_port {
            Some(port) => format!("Another program uses its port, {port}. Close it and try again."),
            None => "Its log says why.".into(),
        };
        page("The server didn't start", reason, palette).child(buttons)
    }

    pub(super) fn stopped_here(&self, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let start = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.run_here(cx));
        });
        let buttons = div()
            .pt(px(4.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(main_button("Start the server", palette, start))
            .child(self.other_server(cx));
        let hint = "Until it runs again, no app can use it.";
        page("The server is stopped", hint, palette).child(buttons)
    }
}

/// One way to go on, with what it means below its name.
fn option_row(
    name: &'static str,
    hint: &'static str,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let row = div()
        .id(name)
        .role(Role::Button)
        .aria_label(name)
        .aria_description(hint)
        .cursor_pointer()
        .p(px(16.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .border_1()
        .border_color(palette.line)
        .rounded(px(OPTION_RADIUS))
        .hover(|row| row.bg(palette.up))
        .on_click(on_click)
        .child(name)
        .child(div().text_small().text_color(palette.ink3).child(hint));
    key_stop(row, OPTION_RADIUS, palette)
}
