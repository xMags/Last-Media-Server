use crate::{
    controls::{button, setting, setting_box, switch},
    icons::Icon,
    preferences::Preferences,
    screens::ScreenEvent,
    state::Session,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Entity, EventEmitter, IntoElement, Render, Task, Window, prelude::*,
};
use lms_host::LocalServer;

/// How the server runs on this PC. Shown only when it does.
pub struct ThisPc {
    session: Entity<Session>,
    preferences: Entity<Preferences>,
    server: LocalServer,
    starts_with_windows: bool,
    changing: Option<Task<()>>,
}

impl EventEmitter<ScreenEvent> for ThisPc {}

impl ThisPc {
    pub fn new(session: Entity<Session>, preferences: Entity<Preferences>, cx: &App) -> Self {
        let server = session.read(cx).local_server().clone();
        Self {
            session,
            preferences,
            starts_with_windows: server.starts_with_windows(),
            server,
            changing: None,
        }
    }

    fn start_with_windows(&mut self, is_wanted: bool, cx: &mut Context<Self>) {
        let server = self.server.clone();
        let changed = cx.background_spawn(async move {
            let result = server.start_with_windows(is_wanted);
            (result, server.starts_with_windows())
        });
        self.changing = Some(cx.spawn(async move |this, cx| {
            let (result, is_on) = changed.await;
            this.update(cx, |this, cx| {
                this.changing = None;
                this.starts_with_windows = is_on;
                if let Err(error) = result {
                    eprintln!("Could not change what Windows starts: {error:#}");
                    cx.emit(ScreenEvent::Say("Windows didn't allow this change.".into()));
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    fn close_to_tray(&mut self, is_wanted: bool, cx: &mut Context<Self>) {
        self.preferences.update(cx, |preferences, cx| {
            preferences.change(|r| r.stops_server_on_close = !is_wanted, cx);
        });
        cx.notify();
    }
}

impl Render for ThisPc {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let page = cx.weak_entity();
        let turn = move |is_on, _: &mut Window, cx: &mut App| {
            let turned = page.update(cx, |page, cx| page.start_with_windows(is_on, cx));
            // The page was closed meanwhile.
            turned.ok();
        };
        let start = switch(
            "Start with Windows",
            self.starts_with_windows,
            palette,
            turn,
        )
        .disabled(self.changing.is_some());
        let page = cx.weak_entity();
        let turn = move |is_on, _: &mut Window, cx: &mut App| {
            let turned = page.update(cx, |page, cx| page.close_to_tray(is_on, cx));
            // The page was closed meanwhile.
            turned.ok();
        };
        let closes_to_tray = !self.preferences.read(cx).get().stops_server_on_close;
        let close = switch("Close to the system tray", closes_to_tray, palette, turn);
        let stop = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.session.update(cx, |session, cx| session.stop_here(cx));
        });
        let open_log = cx.listener(|this, _: &ClickEvent, _, cx| {
            cx.open_with_system(&this.server.log_file());
        });
        let rows = [
            setting(
                Icon::Power,
                "Start with Windows",
                "The server starts in the system tray when you sign in to this PC.",
                palette,
                start,
            ),
            setting(
                Icon::Tray,
                "Close to the system tray",
                "The server goes on when you close this window. Off, closing it stops the server.",
                palette,
                close,
            ),
            setting(
                Icon::Server,
                "Server is running",
                "While it is stopped, no app can use it.",
                palette,
                button("Stop the server", palette, stop),
            ),
            setting(
                Icon::Log,
                "Log",
                "What the server did, and what went wrong",
                palette,
                button("Open the log", palette, open_log),
            ),
        ];
        setting_box(rows, palette)
    }
}
