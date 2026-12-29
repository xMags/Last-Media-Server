//! The line below the title bar: the server is away, or a new version is ready.

use super::Shell;
use crate::{
    controls::{announcement, link},
    state::{Permissions, UpdateStep, Updates},
    theme::Palette,
};
use gpui_kit::{ClickEvent, Context, Div, div, prelude::*, px};
use lms_library::words::counted;

impl Shell {
    /// One line at a time. While a version is installed the server is away on purpose.
    pub(super) fn notice(&self, palette: Palette, cx: &mut Context<Self>) -> Option<Div> {
        let waiting = self.sources.updates.read(cx).waiting();
        if matches!(waiting, Some((_, UpdateStep::Installing))) {
            return Some(
                line(palette).child(announcement("Installing the update. The app opens again.")),
            );
        }
        self.away_notice(palette, cx)
            .or_else(|| self.permission_notice(palette, cx))
            .or_else(|| self.update_notice(palette, cx))
    }

    fn permission_notice(&self, palette: Palette, cx: &mut Context<Self>) -> Option<Div> {
        let permissions = self.sources.permissions.read(cx);
        let needed = permissions.needed(cx)?;
        let line = line(palette).text_color(palette.warn);
        if permissions.is_allowing() {
            return Some(line.child(announcement("Allowing it. This can take a moment.")));
        }
        let allow = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.sources.permissions.update(cx, Permissions::allow);
        });
        let text = permission_text(needed.folders.len(), needed.tunnel_id.is_some());
        let allow = link("allow-server", "Allow", palette, allow);
        Some(line.child(announcement(text)).child(allow))
    }

    fn away_notice(&self, palette: Palette, cx: &mut Context<Self>) -> Option<Div> {
        let session = self.sources.session.read(cx);
        if !session.is_away() {
            return None;
        }
        let is_stopped = session.is_server_here() && !session.local_server().is_running();
        let server = match self.sources.catalogue.read(cx).server_name() {
            "" => "the server",
            name => name,
        };
        let text = if is_stopped {
            "The server on this PC is stopped.".to_owned()
        } else {
            format!("Can't reach {server}. Trying again.")
        };
        let start = is_stopped.then(|| {
            let start = cx.listener(|this, _: &ClickEvent, _, cx| {
                let session = this.sources.session.clone();
                session.update(cx, |session, cx| session.run_here(cx));
            });
            link("start-server", "Start it", palette, start)
        });
        let notice = line(palette).text_color(palette.warn);
        Some(notice.child(announcement(text)).children(start))
    }

    fn update_notice(&self, palette: Palette, cx: &mut Context<Self>) -> Option<Div> {
        let (version, step) = self.sources.updates.read(cx).waiting()?;
        let text = match step {
            UpdateStep::Postponed | UpdateStep::Installing => return None,
            UpdateStep::Failed => "The update could not be installed.".to_owned(),
            UpdateStep::Offered => format!("Version {version} is ready."),
        };
        let is_serving = self.sources.session.read(cx).local_server().is_running();
        let effect = if is_serving {
            " The server on this PC restarts with the app."
        } else {
            ""
        };
        let install = match step {
            UpdateStep::Failed => "Try again",
            _ => "Restart now",
        };
        let on_updates = |change: fn(&mut Updates, &mut Context<Updates>)| {
            cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.sources.updates.update(cx, change);
            })
        };
        let install = link(
            "install-update",
            install,
            palette,
            on_updates(Updates::install),
        );
        let postpone = link(
            "postpone-update",
            "Later",
            palette,
            on_updates(Updates::postpone),
        );
        let text = announcement(format!("{text}{effect}")).text_color(palette.ink2);
        Some(
            line(palette)
                .gap(px(16.))
                .child(text)
                .child(install)
                .child(postpone),
        )
    }
}

fn permission_text(folders: usize, needs_tunnel: bool) -> String {
    let folders = (folders > 0).then(|| format!("read {}", counted(folders, "folder", "folders")));
    let tunnel = needs_tunnel.then(|| "use its tunnel".to_owned());
    let wishes: Vec<_> = folders.into_iter().chain(tunnel).collect();
    let wishes = wishes.join(" and ");
    format!("The server needs your permission to {wishes}.")
}

fn line(palette: Palette) -> Div {
    div()
        .flex_none()
        .h(px(32.))
        .gap(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .bg(palette.up)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_for_what_is_missing() {
        let cases = [
            (1, false, "read 1 folder"),
            (3, true, "read 3 folders and use its tunnel"),
            (0, true, "use its tunnel"),
        ];
        for (folders, needs_tunnel, wish) in cases {
            let text = format!("The server needs your permission to {wish}.");
            assert_eq!(permission_text(folders, needs_tunnel), text);
        }
    }
}
