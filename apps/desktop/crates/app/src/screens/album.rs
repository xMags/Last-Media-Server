use super::{PlayRequest, ScreenEvent, ask, browse::Sources, page_frame::page_frame, problem};
use crate::{
    controls::{
        Artwork, CELL_SIDE, Column, Scroller, Shape, TextTable, back_link, cell, heading,
        main_button, said, spoken_line,
    },
    icons::Icon,
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{
    App, ClickEvent, Context, EventEmitter, FontWeight, IntoElement, Render, Role, ScrollHandle,
    SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use lms_api::{AlbumPage, Error, Track};
use lms_library::{Title, words};

const COVER_SHARE: f32 = 0.34;
const LARGEST_COVER: f32 = 380.0;
const NARROW_COVER: f32 = 260.0;

/// One album: its cover and its songs.
pub struct AlbumScreen {
    sources: Sources,
    title: Title,
    back_to: SharedString,
    page: Option<Result<AlbumPage, Error>>,
    loading: Option<Task<()>>,
    scroller: Scroller,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for AlbumScreen {}

impl AlbumScreen {
    pub fn new(
        title: Title,
        back_to: SharedString,
        sources: Sources,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = vec![
            cx.observe(&sources.pictures, |_, _, cx| cx.notify()),
            cx.subscribe(&sources.catalogue, |this, _, _, cx| this.load(cx)),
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

    /// Follows the theme, on the colour of the cover once that is known.
    pub fn palette(&self, cx: &App) -> Palette {
        let palette = Palette::of(cx);
        let pictures = self.sources.pictures.read(cx);
        let colour = self
            .title
            .picture
            .as_ref()
            .and_then(|cover| pictures.colour(cover));
        colour.map_or(palette, |colour| {
            palette.on(colour.album_page(palette.is_dark))
        })
    }

    fn album(&self) -> Option<&AlbumPage> {
        self.page.as_ref()?.as_ref().ok()
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let id = self.title.id.clone();
        let session = self.sources.session.clone();
        let answer = session.update(cx, |session, cx| session.request(move |c| c.album(&id), cx));
        self.loading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| {
                if answer.is_ok() || this.album().is_none() {
                    this.page = Some(answer);
                }
                cx.emit(ScreenEvent::Ready);
                cx.notify();
            })
            .ok();
        }));
    }

    fn about(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = self.palette(cx);
        let line = words::joined([
            self.title.year.map(|year| year.to_string()),
            self.title.duration_sec.map(words::length),
            self.title.format.clone(),
        ]);
        let play = main_button("Play in Last Music Player", palette, self.play(None, cx));

        div()
            .child(heading(self.title.name.clone(), 1).text_album_title())
            .child(
                div()
                    .mt(px(6.))
                    .text_size(px(16.))
                    .line_height(px(24.))
                    .child(said(self.title.by.clone())),
            )
            .child(div().mt(px(2.)).text_color(palette.ink3).child(said(line)))
            .child(
                div()
                    .pt(px(20.))
                    .pb(px(24.))
                    .flex()
                    .child(play.icon(Icon::Play).large()),
            )
    }

    fn tracks(&self, album: &AlbumPage, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let palette = self.palette(cx);
        let has_discs = album.discs.len() > 1;
        let table = TextTable {
            columns: [Column::Fixed(48.), Column::Share(1.0), Column::Right(80.)],
            palette,
        };
        let mut rows = Vec::new();
        for disc in &album.discs {
            if has_discs {
                let name = heading(format!("Disc {}", disc.number), 2)
                    .px(px(CELL_SIDE))
                    .pt(px(16.))
                    .pb(px(8.))
                    .font_weight(FontWeight::SEMIBOLD);
                rows.push(name.into_any_element());
            }
            let last = disc.tracks.len().saturating_sub(1);
            for (index, track) in disc.tracks.iter().enumerate() {
                let row = table.button_row(
                    track.id.clone().into(),
                    track_label(track),
                    track_cells(track, palette),
                    index == last,
                    self.play(Some(track.id.clone()), cx),
                );
                rows.push(row.into_any_element());
            }
        }
        TextTable::<3>::body("Songs", Role::Group, rows)
    }

    fn play(
        &self,
        track_id: Option<String>,
        cx: &Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
        let id = self.title.id.clone();
        ask(ScreenEvent::Play(PlayRequest::Album { id, track_id }), cx)
    }
}

impl Render for AlbumScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = self.palette(cx);
        let view = window.viewport_size().width;
        let layout = Layout::new(view);
        let width = f32::from(view) - 2.0 * layout.side;
        let cover_width = if layout.is_narrow {
            NARROW_COVER
        } else {
            (width * COVER_SHARE).min(LARGEST_COVER).round()
        };
        let cover = Artwork::new(
            &self.sources.pictures,
            self.title.picture.clone(),
            self.title.name.clone(),
            Shape::Cover,
            cover_width,
            palette,
        );
        let songs = match self.page.clone() {
            Some(Ok(album)) => Some(self.tracks(&album, cx).into_any_element()),
            Some(Err(error)) => problem(&error).map(IntoElement::into_any_element),
            None => None,
        };
        let back = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(ScreenEvent::Back));
        let right = div()
            .flex_1()
            .min_w_0()
            .child(self.about(cx))
            .children(songs);

        page_frame(&self.scroller, palette, cx)
            .child(div().px(px(layout.side)).pt(px(4.)).flex().child(back_link(
                self.back_to.clone(),
                palette,
                back,
            )))
            .child(
                div()
                    .px(px(layout.side))
                    .pt(px(8.))
                    .pb(px(48.))
                    .flex()
                    .items_start()
                    .map(|row| {
                        if layout.is_narrow {
                            row.flex_col().gap(px(24.))
                        } else {
                            row.gap(px(48.))
                        }
                    })
                    .child(cover.shadow())
                    .child(right.when(layout.is_narrow, |right| right.w_full().flex_none())),
            )
            .finish()
    }
}

/// `Play 3, Name, Artist, 4:05`.
fn track_label(track: &Track) -> String {
    let number = track.number.map(|number| number.to_string());
    let length = track.duration_sec.map(words::clip_length);
    let artist = track.artist.as_deref().unwrap_or_default();
    let line = spoken_line([
        number.as_deref().unwrap_or_default(),
        &track.name,
        artist,
        length.as_deref().unwrap_or_default(),
    ]);
    format!("Play {line}")
}

fn track_cells(track: &Track, palette: Palette) -> [gpui_kit::Div; 3] {
    let number = track
        .number
        .map(|number| number.to_string())
        .unwrap_or_default();
    let length = track
        .duration_sec
        .map(words::clip_length)
        .unwrap_or_default();
    let artist = track.artist.clone();
    [
        cell().text_color(palette.ink3).child(number),
        cell()
            .flex()
            .gap(px(10.))
            .child(track.name.clone())
            .children(artist.map(|artist| div().text_color(palette.ink3).truncate().child(artist))),
        cell().text_color(palette.ink2).child(length),
    ]
}
