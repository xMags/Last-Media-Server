use crate::{
    controls::{button, setting, setting_box, switch},
    icons::Icon,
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
    server: LocalServer,
    starts_with_windows: bool,
    changing: Option<Task<()>>,
}

impl EventEmitter<ScreenEvent> for ThisPc {}

impl ThisPc {
    pub fn new(session: Entity<Session>, cx: &App) -> Self {
        let server = session.read(cx).local_server().clone();
        Self {
            session,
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
                "The server is there as soon as you sign in to this PC.",
                palette,
                start,
            ),
            setting(
                Icon::Server,
                "Server is running",
                "It goes on when this window is closed. Stopped, no app can use it.",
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
