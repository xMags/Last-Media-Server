mod lines;
mod list;
mod plan;

pub use plan::TILE_GAP;

use super::{NamingRequest, PlayRequest, ScreenEvent};
use crate::{
    controls::{Chosen, Menu, SIZE_STEPS, Scroller, scroll_bar, wheel_area},
    preferences::Preferences,
    state::{Catalogue, Owned, Permissions, Pictures, Session, Unnamed, Updates},
    theme::{Layout, Palette},
};
use gpui_kit::{
    Context, Entity, EventEmitter, FocusHandle, IntoElement, KeyDownEvent, Render, Role,
    Subscription, Window,
    base::{
        VirtualListScrollHandle,
        input::{InputEvent, InputState},
        slider::{SliderEvent, SliderState},
        v_virtual_list,
    },
    div,
    prelude::*,
    px,
};
use list::ListColumns;
use lms_api::{TitleKind, WatchingItem};
use lms_library::{Direction, SearchText, Shelf, Sort, Spot, Title, step};
use plan::{Content, Plan};
use std::collections::HashSet;

/// One part of the library as a wall of posters or a list, with what is being watched above.
pub struct Browse {
    shelf: Shelf,
    session: Entity<Session>,
    catalogue: Entity<Catalogue>,
    pictures: Entity<Pictures>,
    unnamed: Entity<Unnamed>,
    preferences: Entity<Preferences>,
    owned: Owned,
    search: Entity<InputState>,
    sort_menu: Entity<Menu>,
    size_slider: Entity<SliderState>,
    slider_focus: FocusHandle,
    list: VirtualListScrollHandle,
    scroller: Scroller,
    /// The wall and its rows are one stop for the Tab key.
    focus: FocusHandle,
    at: Option<At>,
    arranged: Arranged,
    _subscriptions: Vec<Subscription>,
}

/// What the keyboard is on, named so that it survives sorting and new titles.
#[derive(Clone, Debug, PartialEq, Eq)]
enum At {
    Watching(String),
    Title(String),
}

/// The titles in the order shown, kept until something it depends on changes.
#[derive(Default)]
struct Arranged {
    revision: u64,
    sort: Sort,
    query: SearchText,
    order: Vec<usize>,
    is_current: bool,
}

/// The owners a page of the library reads from.
#[derive(Clone)]
pub struct Sources {
    pub session: Entity<Session>,
    pub catalogue: Entity<Catalogue>,
    pub pictures: Entity<Pictures>,
    pub unnamed: Entity<Unnamed>,
    pub preferences: Entity<Preferences>,
    pub owned: Owned,
    pub permissions: Entity<Permissions>,
    pub updates: Entity<Updates>,
}

impl EventEmitter<ScreenEvent> for Browse {}

impl Browse {
    pub fn new(
        shelf: Shelf,
        sources: Sources,
        search: Entity<InputState>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let Sources {
            session,
            catalogue,
            pictures,
            unnamed,
            preferences,
            owned,
            ..
        } = sources;
        let view = preferences.read(cx).get().shelf(shelf).clone();
        let sorts = Sort::on(shelf);
        let sort = sorts
            .iter()
            .position(|sort| *sort == view.sort())
            .unwrap_or(0);
        let labels = sorts.iter().map(|sort| sort.label());
        let sort_menu = cx.new(|cx| Menu::new("Sort by", labels, sort, cx));
        let size = view.size_step(SIZE_STEPS, default_size_step(shelf));
        let size_slider = cx.new(|_| {
            let last = (SIZE_STEPS - 1) as f32;
            SliderState::new()
                .min(0.0)
                .max(last)
                .step(1.0)
                .default_value(size as f32)
        });

        let subscriptions = vec![
            cx.observe(&catalogue, |_, _, cx| cx.notify()),
            cx.observe(&pictures, |_, _, cx| cx.notify()),
            cx.observe(&unnamed, |_, _, cx| cx.notify()),
            cx.observe(&owned.libraries, |_, _, cx| cx.notify()),
            cx.observe(&preferences, |_, _, cx| cx.notify()),
            cx.subscribe(&search, |this, _, event, cx| {
                if matches!(event, InputEvent::Change) {
                    this.scroller.jump_to(0.0);
                    this.at = None;
                    cx.notify();
                }
            }),
            cx.subscribe(&sort_menu, |this, _, Chosen(index), cx| {
                this.sort_by(Sort::on(this.shelf)[*index], cx);
            }),
            cx.subscribe(&size_slider, |this, _, event, cx| {
                let (SliderEvent::Change(value) | SliderEvent::Release(value)) = event;
                let step = value.end().round() as usize;
                this.change_view(|view| view.set_size_step(step), cx);
            }),
        ];

        let list = VirtualListScrollHandle::new();
        let focus = cx.focus_handle().tab_stop(true);
        cx.on_focus(&focus, window, |this: &mut Self, window, cx| {
            if this.at.is_none() && window.last_input_was_keyboard() {
                this.go_to_first(window, cx);
            }
        })
        .detach();

        Self {
            shelf,
            session,
            catalogue,
            pictures,
            unnamed,
            preferences,
            owned,
            search,
            sort_menu,
            size_slider,
            slider_focus: cx.focus_handle().tab_stop(true),
            scroller: Scroller::new(list.base_handle().clone()),
            list,
            focus,
            at: None,
            arranged: Arranged::default(),
            _subscriptions: subscriptions,
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus.focus(window, cx);
    }

    /// Puts the keyboard on the first title, for example from the search field.
    pub fn go_to_first(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.arrange(cx);
        let plan = self.plan(window, cx);
        let first = plan.key_rows().iter().position(|row| row.tiles() > 0);
        if let Some(row) = first {
            self.go_to(&plan, Spot { row, column: 0 }, cx);
            self.focus.focus(window, cx);
        }
    }

    fn sort_by(&mut self, sort: Sort, cx: &mut Context<Self>) {
        self.scroller.jump_to(0.0);
        self.change_view(|view| view.set_sort(sort), cx);
    }

    fn change_view(
        &self,
        change: impl FnOnce(&mut crate::preferences::ShelfView),
        cx: &mut Context<Self>,
    ) {
        let shelf = self.shelf;
        self.preferences.update(cx, |preferences, cx| {
            preferences.change_shelf(shelf, change, cx);
        });
    }

    fn query(&self, cx: &Context<Self>) -> SearchText {
        SearchText::new(&self.search.read(cx).value())
    }

    /// Brings the order up to date with the list, the search and the sorting.
    fn arrange(&mut self, cx: &Context<Self>) {
        let catalogue = self.catalogue.read(cx);
        let revision = catalogue.revision();
        let sort = self.preferences.read(cx).get().shelf(self.shelf).sort();
        let query = self.query(cx);
        let old = &self.arranged;
        if old.is_current && old.revision == revision && old.sort == sort && old.query == query {
            return;
        }
        let order = sort.arrange(catalogue.shelves().on(self.shelf), &query);
        self.arranged = Arranged {
            revision,
            sort,
            query,
            order,
            is_current: true,
        };
    }

    fn plan(&self, window: &Window, cx: &Context<Self>) -> Plan {
        let view = self.preferences.read(cx).get().shelf(self.shelf);
        let content = Content {
            shelf: self.shelf,
            is_list: view.list,
            size_step: view.size_step(SIZE_STEPS, default_size_step(self.shelf)),
            titles: self.aspects(cx),
            watching: self.watching(cx).len(),
        };
        let width = window.viewport_size().width;
        Plan::new(content, Layout::new(width), width.into())
    }

    /// The shapes of the titles in the order shown.
    fn aspects(&self, cx: &Context<Self>) -> Vec<Option<f32>> {
        let titles = self.catalogue.read(cx).shelves().on(self.shelf);
        let shape_of = |index: &usize| titles.get(*index)?.aspect;
        self.arranged.order.iter().map(shape_of).collect()
    }

    fn watching<'a>(&self, cx: &'a Context<Self>) -> &'a [WatchingItem] {
        if !self.arranged.query.is_blank() {
            return &[];
        }
        self.catalogue.read(cx).watching().on(self.shelf)
    }

    fn title_at<'a>(&self, position: usize, cx: &'a Context<Self>) -> Option<&'a Title> {
        let index = *self.arranged.order.get(position)?;
        self.catalogue.read(cx).shelves().on(self.shelf).get(index)
    }

    fn spot(&self, plan: &Plan, cx: &Context<Self>) -> Option<Spot> {
        match self.at.as_ref()? {
            At::Watching(id) => {
                let column = self
                    .watching(cx)
                    .iter()
                    .position(|item| item.title_id == *id)?;
                (column < plan.shown_cards()).then_some(Spot { row: 0, column })
            }
            At::Title(id) => {
                let titles = self.catalogue.read(cx).shelves().on(self.shelf);
                let mut order = self.arranged.order.iter();
                Some(plan.spot_of(order.position(|index| titles[*index].id == *id)?))
            }
        }
    }

    fn go_to(&mut self, plan: &Plan, spot: Spot, cx: &mut Context<Self>) {
        self.at = match plan.position_at(spot) {
            Some(position) => self
                .title_at(position, cx)
                .map(|title| At::Title(title.id.clone())),
            None => {
                let item = self.watching(cx).get(spot.column);
                item.map(|item| At::Watching(item.title_id.clone()))
            }
        };
        let (top, bottom) = plan.extent(spot.row);
        self.scroller.reveal(top, bottom);
        cx.notify();
    }

    fn key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let has_modifier = event.keystroke.modifiers.modified();
        if has_modifier || !self.focus.is_focused(window) {
            return;
        }
        let direction = match event.keystroke.key.as_str() {
            "left" => Direction::Left,
            "right" => Direction::Right,
            "up" => Direction::Up,
            "down" => Direction::Down,
            "enter" => {
                self.open_current(cx);
                cx.stop_propagation();
                return;
            }
            _ => return,
        };

        cx.stop_propagation();
        let plan = self.plan(window, cx);
        let Some(from) = self.spot(&plan, cx) else {
            self.go_to_first(window, cx);
            return;
        };
        if let Some(to) = step(&plan.key_rows(), from, direction) {
            self.go_to(&plan, to, cx);
        }
    }

    fn open_current(&mut self, cx: &mut Context<Self>) {
        match self.at.clone() {
            Some(At::Title(id)) => self.open(id, cx),
            Some(At::Watching(id)) => {
                let item = self
                    .watching(cx)
                    .iter()
                    .find(|item| item.title_id == id)
                    .cloned();
                if let Some(item) = item {
                    self.resume(&item, cx);
                }
            }
            None => {}
        }
    }

    fn open(&mut self, id: String, cx: &mut Context<Self>) {
        self.at = Some(At::Title(id.clone()));
        cx.emit(ScreenEvent::Open {
            shelf: self.shelf,
            id,
        });
    }

    /// Starts with the newest file of this shelf that needs a name.
    fn name_files(&mut self, cx: &mut Context<Self>) {
        let first = self.unnamed.read(cx).next(self.shelf, &HashSet::new());
        if let Some(file) = first {
            cx.emit(ScreenEvent::Name(NamingRequest {
                file,
                queue: Some(self.shelf),
            }));
        }
    }

    fn resume(&mut self, item: &WatchingItem, cx: &mut Context<Self>) {
        self.at = Some(At::Watching(item.title_id.clone()));
        let (play_id, file_id) = (item.play_id.clone(), item.file_id.clone());
        cx.emit(ScreenEvent::Play(match item.kind {
            TitleKind::Film => PlayRequest::Film { play_id, file_id },
            TitleKind::Show => PlayRequest::Episode { play_id, file_id },
        }));
        cx.notify();
    }

    fn is_list(&self, cx: &Context<Self>) -> bool {
        self.preferences.read(cx).get().shelf(self.shelf).list
    }
}

impl Render for Browse {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.arrange(cx);
        let palette = Palette::of(cx);
        let layout = Layout::new(window.viewport_size().width);
        let plan = self.plan(window, cx);
        let view = cx.entity();
        let list = v_virtual_list(view.clone(), "library", plan.sizes(), Self::render_lines)
            .track_scroll(&self.list);
        let header = plan
            .list_header_top()
            .filter(|top| self.scroller.position() > *top);
        let header = header.map(|_| {
            let header = self.list_header(ListColumns::new(&plan), cx);
            let place = div()
                .absolute()
                .top_0()
                .left_0()
                .right_0()
                .px(px(layout.side));
            place.bg(palette.ground).child(header)
        });

        div()
            .id("browse")
            .role(Role::Group)
            .aria_label(self.shelf.name())
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::key_down))
            .relative()
            .size_full()
            .child(list)
            .children(header)
            .child(wheel_area(&self.scroller, view.entity_id()))
            .child(scroll_bar(&self.list, palette))
    }
}

/// Two or three rows of any shelf fit in the first window.
fn default_size_step(shelf: Shelf) -> usize {
    match shelf {
        Shelf::Shows => 3,
        Shelf::Films | Shelf::Videos | Shelf::Music => 2,
    }
}
