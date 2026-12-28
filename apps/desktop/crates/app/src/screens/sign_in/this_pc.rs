//! What is shown about a server on this PC, before anyone can sign in to it.

use super::{
    SignInScreen,
    sleeve::{form, other_ways, page, quiet_button, wide_button},
};
use crate::{controls::key_stop, theme::Palette};
use gpui_kit::{
    App, ClickEvent, Context, Div, FontWeight, IntoElement, Role, Window, div, prelude::*, px,
};

const OPTION_RADIUS: f32 = 8.0;

impl SignInScreen {
    pub(super) fn choice(&self, cx: &mut Context<Self>) -> Div {
        let palette = Palette::sign_in();
        let run_here = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.run_here(cx));
        });
        let connect = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.wants_address = true;
            cx.notify();
        });
        let options = form()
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
            ));
        page(
            "Choose your server",
            "It holds your films, shows, videos and music.",
            palette,
        )
        .child(options)
    }

    pub(super) fn starting_here(&self) -> Div {
        let hint = "This takes a few seconds, the first time a little longer.";
        page("Starting the server", hint, Palette::sign_in())
    }

    pub(super) fn failed_here(&self, taken_port: Option<u16>, cx: &mut Context<Self>) -> Div {
        let palette = Palette::sign_in();
        let try_again = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.run_here(cx));
        });
        let open_log = cx.listener(|this, _: &ClickEvent, _, cx| {
            let log = this.session.read(cx).local_server().log_file();
            cx.open_with_system(&log);
        });
        let open_log = quiet_button("Open the log", palette, open_log);
        let ways = [
            taken_port.is_none().then_some(open_log),
            Some(self.other_server(cx)),
        ];
        let buttons = form()
            .child(wide_button("Try again", false, palette, try_again))
            .child(other_ways(ways.into_iter().flatten()));
        let reason = match taken_port {
            Some(port) => format!("Another program uses its port, {port}. Close it and try again."),
            None => "Its log says why.".into(),
        };
        page("The server didn't start", reason, palette).child(buttons)
    }

    pub(super) fn stopped_here(&self, cx: &mut Context<Self>) -> Div {
        let palette = Palette::sign_in();
        let start = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.run_here(cx));
        });
        let buttons = form()
            .child(wide_button("Start the server", false, palette, start))
            .child(other_ways([self.other_server(cx)]));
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
        .bg(palette.up)
        .rounded(px(OPTION_RADIUS))
        .hover(|row| row.bg(palette.up2))
        .on_click(on_click)
        .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
        .child(
            div()
                .text_size(px(13.))
                .line_height(px(19.))
                .text_color(palette.ink2)
                .child(hint),
        );
    key_stop(row, OPTION_RADIUS, palette)
}
