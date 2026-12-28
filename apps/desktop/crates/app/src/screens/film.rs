use super::{
    NamingRequest, PlayRequest, ScreenEvent, ask,
    browse::{Sources, TILE_GAP},
    hero::{self, Hero},
    page_frame::page_frame,
    problem,
};
use crate::{
    controls::{
        Artwork, Column, Scroller, Shape, TextTable, Tile, button, cell, control_cell, heading,
        link, main_button, said,
    },
    icons::Icon,
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, EventEmitter, IntoElement, Render, Role, ScrollHandle,
    SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use lms_api::{Error, FileDetails, FilmPage};
use lms_library::{FileToName, Fit, Shelf, Title, more_in_genre, words};

const SMALLEST_RELATED: f32 = 148.0;

/// One film or video: its story, its files and more of its kind.
pub struct FilmScreen {
    sources: Sources,
    /// Known from the list, so the page has something to show at once.
    title: Title,
    back_to: SharedString,
    page: Option<Result<FilmPage, Error>>,
    loading: Option<Task<()>>,
    scroller: Scroller,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for FilmScreen {}

impl FilmScreen {
    pub fn new(
        title: Title,
        back_to: SharedString,
        sources: Sources,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![
            cx.observe(&sources.pictures, |_, _, cx| cx.notify()),
            // Something may have been watched, replaced or named meanwhile.
            cx.subscribe(&sources.catalogue, |this, _, _, cx| {
                this.take_title(cx);
                this.load(cx);
            }),
        ];
        let mut screen = Self {
            sources,
            title,
            back_to,
            page: None,
            loading: None,
            scroller: Scroller::new(ScrollHandle::new()),
            _subscriptions: subscriptions,
        };
        screen.load(cx);
        screen
    }

    pub fn name(&self) -> &str {
        &self.title.name
    }

    pub fn palette(&self, cx: &App) -> Palette {
        hero::page_palette(&self.title, &self.sources, cx)
    }

    pub fn backdrop(&self, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        if self.upright().is_some() {
            return None;
        }
        let address = self.film().and_then(|film| film.backdrop.as_deref());
        let palette = self.palette(cx);
        let scrolled = self.scroller.position();
        hero::backdrop(
            &self.sources.pictures,
            address,
            scrolled,
            palette,
            window,
            cx,
        )
    }

    /// The shape of a video that is no wider than high. Behind the title little of it would show.
    fn upright(&self) -> Option<f32> {
        self.title.aspect.filter(|aspect| *aspect <= 1.0)
    }

    fn film(&self) -> Option<&FilmPage> {
        self.page.as_ref()?.as_ref().ok()
    }

    /// Takes up what changed. A video may have become a film, or the episode of a show, which
    /// this page can't show.
    fn take_title(&mut self, cx: &mut Context<Self>) {
        let shelves = self.sources.catalogue.read(cx).shelves();
        let Some(title) = shelves.find_anywhere(&self.title.id).cloned() else {
            return;
        };
        if title.shelf == Shelf::Shows {
            cx.emit(ScreenEvent::Gone);
        } else {
            self.title = title;
        }
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let id = self.title.id.clone();
        let session = self.sources.session.clone();
        let answer = session.update(cx, |session, cx| session.request(move |c| c.film(&id), cx));
        self.loading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| {
                // A page that is already shown stays when asking again fails.
                if answer.is_ok() || this.film().is_none() {
                    this.page = Some(answer);
                }
                cx.emit(ScreenEvent::Ready);
                cx.notify();
            })
            .ok();
        }));
    }

    fn hero(&self, window: &Window, cx: &mut Context<Self>) -> Hero {
        let palette = self.palette(cx);
        let known = || {
            words::joined([
                self.title.year.map(|year| year.to_string()),
                self.title.duration_sec.map(words::length),
                Some(self.title.by.clone()),
            ])
        };
        let line = match self.title.shelf {
            Shelf::Videos => self.title.caption.clone(),
            _ => self.film().map_or_else(known, words::film_line),
        };
        let mut actions = Vec::new();
        if let Some(film) = self.film() {
            let left = words::time_left(film.progress);
            let label = if left.is_some() {
                "Resume in Halo"
            } else {
                "Play in Halo"
            };
            // The first file is the largest.
            let file_id = film.files.first().map(|file| file.id.clone());
            let play = play_film(film.play_id.clone(), file_id, cx);
            let play = main_button(label, palette, play).icon(Icon::Play).large();
            actions.push(play.into_any_element());
            actions.extend(self.wrong_title(film, palette, cx));
            actions.extend(left.map(|left| {
                let left = div().ml(px(8.)).text_color(palette.ink3).child(said(left));
                left.into_any_element()
            }));
        }
        let upright = self.upright().map(|aspect| {
            Artwork::new(
                &self.sources.pictures,
                self.title.picture.clone(),
                self.title.name.clone(),
                Shape::Own(aspect),
                hero::upright_width(aspect, window),
                palette,
            )
        });
        Hero {
            back_to: self.back_to.clone(),
            name: self.title.name.clone(),
            line,
            overview: self.film().and_then(|film| film.overview.clone()),
            actions,
            upright,
        }
    }

    /// Only the owner of the server can say what a file is.
    fn wrong_title(
        &self,
        film: &FilmPage,
        palette: Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let is_video = self.title.shelf == Shelf::Videos;
        // In a library of videos there is no other title to find.
        if is_video && film.find_as.is_none() {
            return None;
        }
        let account = self.sources.session.read(cx).account()?;
        let file = FileToName::of_film(film).filter(|_| account.me.is_owner())?;
        let name = ask(ScreenEvent::Name(NamingRequest { file, queue: None }), cx);
        let label = if is_video {
            "Find title"
        } else {
            "Wrong title?"
        };
        let name = button(label, palette, name).large();
        Some(name.into_any_element())
    }

    fn files(&self, film: &FilmPage, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let has_several = film.files.len() > 1;
        let table = TextTable {
            columns: [
                Column::Fixed(150.),
                Column::Share(1.4),
                Column::Share(1.0),
                Column::Fixed(90.),
                Column::Share(2.0),
                Column::Right(if has_several { 130. } else { 0. }),
            ],
            palette: self.palette(cx),
        };
        let mut rows = vec![
            table
                .header(["Picture", "Sound", "Subtitles", "Size", "File", ""])
                .into_any_element(),
        ];
        let last = film.files.len().saturating_sub(1);
        rows.extend(film.files.iter().enumerate().map(|(index, file)| {
            let play = has_several.then(|| {
                let play = play_film(film.play_id.clone(), Some(file.id.clone()), cx);
                let id = SharedString::from(format!("play-{}", file.id));
                link(id, "Play this one", table.palette, play).into_any_element()
            });
            let cells = file_cells(file, play, table.palette);
            table
                .row(file.id.clone().into(), cells, index == last)
                .into_any_element()
        }));
        TextTable::<6>::body("Files", Role::Table, rows)
    }

    fn related(&self, window: &Window, cx: &mut Context<Self>) -> Option<impl IntoElement + use<>> {
        let palette = self.palette(cx);
        let films = &self.sources.catalogue.read(cx).shelves().films;
        let (genre, others) = more_in_genre(films, &self.title)?;
        let view = window.viewport_size().width;
        let width = f32::from(view) - 2.0 * Layout::new(view).side;
        let fit = Fit::new(width, SMALLEST_RELATED, TILE_GAP);
        let others: Vec<Title> = others.into_iter().take(fit.columns).cloned().collect();

        let tiles: Vec<_> = others
            .into_iter()
            .map(|title| {
                let (width, name) = (fit.tile_width, title.name.clone());
                let pictures = &self.sources.pictures;
                let art =
                    Artwork::new(pictures, title.picture, name, Shape::Poster, width, palette);
                let id = title.id.clone();
                let open = cx.listener(move |_, _: &ClickEvent, _, cx| {
                    cx.emit(ScreenEvent::Open {
                        shelf: Shelf::Films,
                        id: id.clone(),
                    });
                });
                Tile::new(
                    title.id,
                    art,
                    width,
                    title.name,
                    title.caption,
                    palette,
                    open,
                )
                .tab_stop()
            })
            .collect();
        Some(
            div()
                .child(
                    heading(format!("Also in {genre}"), 2)
                        .h(px(32.))
                        .text_heading(),
                )
                .child(div().pt(px(8.)).flex().gap(px(TILE_GAP)).children(tiles)),
        )
    }
}

impl Render for FilmScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        hero::prepare_colour(&self.title, &self.sources, window, cx);
        let palette = self.palette(cx);
        let layout = Layout::new(window.viewport_size().width);
        let hero = self.hero(window, cx);
        let back = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(ScreenEvent::Back));
        let below = match &self.page {
            Some(Ok(film)) => Some(self.files(&film.clone(), cx).into_any_element()),
            Some(Err(error)) => problem(error).map(IntoElement::into_any_element),
            None => None,
        };
        let related = self.related(window, cx);

        page_frame(&self.scroller, palette, cx)
            .child(hero.render(palette, window, back))
            .child(
                div()
                    .px(px(layout.side))
                    .pt(px(36.))
                    .pb(px(48.))
                    .flex()
                    .flex_col()
                    .gap(px(36.))
                    .children(below)
                    .children(related),
            )
            .finish()
    }
}

fn play_film(
    play_id: String,
    file_id: Option<String>,
    cx: &Context<FilmScreen>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
    ask(
        ScreenEvent::Play(PlayRequest::Film { play_id, file_id }),
        cx,
    )
}

fn file_cells(
    file: &FileDetails,
    play: Option<AnyElement>,
    palette: Palette,
) -> [gpui_kit::Div; 6] {
    let plain = |text: String| cell().text_color(palette.ink2).child(said(text));
    [
        cell().child(said(file.picture.clone().unwrap_or_default())),
        plain(file.sound.join(", ")),
        plain(file.subtitles.join(", ")),
        plain(words::size(file.size_bytes)),
        // The name at the end says more than the folders before it.
        cell()
            .text_ellipsis_start()
            .text_small()
            .text_color(palette.ink3)
            .child(said(full_path(file))),
        control_cell()
            .justify_end()
            .text_color(palette.ink2)
            .children(play),
    ]
}

/// The folder is only told to the owner.
fn full_path(file: &FileDetails) -> String {
    let Some(folder) = &file.folder else {
        return file.name.clone();
    };
    let separator = if folder.contains('\\') { '\\' } else { '/' };
    format!(
        "{}{separator}{}",
        folder.trim_end_matches(separator),
        file.name
    )
}
