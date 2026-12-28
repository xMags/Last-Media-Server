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
mod tmdb_dialog;

pub use connected_apps::ConnectedApps;
pub use dialogs::DialogSlot;
pub use password_dialog::PasswordDialog;

use super::{ScreenEvent, browse::Sources, page_frame::page_frame};
use crate::{
    controls::{Scroller, button},
    state::Remote,
    theme::{Layout, Palette, TypeScale},
};
use add_ons::AddOnsPage;
use gpui_kit::{
    AnyView, App, ClickEvent, Context, Div, Entity, EventEmitter, FontWeight, IntoElement, Render,
    Role, ScrollHandle, SharedString, Stateful, Subscription, Window, div, prelude::*, px,
};
use libraries::LibrariesPage;
use outside::OutsidePage;
use people::PeoplePage;
use settings::SettingsPage;

const LIST_WIDTH: f32 = 184.0;
const LIST_GAP: f32 = 40.0;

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
}

/// A list of sections, and beside it the one that is open. A section exists only while it is
/// shown, and asks the server anew each time it is opened.
pub struct ServerScreen {
    sources: Sources,
    section: Section,
    page: AnyView,
    scroller: Scroller,
    _page: Subscription,
}

impl EventEmitter<ScreenEvent> for ServerScreen {}

impl ServerScreen {
    pub fn new(sources: Sources, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let section = Section::Libraries;
        let (page, on_page) = Self::open(section, &sources, window, cx);
        Self {
            sources,
            section,
            page,
            scroller: Scroller::new(ScrollHandle::new()),
            _page: on_page,
        }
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

    fn section_row(&self, section: Section, palette: Palette, cx: &Context<Self>) -> Stateful<Div> {
        let is_open = section == self.section;
        let open = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.go_to(section, window, cx);
        });
        div()
            .id(section.name())
            .role(Role::Tab)
            .aria_label(section.name())
            .tab_index(0)
            .h(px(34.))
            .px(px(10.))
            .flex()
            .flex_none()
            .items_center()
            .rounded(px(6.))
            .border_2()
            .border_color(gpui_kit::transparent_black())
            .cursor_pointer()
            .whitespace_nowrap()
            .focus_visible(|row| row.border_color(palette.ink))
            .on_click(open)
            .map(|row| {
                if is_open {
                    row.bg(palette.up2).font_weight(FontWeight::SEMIBOLD)
                } else {
                    row.text_color(palette.ink2)
                        .hover(|row| row.text_color(palette.ink))
                }
            })
            .child(section.name())
    }
}

impl Render for ServerScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let layout = Layout::new(window.viewport_size().width);
        let rows = Section::ALL.map(|section| self.section_row(section, palette, cx));
        // The names line up with the page, their rows reach a little past it.
        let list = div().flex().flex_none().mx(px(-12.)).children(rows);
        let list = if layout.is_narrow {
            list.px(px(layout.side)).pb(px(12.))
        } else {
            list.flex_col()
                .gap(px(2.))
                .w(px(LIST_WIDTH + 12.0))
                .ml(px(layout.side - 12.0))
                .mr(px(LIST_GAP - layout.side))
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

/// The name of a page, with what can be done there at the right.
fn page_heading(name: &'static str, action: Option<impl IntoElement>) -> Div {
    heading_row(div().text_heading().child(name), action)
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
        .child(div().text_heading().child(name))
        .children(tally.map(|tally| div().truncate().text_color(palette.ink3).child(tally)));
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

fn section_heading(name: impl Into<SharedString>) -> Div {
    div()
        .pt(px(32.))
        .pb(px(8.))
        .text_heading()
        .child(name.into())
}

/// A line or two in the quieter ink.
fn hint(text: impl Into<SharedString>, palette: Palette) -> Div {
    div().text_color(palette.ink3).child(text.into())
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
            .child(problem)
            .child(button("Try again", palette, retry)),
    )
}
