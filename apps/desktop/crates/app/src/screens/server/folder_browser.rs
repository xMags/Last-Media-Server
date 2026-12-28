use super::hint;
use crate::{
    controls::{KeyStop, alert, key_stop, link, said},
    icons::Icon,
    state::Session,
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    ClickEvent, Context, Div, Entity, EventEmitter, IntoElement, Render, Role, ScrollHandle,
    SharedString, Task, Window, div, prelude::*, px, svg,
};
use lms_api::{Error, Folder, FolderOwners, FolderPage};
use lms_library::folders::holds;

const LIST_RADIUS: f32 = 6.0;
const LIST_HEIGHT: f32 = 260.0;

/// Tells that another folder is shown.
pub struct Browsed;

/// Goes through the folders of a server that runs somewhere else.
pub struct FolderBrowser {
    session: Entity<Session>,
    page: Option<FolderPage>,
    problem: Option<SharedString>,
    asking: Task<()>,
    rows: ScrollHandle,
}

impl EventEmitter<Browsed> for FolderBrowser {}

impl FolderBrowser {
    pub fn new(session: Entity<Session>, cx: &mut Context<Self>) -> Self {
        let mut browser = Self {
            session,
            page: None,
            problem: None,
            asking: Task::ready(()),
            rows: ScrollHandle::new(),
        };
        browser.go_to(None, cx);
        browser
    }

    /// The folder that is shown, unless it is only the place above all drives.
    pub fn folder(&self) -> Option<&FolderPage> {
        self.page.as_ref().filter(|page| !page.path.is_empty())
    }

    fn go_to(&mut self, folder: Option<String>, cx: &mut Context<Self>) {
        let ask = move |client: &lms_api::Client| client.browse(folder.as_deref());
        let answer = self
            .session
            .update(cx, |session, cx| session.request(ask, cx));
        // Going on drops the older request, so its answer can't replace a newer one.
        self.asking = cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| this.take(answer, cx)).ok();
        });
    }

    fn take(&mut self, answer: Result<FolderPage, Error>, cx: &mut Context<Self>) {
        match answer {
            Ok(page) => {
                self.page = Some(page);
                self.problem = None;
                self.rows.scroll_to_item(0);
            }
            Err(error) => self.problem = Some(error.to_string().into()),
        }
        cx.emit(Browsed);
        cx.notify();
    }

    fn crumbs(&self, page: &FolderPage, palette: Palette, cx: &Context<Self>) -> Div {
        let last = page.crumbs.len().saturating_sub(1);
        let parts = page.crumbs.iter().enumerate().map(|(index, crumb)| {
            let (name, path) = (crumb.name.clone(), crumb.path.clone());
            if index == last {
                return div().child(said(name));
            }
            let open = cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.go_to(Some(path.clone()), cx);
            });
            div()
                .flex()
                .gap(px(6.))
                .text_color(palette.ink2)
                .child(link(("crumb", index), name, palette, open))
                .child("/")
        });
        div().flex().flex_wrap().gap(px(6.)).children(parts)
    }

    fn row(&self, folder: &Folder, palette: Palette, cx: &Context<Self>) -> KeyStop {
        let path = folder.path.clone();
        let open = cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.go_to(Some(path.clone()), cx);
        });
        let icon = svg()
            .path(Icon::Folder.path())
            .size(px(16.))
            .flex_none()
            .text_color(palette.ink3);
        let facts = owners_line(&folder.owners).unwrap_or_else(|| holds(folder.counts));
        let row = div()
            .id(folder.path.clone())
            .role(Role::Button)
            .aria_label(format!("{}, {facts}", folder.name))
            .h(px(36.))
            .px(px(10.))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .cursor_pointer()
            .hover(|row| row.bg(palette.up))
            .on_click(open)
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(folder.name.clone()),
            )
            .child(
                div()
                    .flex_none()
                    .text_small()
                    .text_color(palette.ink3)
                    .child(facts),
            );
        key_stop(row, LIST_RADIUS, palette).ring_inside()
    }
}

impl Render for FolderBrowser {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let problem = self.problem.clone();
        let problem = problem.map(|problem| alert(problem, palette));
        let Some(page) = &self.page else {
            return div().h(px(LIST_HEIGHT)).children(problem);
        };
        let rows: Vec<_> = page
            .folders
            .iter()
            .map(|folder| self.row(folder, palette, cx))
            .collect();
        let is_empty = rows.is_empty();
        let list = div()
            .id("folders")
            .role(Role::Group)
            .aria_label("Folders")
            .h(px(LIST_HEIGHT))
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .track_scroll(&self.rows)
            .rounded(px(LIST_RADIUS))
            .border_1()
            .border_color(palette.line)
            .children(rows)
            .when(is_empty, |list| {
                list.child(hint("No folders in here.", palette).p(px(12.)))
            });
        // The place above the drives holds nothing of its own.
        let here = self.folder().map(|page| {
            let counts = holds(page.here.counts);
            owners_line(&page.here.owners)
                .map_or(counts.clone(), |owner| format!("{counts}. {owner}."))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(self.crumbs(page, palette, cx))
            .child(list)
            .children(here.map(|text| hint(format!("This folder: {text}"), palette)))
            .children(problem)
    }
}

/// Which library has a folder already, or something in it.
fn owners_line(owners: &FolderOwners) -> Option<String> {
    if let Some(library) = &owners.library {
        return Some(format!("Already in {}", library.name));
    }
    let has_any = !owners.holds.is_empty();
    has_any.then(|| format!("Partly in {}", owners.holds.join(", ")))
}
