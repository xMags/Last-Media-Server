//! The lines of a library page: what is being watched, the heading, and the rows below.

use super::{
    Browse,
    list::{self, ListColumns},
    plan::{Line, Plan, TILE_GAP},
};
use crate::{
    controls::{
        Artwork, Shape, SizeSlider, Tile, announcement, button, heading, icon_button, link,
        main_button, said,
    },
    icons::Icon,
    screens::ScreenEvent,
    state::PictureSize,
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, IntoElement, SharedString, Window, div, prelude::*, px,
};
use lms_library::{Sort, Spot, Title, scan_line, words};
use std::ops::Range;

/// Rows below the visible ones whose pictures are fetched ahead.
const ROWS_AHEAD: usize = 2;

impl Browse {
    pub(super) fn render_lines(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let plan = self.plan(window, cx);
        let layout = Layout::new(window.viewport_size().width);
        // The list also asks for its first line alone, to measure it.
        if range.len() > 1 {
            self.prepare_ahead(&plan, range.end, window, cx);
        }
        let is_here = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let spot = self.spot(&plan, cx).filter(|_| is_here);

        range
            .map(|index| {
                let line = match plan.line(index) {
                    Line::Space => div().into_any_element(),
                    Line::Watching => self.watching_row(&plan, spot, cx).into_any_element(),
                    Line::Heading => self.heading(layout, cx).into_any_element(),
                    Line::ListHeader => self
                        .list_header(ListColumns::new(&plan), cx)
                        .into_any_element(),
                    Line::Notice => self.notice(cx),
                    Line::Titles(row) => self.titles_row(&plan, row, spot, cx),
                };
                div()
                    .size_full()
                    .px(px(layout.side))
                    .child(line)
                    .into_any_element()
            })
            .collect()
    }

    fn titles_row(
        &self,
        plan: &Plan,
        row: usize,
        spot: Option<Spot>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let is_focused = |position| spot.is_some_and(|spot| spot == plan.spot_of(position));
        if self.is_list(cx) {
            let title = self.title_at(row, cx).cloned();
            let title = title
                .map(|title| list::row(self, &title, ListColumns::new(plan), is_focused(row), cx));
            return div().children(title).into_any_element();
        }

        let titles: Vec<_> = plan
            .titles_in(row)
            .filter_map(|position| Some((position, self.title_at(position, cx)?.clone())))
            .collect();
        let tiles: Vec<_> = titles
            .into_iter()
            .map(|(position, title)| {
                self.title_tile(plan.picture(position), title, cx)
                    .focused(is_focused(position))
            })
            .collect();
        div()
            .flex()
            .gap(px(TILE_GAP))
            .children(tiles)
            .into_any_element()
    }

    fn title_tile(
        &self,
        (width, shape): (f32, Shape),
        title: Title,
        cx: &mut Context<Self>,
    ) -> Tile {
        let palette = Palette::of(cx);
        let artwork = Artwork::new(
            &self.pictures,
            title.picture,
            title.name.clone(),
            shape,
            width,
            palette,
        );
        let id = title.id.clone();
        let open = cx.listener(move |this, _, _, cx| this.open(id.clone(), cx));
        Tile::new(
            title.id,
            artwork.shadow(),
            width,
            title.name,
            title.caption,
            palette,
            open,
        )
    }

    fn watching_row(
        &self,
        plan: &Plan,
        spot: Option<Spot>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        let width = plan.cards.tile_width;
        let items: Vec<_> = self
            .watching(cx)
            .iter()
            .take(plan.shown_cards())
            .cloned()
            .collect();
        let cards = items.into_iter().enumerate().map(|(column, item)| {
            let progress = item.progress.filter(|p| !p.watched && p.position_sec > 0.0);
            let artwork = Artwork::new(
                &self.pictures,
                item.picture.clone(),
                item.name.clone(),
                Shape::Wide,
                width,
                palette,
            )
            .whole(item.is_video);
            let id = format!("watching-{}", item.title_id);
            let (name, line) = (item.name.clone(), words::watching_line(&item));
            let resume = cx.listener(move |this, _, _, cx| this.resume(&item, cx));
            Tile::new(id, artwork, width, name, line, palette, resume)
                .progress(progress.map(|p| (p.position_sec / p.duration_sec) as f32))
                .focused(spot == Some(Spot { row: 0, column }))
        });
        let cards: Vec<_> = cards.collect();

        div()
            .child(heading("Continue watching", 2).h(px(32.)).text_heading())
            .child(div().pt(px(8.)).flex().gap(px(TILE_GAP)).children(cards))
    }

    fn heading(&self, layout: Layout, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        let titles = self.catalogue.read(cx).shelves().on(self.shelf);
        let is_search = !self.arranged.query.is_blank();
        let name: SharedString = if is_search {
            "Results".into()
        } else {
            format!("All {}", self.shelf.holds()).into()
        };
        let total = words::count(titles.len());
        let tally = if is_search {
            format!("{} of {total}", words::count(self.arranged.order.len()))
        } else {
            let bytes = titles.iter().map(|title| title.size_bytes).sum();
            let sum = format!("{total} · {}", words::size(bytes));
            self.scan_line(cx).unwrap_or(sum)
        };
        let has_titles = !titles.is_empty();
        let unnamed = (!is_search).then(|| self.unnamed_link(cx)).flatten();

        div()
            .h(px(32.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(heading(name, 1).flex_none().text_heading())
            .when(has_titles, |row| {
                row.child(
                    div()
                        .flex_none()
                        .text_color(palette.ink3)
                        .child(said(tally)),
                )
            })
            .children(unnamed)
            .when(has_titles, |row| {
                row.child(div().flex_1())
                    .child(self.view_controls(layout, cx))
            })
    }

    /// What a scan is doing. Only the owner is told.
    fn scan_line(&self, cx: &Context<Self>) -> Option<String> {
        scan_line(self.owned.libraries.read(cx).value().into_iter().flatten())
    }

    fn unnamed_link(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let files = self.unnamed.read(cx).count(self.shelf);
        if files == 0 {
            return None;
        }
        let palette = Palette::of(cx);
        let text = words::files_need_a_name(files);
        let open = cx.listener(|this, _: &ClickEvent, _, cx| this.name_files(cx));
        Some(
            link("unnamed", text, palette, open)
                .flex_none()
                .text_color(palette.warn)
                .into_any_element(),
        )
    }

    fn view_controls(&self, layout: Layout, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        let is_list = self.is_list(cx);
        let sort = Sort::on(self.shelf)
            .iter()
            .position(|sort| *sort == self.arranged.sort)
            .unwrap_or(0);
        self.sort_menu
            .update(cx, |menu, _| menu.show(sort, palette));
        let slider = SizeSlider {
            state: self.size_slider.clone(),
            focus: self.slider_focus.clone(),
            palette,
        };
        let set_list = |list: bool| {
            cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                this.scroller.jump_to(0.0);
                this.change_view(|view| view.list = list, cx);
            })
        };

        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .child(self.sort_menu.clone())
            .when(!is_list && !layout.is_narrow, |row| row.child(slider))
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .child(icon_button(
                        "Posters",
                        Icon::Posters,
                        !is_list,
                        palette,
                        set_list(false),
                    ))
                    .child(icon_button(
                        "List",
                        Icon::List,
                        is_list,
                        palette,
                        set_list(true),
                    )),
            )
    }

    pub(super) fn list_header(
        &self,
        columns: ListColumns,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        list::header(self.shelf, self.arranged.sort, columns, cx)
    }

    fn notice(&self, cx: &mut Context<Self>) -> AnyElement {
        let palette = Palette::of(cx);
        let place = div()
            .pt(px(72.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.))
            .text_center()
            .text_color(palette.ink2);
        let catalogue = self.catalogue.read(cx);

        if let Some(problem) = catalogue.problem() {
            let retry = cx.listener(|this, _: &ClickEvent, _, cx| {
                this.catalogue
                    .update(cx, |catalogue, cx| catalogue.refresh(cx));
            });
            let text = problem.to_string();
            return place
                .child(said(text))
                .child(button("Try again", palette, retry))
                .into_any_element();
        }
        if !catalogue.is_loaded() {
            return div().into_any_element();
        }
        if !self.arranged.query.is_blank() {
            let typed = self.search.read(cx).value();
            let text = format!("Nothing here matches “{}”.", typed.trim());
            return place.child(announcement(text)).into_any_element();
        }

        let account = self.session.read(cx).account();
        let is_owner = account.is_some_and(|account| account.me.is_owner());
        let scan = self.scan_line(cx);
        // While the first scan runs there is nothing to add yet.
        let can_add = is_owner && scan.is_none();
        let add = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(ScreenEvent::AddFolder));
        place
            .child(said(format!("No {} yet.", self.shelf.holds())))
            .children(scan.map(said))
            .when(can_add, |notice| {
                notice.child(main_button("Add folder", palette, add))
            })
            .into_any_element()
    }

    fn prepare_ahead(&self, plan: &Plan, end: usize, window: &Window, cx: &mut Context<Self>) {
        if self.is_list(cx) {
            return;
        }
        let pictures: Vec<_> = (end..end + ROWS_AHEAD)
            .filter_map(|line| match plan.line(line) {
                Line::Titles(row) => Some(plan.titles_in(row)),
                _ => None,
            })
            .flatten()
            .filter_map(|position| {
                let address = self.title_at(position, cx)?.picture.clone()?;
                let (width, shape) = plan.picture(position);
                let size = PictureSize::new(width, shape.height(width), window.scale_factor());
                Some((address, size))
            })
            .collect();
        self.pictures.update(cx, |store, _| {
            for (address, size) in pictures {
                store.prepare(&address, size);
            }
        });
    }
}
