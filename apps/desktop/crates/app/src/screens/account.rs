use super::{
    ScreenEvent, Sources,
    page_frame::page_frame,
    personal::{password_row, sign_out_row, theme_row, version_row},
    section_heading,
    server::{ConnectedApps, DialogSlot, PasswordDialog},
};
use crate::{
    controls::{Scroller, heading, setting, setting_box, setting_value},
    icons::Icon,
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{
    ClickEvent, Context, Entity, EventEmitter, FocusHandle, IntoElement, Render, ScrollHandle,
    Subscription, Window, div, prelude::*, px,
};

const WIDTH: f32 = 860.0;

/// The own page of someone who doesn't run the server: their apps, password and this PC's theme.
pub struct AccountScreen {
    sources: Sources,
    apps: Entity<ConnectedApps>,
    dialog: DialogSlot,
    focus: FocusHandle,
    scroller: Scroller,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for AccountScreen {}

impl AccountScreen {
    pub fn new(sources: Sources, cx: &mut Context<Self>) -> Self {
        let apps = cx.new(|cx| ConnectedApps::of_mine(sources.clone(), cx));
        let subscriptions = vec![
            cx.observe(&sources.session, |_, _, cx| cx.notify()),
            cx.observe(&sources.preferences, |_, _, cx| cx.notify()),
            cx.observe(&sources.updates, |_, _, cx| cx.notify()),
        ];
        let focus = cx.focus_handle();
        Self {
            sources,
            apps,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            scroller: Scroller::new(ScrollHandle::new()),
            _subscriptions: subscriptions,
        }
    }

    fn change_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let session = self.sources.session.clone();
        let dialog = cx.new(|cx| PasswordDialog::new(session, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }
}

impl Render for AccountScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let layout = Layout::new(window.viewport_size().width);
        let session = self.sources.session.clone();
        let account = session.read(cx).account();
        let (name, address) = account
            .map(|account| {
                let address = account.client.address().to_string();
                (account.me.name.clone(), address)
            })
            .unwrap_or_default();
        let server = self.sources.catalogue.read(cx).server_name().to_owned();
        let change_password = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.change_password(window, cx);
        });
        let rows = [
            theme_row(&self.sources.preferences, palette, cx),
            password_row(palette, change_password),
            setting(
                Icon::Server,
                "Server",
                address,
                palette,
                setting_value(server, palette),
            ),
            version_row(&self.sources.updates, palette, cx),
            sign_out_row(&session, palette, cx),
        ];
        let page = div()
            .max_w(px(WIDTH + 2.0 * layout.side))
            .mx_auto()
            .px(px(layout.side))
            .pt(px(28.))
            .pb(px(48.))
            .track_focus(&self.focus)
            .child(heading(name, 1).pb(px(28.)).text_file_name())
            .child(self.apps.clone())
            .child(section_heading("Settings"))
            .child(setting_box(rows, palette))
            .children(self.dialog.view());
        page_frame(&self.scroller, palette, cx).child(page).finish()
    }
}
