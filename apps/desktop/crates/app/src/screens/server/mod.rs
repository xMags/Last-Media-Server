//! The pages with which the owner runs the server.

mod access;
mod add_on;
mod add_on_dialog;
mod add_on_order;
mod add_ons;
mod connect_dialog;
mod connected_apps;
mod dialogs;
mod folder_browser;
mod glance;
mod invite_dialog;
mod libraries;
mod library_dialog;
mod outside;
mod outside_steps;
mod password_dialog;
mod people;
mod person_dialog;
mod settings;
mod text_setting;
mod this_pc;
mod tmdb_key;

pub use connected_apps::ConnectedApps;
pub use dialogs::DialogSlot;
pub use password_dialog::PasswordDialog;

use super::{ScreenEvent, browse::Sources, page_frame::page_frame, section_heading};
use crate::{
    controls::{KeyStop, Scroller, alert, button, heading, key_stop, said},
    icons::Icon,
    state::Remote,
    theme::{Layout, Palette, TypeScale},
};
use add_ons::AddOnsPage;
use glance::{here_today_box, storage_box};
use gpui_kit::{
    AnyView, App, ClickEvent, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render,
    Role, ScrollHandle, SharedString, Stateful, Subscription, Window, div, prelude::*, px, svg,
};
use libraries::LibrariesPage;
use lms_library::{
    ServerStatus, Tone, add_ons_status, here_today, libraries_status, outside_status,
    people_status, settings_status, storage,
};
use outside::OutsidePage;
use people::PeoplePage;
use settings::SettingsPage;

const LIST_WIDTH: f32 = 184.0;
const LIST_GAP: f32 = 40.0;
const ROW_RADIUS: f32 = 6.0;
/// Lower windows have no room for both boxes below the list, or for any.
const ONE_BOX_HEIGHT: f32 = 520.0;
const BOTH_BOXES_HEIGHT: f32 = 660.0;
/// How wide a page without tables gets.
const COLUMN_WIDTH: f32 = 760.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Section {
    Libraries,
    People,
    AddOns,
    Outside,
    Settings,
}

impl Section {
    const ALL: [Self; 5] = [
        Self::Libraries,
        Self::People,
        Self::AddOns,
        Self::Outside,
        Self::Settings,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Libraries => "Libraries",
            Self::People => "People and apps",
            Self::AddOns => "Add-ons",
            Self::Outside => "Outside access",
            Self::Settings => "Settings",
        }
    }

    fn icon(self) -> Icon {
        match self {
            Self::Libraries => Icon::Libraries,
            Self::People => Icon::People,
            Self::AddOns => Icon::AddOns,
            Self::Outside => Icon::Globe,
            Self::Settings => Icon::Settings,
        }
    }
}

/// A list of sections, and beside it the one that is open. A section exists only while it is
/// shown, and asks the server anew each time it is opened. The list says how each one stands.
pub struct ServerScreen {
    sources: Sources,
    section: Section,
    page: AnyView,
    scroller: Scroller,
    _page: Subscription,
    _statuses: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for ServerScreen {}

impl ServerScreen {
    pub fn new(sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let statuses = Self::watch_statuses(&sources, cx);
        let section = Section::Libraries;
        let (page, on_page) = Self::open(section, &sources, window, cx);
        Self {
            sources,
            section,
            page,
            scroller: Scroller::new(ScrollHandle::new()),
            _page: on_page,
            _statuses: statuses,
        }
    }

    /// Asks for what the list tells about the sections, and keeps it up to date.
    fn watch_statuses(sources: &Sources, cx: &mut Context<Self>) -> Vec<Subscription> {
        let owned = &sources.owned;
        owned.overview.update(cx, Remote::refresh);
        owned.libraries.update(cx, Remote::refresh);
        owned.people.update(cx, Remote::refresh);
        owned.apps.update(cx, Remote::refresh);
        owned.services.update(cx, Remote::refresh);
        owned.outside.update(cx, Remote::refresh);

        // A tunnel is only watched while someone can see how it does.
        cx.on_release(|this, cx| {
            let outside = &this.sources.owned.outside;
            outside.update(cx, |outside, _| outside.rest());
        })
        .detach();
        vec![
            cx.observe(&owned.overview, |_, _, cx| cx.notify()),
            cx.observe(&owned.libraries, |_, _, cx| cx.notify()),
            cx.observe(&sources.unnamed, |_, _, cx| cx.notify()),
            cx.observe(&owned.people, |_, _, cx| cx.notify()),
            cx.observe(&owned.apps, |_, _, cx| cx.notify()),
            cx.observe(&owned.services, |_, _, cx| cx.notify()),
            cx.observe(&owned.outside, |_, _, cx| cx.notify()),
        ]
    }

    /// Nothing until the server has answered.
    fn status(&self, section: Section, cx: &App) -> Option<ServerStatus> {
        let owned = &self.sources.owned;
        match section {
            Section::Libraries => {
                let unnamed_files = self.sources.unnamed.read(cx).all().len();
                let libraries = owned.libraries.read(cx).value()?;
                Some(libraries_status(libraries, unnamed_files))
            }
            Section::People => {
                let people = owned.people.read(cx).value()?;
                Some(people_status(people, owned.apps.read(cx).value()?))
            }
            Section::AddOns => Some(add_ons_status(owned.services.read(cx).value()?)),
            Section::Outside => Some(outside_status(owned.outside.read(cx).value()?)),
            Section::Settings => {
                let overview = owned.overview.read(cx).value()?;
                overview.version.as_deref().map(settings_status)
            }
        }
    }

    /// How full the server is and who was here, which the page of people tells by itself.
    fn boxes(&self, window: &Window, palette: Palette, cx: &App) -> Vec<Stateful<Div>> {
        let owned = &self.sources.owned;
        let height = window.viewport_size().height;
        let room = match height {
            height if height >= px(BOTH_BOXES_HEIGHT) => 2,
            height if height >= px(ONE_BOX_HEIGHT) => 1,
            _ => 0,
        };

        let libraries = owned.libraries.read(cx).value();
        let parts = libraries.map(|libraries| storage(libraries));
        let parts = parts.filter(|parts| !parts.is_empty());
        let people = owned.people.read(cx).value();
        let people = people.map(|people| here_today(people));
        let people = people.filter(|people| !people.is_empty() && self.section != Section::People);

        let storage = parts.map(|parts| storage_box(&parts, palette));
        let here = people.map(|people| here_today_box(&people, palette));
        storage.into_iter().chain(here).take(room).collect()
    }

    /// Opens the libraries with the dialog for a new one.
    pub fn add_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.go_to(Section::Libraries, window, cx);
        let libraries = self.page.clone().downcast::<LibrariesPage>();
        if let Ok(libraries) = libraries {
            libraries.update(cx, |page, cx| page.open_dialog(None, window, cx));
        }
    }

    fn go_to(&mut self, section: Section, window: &mut Window, cx: &mut Context<Self>) {
        let (page, on_page) = Self::open(section, &self.sources, window, cx);
        self.section = section;
        self.page = page;
        self._page = on_page;
        self.scroller.jump_to(0.0);
        cx.notify();
    }

    fn open(
        section: Section,
        sources: &Sources,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (AnyView, Subscription) {
        let sources = sources.clone();
        match section {
            Section::Libraries => Self::follow(cx.new(|cx| LibrariesPage::new(sources, cx)), cx),
            Section::People => Self::follow(cx.new(|cx| PeoplePage::new(sources, cx)), cx),
            Section::AddOns => Self::follow(cx.new(|cx| AddOnsPage::new(sources, cx)), cx),
            Section::Outside => {
                Self::follow(cx.new(|cx| OutsidePage::new(sources, window, cx)), cx)
            }
            Section::Settings => {
                Self::follow(cx.new(|cx| SettingsPage::new(sources, window, cx)), cx)
            }
        }
    }

    /// What a page asks for is asked of the window.
    fn follow<P: Render + EventEmitter<ScreenEvent>>(
        page: Entity<P>,
        cx: &mut Context<Self>,
    ) -> (AnyView, Subscription) {
        let on_page = cx.subscribe(&page, |_, _, event: &ScreenEvent, cx| {
            cx.emit(event.clone())
        });
        (page.into(), on_page)
    }

    fn section_row(
        &self,
        section: Section,
        is_narrow: bool,
        palette: Palette,
        cx: &Context<Self>,
    ) -> KeyStop {
        let is_open = section == self.section;
        let status = self.status(section, cx).filter(|_| !is_narrow);
        let label = match &status {
            Some(status) => format!("{}, {}", section.name(), status.text),
            None => section.name().to_owned(),
        };
        let open = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.go_to(section, window, cx);
        });
        let row = div()
            .id(section.name())
            .role(Role::Tab)
            .aria_label(label)
            .aria_selected(is_open)
            .h(px(if is_narrow { 34. } else { 50. }))
            .px(px(12.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .rounded(px(ROW_RADIUS))
            .cursor_pointer()
            .whitespace_nowrap()
            .on_click(open)
            .map(|row| {
                if is_open {
                    row.bg(palette.up2)
                } else {
                    row.text_color(palette.ink2)
                        .hover(|row| row.text_color(palette.ink))
                }
            })
            .children((!is_narrow).then(|| {
                let ink = if is_open { palette.ink } else { palette.ink3 };
                svg()
                    .path(section.icon().path())
                    .size(px(18.))
                    .flex_none()
                    .text_color(ink)
            }))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .when(is_open, |name| name.font_weight(FontWeight::SEMIBOLD))
                            .child(section.name()),
                    )
                    .children(status.map(|status| status_line(status, palette))),
            );
        key_stop(row, ROW_RADIUS, palette)
    }
}

impl Render for ServerScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let layout = Layout::new(window.viewport_size().width);
        let rows =
            Section::ALL.map(|section| self.section_row(section, layout.is_narrow, palette, cx));
        // The names line up with the page, their rows reach a little past it.
        let tabs = div()
            .id("sections")
            .role(Role::TabList)
            .aria_label("Server")
            .flex()
            .flex_none()
            .children(rows);
        let list = if layout.is_narrow {
            tabs.mx(px(-12.))
                .px(px(layout.side))
                .pb(px(12.))
                .into_any_element()
        } else {
            let boxes = self.boxes(window, palette, cx);
            div()
                .flex()
                .flex_none()
                .flex_col()
                .gap(px(10.))
                .w(px(LIST_WIDTH + 12.0))
                .ml(px(layout.side - 12.0))
                .mr(px(LIST_GAP - layout.side))
                .child(tabs.flex_col().gap(px(2.)).pb(px(8.)))
                .children(boxes)
                .into_any_element()
        };
        let page = div()
            .px(px(layout.side))
            .pb(px(48.))
            .child(self.page.clone());

        div()
            .size_full()
            .pt(px(12.))
            .flex()
            .when(layout.is_narrow, |screen| screen.flex_col())
            .text_color(palette.ink)
            .child(list)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .child(page_frame(&self.scroller, palette, cx).child(page).finish()),
            )
    }
}

fn status_line(status: ServerStatus, palette: Palette) -> Div {
    let ink = match status.tone {
        Tone::Plain => palette.ink3,
        Tone::Waiting => palette.warn,
        Tone::Failing => palette.red,
    };
    div()
        .truncate()
        .text_caption()
        .text_color(ink)
        .child(status.text)
}

/// Holds a page that doesn't need the whole width. It lies in the middle of the window, or as
/// near to it as the list of sections lets it.
fn middle_column(window: &Window) -> Div {
    let window_width = window.viewport_size().width;
    let layout = Layout::new(window_width);
    let page_start = if layout.is_narrow {
        layout.side
    } else {
        layout.side + LIST_WIDTH + LIST_GAP
    };
    let middle_start = (window_width - px(COLUMN_WIDTH)) / 2.;
    div()
        .ml((middle_start - px(page_start)).max(px(0.)))
        .max_w(px(COLUMN_WIDTH))
}

/// The name of a page, with what can be done there at the right.
fn page_heading(name: &'static str, action: Option<impl IntoElement>) -> Div {
    heading_row(div().child(heading(name, 1).text_heading()), action)
}

/// The same with how much there is beside the name.
fn heading_with_tally(
    name: &'static str,
    tally: Option<String>,
    palette: Palette,
    action: Option<impl IntoElement>,
) -> Div {
    let tally = tally.filter(|tally| !tally.is_empty());
    let name = div()
        .min_w_0()
        .flex()
        .items_baseline()
        .gap(px(12.))
        .child(heading(name, 1).text_heading())
        .children(tally.map(|tally| div().truncate().text_color(palette.ink3).child(said(tally))));
    heading_row(name, action)
}

fn heading_row(name: Div, action: Option<impl IntoElement>) -> Div {
    div()
        .min_h(px(34.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(name)
        .children(action)
}

/// A line or two in the quieter ink.
fn hint(text: impl Into<SharedString>, palette: Palette) -> Div {
    div().text_color(palette.ink3).child(said(text))
}

/// Why a page has nothing to show, with a way to ask again.
fn failed_load<T: PartialEq + Send + 'static>(
    remote: &Entity<Remote<T>>,
    palette: Palette,
    cx: &App,
) -> Option<Div> {
    let problem = remote.read(cx).problem()?.to_string();
    let again = remote.clone();
    let retry = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        again.update(cx, |remote, cx| remote.refresh(cx));
    };
    Some(
        div()
            .pt(px(24.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16.))
            .text_color(palette.ink2)
            .child(alert(problem, palette).text_color(palette.ink2))
            .child(button("Try again", palette, retry)),
    )
}
