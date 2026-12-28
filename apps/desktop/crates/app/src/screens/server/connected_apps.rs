use super::{
    DialogSlot, connect_dialog::ConnectDialog, dialogs::ConfirmDialog, failed_load, hint,
    page_heading,
};
use crate::{
    controls::{
        BoxTable, Column, TALL_ROW, box_cell, box_control, button, cell_note, main_button,
        remove_button, said,
    },
    screens::{ScreenEvent, Sources},
    state::Remote,
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Div, EventEmitter, FocusHandle, IntoElement, Render, Stateful,
    Subscription, Window, div, prelude::*, px,
};
use lms_api::{Client, ConnectedApp, KeyApp};
use lms_library::dates;

/// The apps that are signed in: everyone's for the owner of the server, else one's own.
pub struct ConnectedApps {
    sources: Sources,
    is_everyone: bool,
    dialog: DialogSlot,
    focus: FocusHandle,
    _list: Subscription,
}

impl EventEmitter<ScreenEvent> for ConnectedApps {}

impl ConnectedApps {
    pub fn of_everyone(sources: Sources, cx: &mut Context<Self>) -> Self {
        sources.owned.apps.update(cx, Remote::refresh);
        let on_list = cx.observe(&sources.owned.apps, |_, _, cx| cx.notify());
        Self::new(sources, true, on_list, cx)
    }

    pub fn of_mine(sources: Sources, cx: &mut Context<Self>) -> Self {
        sources.owned.my_account.update(cx, Remote::refresh);
        let on_list = cx.observe(&sources.owned.my_account, |_, _, cx| cx.notify());
        Self::new(sources, false, on_list, cx)
    }

    fn new(
        sources: Sources,
        is_everyone: bool,
        on_list: Subscription,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus = cx.focus_handle();
        Self {
            sources,
            is_everyone,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _list: on_list,
        }
    }

    fn apps(&self, cx: &App) -> Option<Vec<ConnectedApp>> {
        let owned = &self.sources.owned;
        if self.is_everyone {
            return owned.apps.read(cx).value().cloned();
        }
        let account = owned.my_account.read(cx).value();
        account.map(|account| account.keys.clone())
    }

    fn connect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (sources, is_everyone) = (self.sources.clone(), self.is_everyone);
        let dialog = cx.new(|cx| ConnectDialog::new(sources, is_everyone, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn ask_to_disconnect(
        &mut self,
        app: &ConnectedApp,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title = format!("Disconnect {}?", app.label);
        let text = "It has to sign in again to use this server.";
        let (id, owned) = (app.id.clone(), self.sources.owned.clone());
        let is_everyone = self.is_everyone;
        let dialog = cx.new(|cx| {
            if is_everyone {
                let change = move |client: &Client| client.disconnect_app(&id);
                ConfirmDialog::new(title, text, "Disconnect", &owned.apps, change, cx)
            } else {
                let change = move |client: &Client| client.disconnect_my_app(&id);
                ConfirmDialog::new(title, text, "Disconnect", &owned.my_account, change, cx)
            }
        });
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn table(&self, apps: &[ConnectedApp], cx: &mut Context<Self>) -> Stateful<Div> {
        // Without the others there is no need to say whose app it is.
        let person_column = if self.is_everyone {
            Column::Share(1.0)
        } else {
            Column::Hidden
        };
        let table = BoxTable {
            columns: [
                Column::Share(1.5),
                Column::Share(1.25),
                person_column,
                Column::Fixed(112.),
                Column::Fixed(112.),
                Column::Fixed(52.),
            ],
            palette: Palette::of(cx),
        };
        let person = if self.is_everyone { "Person" } else { "" };
        let header = table.header(["Device", "App", person, "Added", "Last used", ""]);
        let last = apps.len().saturating_sub(1);
        let mut rows = vec![header.into_any_element()];
        for (index, app) in apps.iter().enumerate() {
            let row = table.row(
                app.id.clone().into(),
                self.cells(app, &table, cx),
                index == last,
            );
            let row = row.h(px(TALL_ROW));
            rows.push(row.into_any_element());
        }
        table.body("Connected apps", rows)
    }

    fn cells(&self, app: &ConnectedApp, table: &BoxTable<6>, cx: &mut Context<Self>) -> [Div; 6] {
        let palette = Palette::of(cx);
        let removed = app.clone();
        let remove = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.ask_to_disconnect(&removed, window, cx);
        });
        let remove = remove_button(format!("Disconnect {}", app.label), palette, remove);
        [
            table.name_cell().child(said(app.label.clone())),
            box_cell()
                .child(div().truncate().child(said(app_name(app.app))))
                .child(cell_note(key_hint(&app.last4), palette)),
            box_cell().child(said(app.user.name.clone())),
            box_cell().child(said(dates::when(app.created_at.as_deref()))),
            box_cell().child(said(dates::when(app.last_used_at.as_deref()))),
            box_control().px(px(8.)).justify_end().child(remove),
        ]
    }
}

impl Render for ConnectedApps {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let connect = cx.listener(|this, _: &ClickEvent, window, cx| this.connect(window, cx));
        let name = if self.is_everyone {
            "Connected apps"
        } else {
            "Your apps"
        };
        let connect_label = "Connect an app";
        // On the page of a person nothing matters more. The owner has people to invite first.
        let connect = if self.is_everyone {
            button(connect_label, palette, connect)
        } else {
            main_button(connect_label, palette, connect)
        };
        let part = div()
            .track_focus(&self.focus)
            .child(page_heading(name, Some(connect)))
            .children(self.dialog.view());
        let Some(apps) = self.apps(cx) else {
            let owned = &self.sources.owned;
            let failed = if self.is_everyone {
                failed_load(&owned.apps, palette, cx)
            } else {
                failed_load(&owned.my_account, palette, cx)
            };
            return part.children(failed);
        };
        if apps.is_empty() {
            return part.child(hint("No apps yet.", palette).pt(px(12.)));
        }
        part.child(self.table(&apps, cx).mt(px(14.)))
    }
}

pub fn app_name(app: KeyApp) -> &'static str {
    match app {
        KeyApp::Halo => "Halo",
        KeyApp::Lmp => "Last Music Player",
        KeyApp::Subsonic => "Subsonic",
        KeyApp::Any => "Any app",
        KeyApp::Desktop => "Desktop app",
    }
}

/// `lms_••••3f9a`. An app that signed in with a password has no key.
fn key_hint(last4: &str) -> String {
    if last4.is_empty() {
        "Signed in".into()
    } else {
        format!("lms_••••{last4}")
    }
}
