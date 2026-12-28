use super::{NamingScreen, Results};
use crate::{
    controls::{
        Artwork, Shape, Tile, alert, announcement, back_link, button, field, heading, link,
        main_button, said,
    },
    screens::{ScreenEvent, browse::TILE_GAP, page_frame::page_frame},
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, IntoElement, Render, SharedString, Stateful, Window, div,
    prelude::*, px,
};
use lms_api::{Candidate, TitleKind};
use lms_library::{Fit, KnownTitle, words};
use std::time::Duration;

const WIDTH: f32 = 880.0;
const SMALLEST_POSTER: f32 = 150.0;
const TITLE_FIELD: f32 = 300.0;
const NUMBER_FIELD: f32 = 88.0;

impl Render for NamingScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let view = window.viewport_size().width;
        let layout = Layout::new(view);
        let width = (f32::from(view) - 2.0 * layout.side).min(WIDTH);
        let back = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(ScreenEvent::Back));
        let question = match self.file.known_title.clone() {
            Some(show) => self.episode_question(&show, window, cx),
            None => self.title_question(width, window, cx),
        };
        let column = div()
            .w(px(width))
            .mx_auto()
            .pt(px(28.))
            .pb(px(48.))
            .child(self.file_heading(palette, cx))
            .child(question);

        page_frame(&self.scroller, palette, cx)
            .child(
                div()
                    .px(px(layout.side))
                    .pt(px(4.))
                    .child(back_link(self.back_to.clone(), palette, back))
                    .child(column),
            )
            .finish()
    }
}

impl NamingScreen {
    fn file_heading(&self, palette: Palette, cx: &Context<Self>) -> Div {
        let above = match self.queue {
            Some(shelf) => words::files_need_a_name(self.sources.unnamed.read(cx).count(shelf)),
            // The page it was opened from is that of the title.
            None => format!("Now called {}", self.back_to),
        };
        let size = Some(words::size(self.file.size_bytes));
        let place = words::joined([self.file.folder.clone(), size]);
        div()
            .child(div().text_color(palette.ink3).child(said(above)))
            .child(
                heading(self.file.name.clone(), 1)
                    .py(px(4.))
                    .text_file_name(),
            )
            .child(
                div()
                    .text_small()
                    .text_color(palette.ink3)
                    .child(said(place)),
            )
    }

    fn title_question(&self, width: f32, window: &Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let is_show = self.file.kind == TitleKind::Show;
        let title_field = field(
            "Another title, or an IMDb ID",
            &self.title,
            palette,
            window,
            cx,
        );
        let title_field = div().w(px(TITLE_FIELD)).child(title_field);
        let numbers = is_show.then(|| self.number_fields(window, cx));

        question("Which one is it?")
            .child(self.choices(width, cx))
            .child(
                div()
                    .pt(px(32.))
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .gap(px(12.))
                    .child(title_field)
                    .children(numbers)
                    .child(div().flex_1())
                    .children(self.other_actions(cx)),
            )
            .children(self.problem_line(palette))
    }

    /// Asks for the episode alone, when that is all the server is missing.
    fn episode_question(&self, show: &KnownTitle, window: &Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let save = cx.listener(|this, _: &ClickEvent, window, cx| this.choose_known(window, cx));
        let other = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.choose_other_show(window, cx);
        });
        question(format!("Which episode of {} is it?", show.name))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_end()
                    .gap(px(12.))
                    .child(self.number_fields(window, cx))
                    .child(main_button("Save", palette, save).disabled(self.is_busy(cx)))
                    .child(div().flex_1())
                    .children(self.other_actions(cx)),
            )
            .children(self.problem_line(palette))
            .child(
                div()
                    .pt(px(16.))
                    .flex()
                    .text_color(palette.ink2)
                    .child(link("other-show", "It's another show", palette, other)),
            )
    }

    fn number_fields(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let season = field("Season", &self.season, palette, window, cx).into_any_element();
        let episode = field("Episode", &self.episode, palette, window, cx).into_any_element();
        let fields = [season, episode].map(|field| div().w(px(NUMBER_FIELD)).child(field));
        div().flex().gap(px(12.)).children(fields)
    }

    /// Only for a file that waits for a name. A wrong title is left by going back.
    fn other_actions(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.queue?;
        let palette = Palette::of(cx);
        let ignore = cx.listener(|this, _: &ClickEvent, _, cx| this.ignore(cx));
        let skip = cx.listener(|this, _: &ClickEvent, window, cx| this.go_on(window, cx));
        let (is_busy, is_saving) = (self.is_busy(cx), self.saying.is_some());
        Some(
            div()
                .flex()
                .gap(px(8.))
                .child(button("Ignore this file", palette, ignore).disabled(is_busy))
                .child(button("Skip for now", palette, skip).disabled(is_saving)),
        )
    }

    fn problem_line(&self, palette: Palette) -> Option<Stateful<Div>> {
        let problem = self.problem.clone()?;
        Some(alert(problem, palette).pt(px(12.)))
    }

    /// One row, always as high as with posters, so the field below stays where it is while
    /// typing. A better title or an ID finds what isn't in it.
    fn choices(&self, width: f32, cx: &mut Context<Self>) -> Div {
        let fit = Fit::new(width, SMALLEST_POSTER, TILE_GAP);
        let place = div().h(px(Tile::height(Shape::Poster, fit.tile_width)));

        match &self.results {
            Results::Searching => place,
            Results::Id(id) => place.child(self.typed_id(id, cx)),
            Results::Failed(error) => place.child(self.failed_search(error.to_string(), cx)),
            Results::Found { words, candidates } if candidates.is_empty() => {
                let text = format!(
                    "Nothing found for “{words}”. Try a shorter title, or the title's IMDb ID."
                );
                place
                    .text_color(Palette::of(cx).ink2)
                    .child(announcement(text))
            }
            Results::Found { candidates, .. } => {
                let shown = candidates.iter().take(fit.columns);
                let shown: Vec<_> = shown.cloned().collect();
                let tiles: Vec<_> = shown
                    .into_iter()
                    .map(|candidate| self.candidate_tile(candidate, fit.tile_width, cx))
                    .collect();
                let is_busy = self.is_busy(cx);
                place
                    .flex()
                    .gap(px(TILE_GAP))
                    .when(is_busy, |choices| choices.opacity(0.5))
                    .children(tiles)
            }
        }
    }

    fn candidate_tile(
        &self,
        candidate: Candidate,
        width: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        let Candidate {
            imdb_id,
            name,
            year,
            picture,
        } = candidate;
        let pictures = &self.sources.pictures;
        let artwork = Artwork::new(
            pictures,
            picture,
            name.clone(),
            Shape::Poster,
            width,
            palette,
        );
        let year = year.map(|year| year.to_string()).unwrap_or_default();
        let (id, title) = (imdb_id.clone(), name.clone());
        let choose = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.choose(id.clone(), Some(&title), window, cx);
        });
        Tile::new(
            imdb_id,
            artwork.shadow(),
            width,
            name,
            year,
            palette,
            choose,
        )
        .tab_stop()
    }

    fn typed_id(&self, id: &str, cx: &mut Context<Self>) -> AnyElement {
        let choose = cx.listener(|this, _: &ClickEvent, window, cx| this.choose_id(window, cx));
        let label = format!("Use {id}");
        let choose = main_button(label, Palette::of(cx), choose).disabled(self.is_busy(cx));
        div().flex().child(choose).into_any_element()
    }

    fn failed_search(&self, problem: String, cx: &mut Context<Self>) -> AnyElement {
        let palette = Palette::of(cx);
        let retry = cx.listener(|this, _: &ClickEvent, _, cx| {
            this.search_after(Duration::ZERO, cx);
        });
        div()
            .flex()
            .flex_col()
            .items_start()
            .gap(px(16.))
            .text_color(palette.ink2)
            .child(said(problem))
            .child(button("Try again", palette, retry))
            .into_any_element()
    }
}

fn question(text: impl Into<SharedString>) -> Div {
    div().child(heading(text, 2).pt(px(32.)).pb(px(14.)).text_heading())
}
