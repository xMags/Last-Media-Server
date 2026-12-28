use super::{
    PlayRequest, ScreenEvent, ask,
    browse::Sources,
    hero::{self, Hero},
    page_frame::page_frame,
    problem,
};
use crate::{
    controls::{
        ChoiceBar, Chosen, Column, Menu, Scroller, TextTable, cell, main_button, said, spoken_line,
    },
    icons::Icon,
    theme::{Layout, Palette},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Entity, EventEmitter, FontWeight, IntoElement, Render,
    Role, ScrollHandle, SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use lms_api::{Episode, Error, ShowPage};
use lms_library::{EpisodeRow, EpisodeState, Title, episode_rows, season_name, words};

/// With more seasons than this a menu takes less room than a bar.
const MOST_SEASONS_IN_BAR: usize = 6;

/// One show: its story and its episodes, season by season.
pub struct ShowScreen {
    sources: Sources,
    title: Title,
    back_to: SharedString,
    page: Option<Result<ShowPage, Error>>,
    /// The position of the season shown, once there is one.
    season: Option<usize>,
    season_menu: Option<Entity<Menu>>,
    loading: Option<Task<()>>,
    scroller: Scroller,
    subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for ShowScreen {}

impl ShowScreen {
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
            season: None,
            season_menu: None,
            loading: None,
            scroller: Scroller::new(ScrollHandle::new()),
            subscriptions,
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
        let address = self.show().and_then(|show| show.backdrop.as_deref());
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

    fn show(&self) -> Option<&ShowPage> {
        self.page.as_ref()?.as_ref().ok()
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        let id = self.title.id.clone();
        let session = self.sources.session.clone();
        let answer = session.update(cx, |session, cx| session.request(move |c| c.show(&id), cx));
        self.loading = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            this.update(cx, |this, cx| {
                if answer.is_ok() || this.show().is_none() {
                    this.page = Some(answer);
                    this.choose_first_season(cx);
                }
                cx.emit(ScreenEvent::Ready);
                cx.notify();
            })
            .ok();
        }));
    }

    /// Opens on the season the person is in. Later answers keep the one that was picked.
    fn choose_first_season(&mut self, cx: &mut Context<Self>) {
        let Some(show) = self.show() else {
            return;
        };
        let last = show.seasons.len().saturating_sub(1);
        let current = show.next.and_then(|next| {
            show.seasons
                .iter()
                .position(|season| season.number == next.season)
        });
        let season = self.season.unwrap_or(current.unwrap_or(0)).min(last);
        let names: Vec<_> = show
            .seasons
            .iter()
            .map(|season| season_name(season.number))
            .collect();

        self.season = Some(season);
        self.season_menu = None;
        if names.len() > MOST_SEASONS_IN_BAR {
            let menu = cx.new(|cx| Menu::new("Season", names, season, cx));
            self.subscriptions
                .push(cx.subscribe(&menu, |this, _, Chosen(index), cx| {
                    this.season = Some(*index);
                    cx.notify();
                }));
            self.season_menu = Some(menu);
        }
    }

    fn next_episode<'a>(&self, show: &'a ShowPage) -> Option<(u32, &'a Episode)> {
        let next = show.next?;
        let season = show
            .seasons
            .iter()
            .find(|season| season.number == next.season)?;
        let episode = season
            .episodes
            .iter()
            .find(|episode| episode.number == next.episode)?;
        Some((season.number, episode))
    }

    fn hero(&self, cx: &mut Context<Self>) -> Hero {
        let palette = self.palette(cx);
        let known = || {
            words::joined([
                self.title.year.map(|year| year.to_string()),
                Some(self.title.by.clone()),
                Some(self.title.caption.clone()),
            ])
        };
        let mut actions = Vec::new();
        if let Some(show) = self.show()
            && let Some((season, episode)) = self.next_episode(show)
        {
            let left = words::time_left(episode.progress);
            let label = if left.is_some() {
                "Resume in Halo"
            } else {
                "Play in Halo"
            };
            let play = play_episode(episode, cx);
            let play = main_button(label, palette, play).icon(Icon::Play).large();
            let which = words::episode_label(season, episode.number, show.seasons.len() > 1);
            let about = words::joined([Some(which), left]);
            let about = div().ml(px(8.)).text_color(palette.ink3).child(said(about));
            actions = vec![play.into_any_element(), about.into_any_element()];
        }
        Hero {
            back_to: self.back_to.clone(),
            name: self.title.name.clone(),
            line: self.show().map_or_else(known, words::show_line),
            overview: self.show().and_then(|show| show.overview.clone()),
            actions,
            upright: None,
        }
    }

    fn seasons(&self, show: &ShowPage, cx: &mut Context<Self>) -> Option<AnyElement> {
        let palette = self.palette(cx);
        let chosen = self.season?;
        if show.seasons.len() < 2 {
            return None;
        }
        if let Some(menu) = &self.season_menu {
            menu.update(cx, |menu, _| menu.show(chosen, palette));
            return Some(div().flex().child(menu.clone()).into_any_element());
        }
        let names = show.seasons.iter().map(|season| season_name(season.number));
        let this = cx.entity();
        let bar = ChoiceBar::new("Season", names, chosen, palette, move |index, _, cx| {
            this.update(cx, |this, cx| {
                this.season = Some(index);
                cx.notify();
            });
        });
        Some(div().flex().child(bar).into_any_element())
    }

    fn episodes(
        &self,
        show: &ShowPage,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let season = show.seasons.get(self.season?)?;
        let table = TextTable {
            columns: [
                Column::Fixed(76.),
                Column::Share(1.0),
                Column::Right(130.),
                Column::Right(110.),
            ],
            palette: self.palette(cx),
        };
        let rows = episode_rows(season, show.next);
        let last = rows.len().saturating_sub(1);
        let rows = rows
            .iter()
            .enumerate()
            .map(|(index, row)| episode_line(&table, row, index == last, cx));
        Some(TextTable::<4>::body(
            "Episodes",
            Role::Group,
            rows.collect(),
        ))
    }
}

impl Render for ShowScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        hero::prepare_colour(&self.title, &self.sources, window, cx);
        let palette = self.palette(cx);
        let layout = Layout::new(window.viewport_size().width);
        let hero = self.hero(cx);
        let back = cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(ScreenEvent::Back));
        let below = div()
            .px(px(layout.side))
            .pt(px(36.))
            .pb(px(48.))
            .flex()
            .flex_col();
        let below = match self.page.clone() {
            Some(Ok(show)) => below
                .gap(px(12.))
                .children(self.seasons(&show, cx))
                .children(self.episodes(&show, cx)),
            Some(Err(error)) => below.children(problem(&error)),
            None => below,
        };

        page_frame(&self.scroller, palette, cx)
            .child(hero.render(palette, window, back))
            .child(below)
            .finish()
    }
}

fn episode_line(
    table: &TextTable<4>,
    row: &EpisodeRow,
    is_last: bool,
    cx: &mut Context<ShowScreen>,
) -> AnyElement {
    let palette = table.palette;
    let number = cell().text_color(palette.ink3).child(row.numbers());
    let EpisodeRow::Held { episode, state } = row else {
        let name = cell().text_color(palette.ink3).child(row.name());
        let id = format!("missing-{}", row.numbers());
        let label = spoken_line([&*row.numbers(), &*row.name()]);
        let cells = [number, name, cell(), cell()];
        let missing = table.plain_row(id.into(), label, cells, is_last);
        return missing.into_any_element();
    };

    let length = episode.duration_sec.map(words::length).unwrap_or_default();
    let is_next = matches!(state, EpisodeState::Next | EpisodeState::Started(_));
    let state_text = state.text();
    let label = spoken_line([&row.numbers(), &row.name(), state_text, &length]);
    let label = format!("Play {label}");
    let state_ink = if is_next { palette.ink } else { palette.ink2 };
    let cells = [
        number,
        cell()
            .when(is_next, |name| name.font_weight(FontWeight::MEDIUM))
            .child(row.name()),
        cell().text_color(state_ink).child(state_text.to_owned()),
        cell().text_color(palette.ink2).child(length),
    ];
    let (id, play) = (episode.play_id.clone(), play_episode(episode, cx));
    table
        .button_row(id.into(), label, cells, is_last, play)
        .into_any_element()
}

fn play_episode(
    episode: &Episode,
    cx: &Context<ShowScreen>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
    let request = PlayRequest::Episode {
        play_id: episode.play_id.clone(),
        file_id: episode.file_id.clone(),
    };
    ask(ScreenEvent::Play(request), cx)
}
