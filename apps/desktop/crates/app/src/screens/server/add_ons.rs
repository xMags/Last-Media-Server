use super::{
    DialogSlot,
    add_on::AddOnPage,
    add_on_dialog::AddOnDialog,
    add_on_order::{DraggedAddOn, grip, moved_to},
    failed_load, hint, page_heading, section_heading,
};
use crate::{
    controls::{
        BoxTable, Column, TALL_ROW, box_cell, box_control, cell_note, link, main_button, said,
        switch,
    },
    screens::{ScreenEvent, Sources},
    state::{Remote, save},
    theme::Palette,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, IntoElement,
    Render, Stateful, Subscription, Window, div, prelude::*, px,
};
use lms_api::{AddonFacts, Client, Error, Service, ServiceChange, ServiceKind, ServiceStatus};
use lms_library::words;

const CATALOGUES: &str = "Catalogues";
const OFFERS: [(&str, &str); 4] = [
    ("catalog", CATALOGUES),
    ("meta", "Details"),
    ("stream", "Streams"),
    ("subtitles", "Subtitles"),
];
const MUSIC_OFFERS: [(&str, &str); 9] = [
    ("search", "Search"),
    ("pages", "Artists, albums and playlists"),
    ("home", "Home rows"),
    ("moods", "Moods and genres"),
    ("podcasts", "Podcasts"),
    ("stations", "Live radio"),
    ("radio", "Similar songs"),
    ("lyrics", "Lyrics"),
    ("import", "Playlist import"),
];

/// The add-ons, or the page of one of them.
pub struct AddOnsPage {
    sources: Sources,
    opened: Option<(Entity<AddOnPage>, Subscription)>,
    dialog: DialogSlot,
    focus: FocusHandle,
    _services: Subscription,
}

impl EventEmitter<ScreenEvent> for AddOnsPage {}

impl AddOnsPage {
    pub fn new(sources: Sources, cx: &mut Context<Self>) -> Self {
        let services = sources.owned.services.clone();
        services.update(cx, Remote::refresh);
        let on_services = cx.observe(&services, |_, _, cx| cx.notify());
        let focus = cx.focus_handle();
        Self {
            sources,
            opened: None,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _services: on_services,
        }
    }

    fn open(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        let sources = self.sources.clone();
        let page = cx.new(|cx| AddOnPage::new(id, sources, window, cx));
        let on_page = cx.subscribe_in(&page, window, |this, _, event, window, cx| match event {
            // Only as far as the list it was opened from.
            ScreenEvent::Back => {
                this.opened = None;
                this.focus.focus(window, cx);
                cx.notify();
            }
            event => cx.emit(event.clone()),
        });
        self.opened = Some((page, on_page));
        cx.notify();
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let sources = self.sources.clone();
        let dialog = cx.new(|cx| AddOnDialog::adding(sources, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn turn(&mut self, id: String, is_on: bool, window: &mut Window, cx: &mut Context<Self>) {
        let change = ServiceChange::Enabled(is_on);
        let turn = move |client: &Client| client.change_service(&id, change).map(drop);
        self.save(turn, window, cx);
    }

    fn save(
        &mut self,
        change: impl FnOnce(&Client) -> Result<(), Error> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let services = self.sources.owned.services.clone();
        save(
            &services,
            change,
            window,
            cx,
            |_: &mut Self, result, _, cx| {
                if let Err(error) = result {
                    cx.emit(ScreenEvent::Say(error.to_string().into()));
                }
            },
        );
    }

    fn move_to(&mut self, id: &str, place: usize, window: &mut Window, cx: &mut Context<Self>) {
        let source = self.sources.owned.services.clone();
        let services = source.read(cx).value().cloned().unwrap_or_default();
        let moved = services.iter().find(|service| service.id == id);
        let Some(kind) = moved.map(|service| service.kind) else {
            return;
        };
        let same_kind = services.iter().filter(|service| service.kind == kind);
        let ids: Vec<_> = same_kind.map(|service| service.id.clone()).collect();
        let Some(ids) = moved_to(&ids, id, place) else {
            return;
        };
        let order = move |client: &Client| client.order_services(&ids).map(drop);
        self.save(order, window, cx);
    }

    fn table(&self, services: &[&Service], cx: &mut Context<Self>) -> Stateful<Div> {
        let palette = Palette::of(cx);
        let table = BoxTable {
            columns: [
                Column::Fixed(68.),
                Column::Share(1.0),
                Column::Fixed(140.),
                Column::Fixed(72.),
            ],
            palette,
        };
        let header = table.header(["Order", "Name", "Status", "On"]);
        let last = services.len().saturating_sub(1);
        let mut rows: Vec<AnyElement> = vec![header.into_any_element()];
        for (index, service) in services.iter().enumerate() {
            let cells = self.cells(service, index, services.len(), &table, cx);
            let kind = service.kind;
            let drop = cx.listener(move |this, dragged: &DraggedAddOn, window, cx| {
                if dragged.kind == kind {
                    this.move_to(&dragged.id, index, window, cx);
                }
            });
            let row = table
                .row(service.id.clone().into(), cells, index == last)
                .h(px(TALL_ROW))
                .drag_over::<DraggedAddOn>(move |row, dragged, _, _| {
                    if dragged.kind == kind {
                        row.bg(palette.up2)
                    } else {
                        row
                    }
                })
                .on_drop(drop);
            rows.push(row.into_any_element());
        }
        table.body("Add-ons", rows)
    }

    fn cells(
        &self,
        service: &Service,
        place: usize,
        count: usize,
        table: &BoxTable<4>,
        cx: &mut Context<Self>,
    ) -> [Div; 4] {
        let palette = Palette::of(cx);
        let opened = service.id.clone();
        let open = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.open(opened.clone(), window, cx);
        });
        let (id, page) = (service.id.clone(), cx.weak_entity());
        let turn = move |is_on, window: &mut Window, cx: &mut App| {
            let id = id.clone();
            let change = page.update(cx, |page, cx| page.turn(id, is_on, window, cx));
            // The page was closed meanwhile.
            change.ok();
        };
        let is_saving = self.sources.owned.services.read(cx).is_saving();
        let label = format!("Use {}", service.name);
        let grip = (count > 1).then(|| self.grip(service, place, cx));
        [
            box_control().children(grip),
            table
                .as_name(box_control())
                .flex_col()
                .items_start()
                .child(link("open", service.name.clone(), palette, open))
                .child(cell_note(brings(service), palette).max_w_full()),
            box_cell().child(status(service, palette)),
            box_control().child(switch(label, service.enabled, palette, turn).disabled(is_saving)),
        ]
    }

    fn grip(
        &self,
        service: &Service,
        place: usize,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let palette = Palette::of(cx);
        let (id, page) = (service.id.clone(), cx.weak_entity());
        let step = move |step: isize, window: &mut Window, cx: &mut App| {
            let Some(to) = place.checked_add_signed(step) else {
                return;
            };
            let moved = page.update(cx, |page, cx| page.move_to(&id, to, window, cx));
            // The page was closed meanwhile.
            moved.ok();
        };
        let dragged = DraggedAddOn::new(&service.id, service.kind, &service.name, palette);
        grip(dragged, step)
    }
}

impl Render for AddOnsPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some((page, _)) = &self.opened {
            return div().child(page.clone());
        }
        let palette = Palette::of(cx);
        let source = self.sources.owned.services.clone();
        let services = source.read(cx).value().cloned();
        let add = cx.listener(|this, _: &ClickEvent, window, cx| this.add(window, cx));
        let page = div()
            .track_focus(&self.focus)
            .child(page_heading(
                "Add-ons",
                Some(main_button("Add by address", palette, add)),
            ))
            .child(hint(
                "What they bring appears beside your own files, for everyone.",
                palette,
            ))
            .children(self.dialog.view());
        let Some(services) = services else {
            return page.children(failed_load(&source, palette, cx));
        };
        if services.is_empty() {
            return page.child(hint("No add-ons yet.", palette).pt(px(24.)));
        }

        let kinds = [
            (ServiceKind::Addon, "Video"),
            (ServiceKind::Provider, "Music"),
        ];
        let mut groups = Vec::new();
        for (kind, name) in kinds {
            let members: Vec<_> = services.iter().filter(|s| s.kind == kind).collect();
            if members.is_empty() {
                continue;
            }
            // One kind alone needs no name.
            let has_others = members.len() < services.len();
            let heading = has_others.then(|| section_heading(name));
            let space = if has_others { 0. } else { 12. };
            groups.push(
                div()
                    .pt(px(space))
                    .children(heading)
                    .child(self.table(&members, cx)),
            );
        }
        page.children(groups)
    }
}

/// The status in words. Red when the service doesn't answer.
pub fn status(service: &Service, palette: Palette) -> Div {
    let (text, ink) = match service.status {
        ServiceStatus::Online => ("Working", palette.ink2),
        ServiceStatus::Error => ("Not responding", palette.red),
        ServiceStatus::Paused => ("Off", palette.ink3),
        ServiceStatus::Unknown => ("Not checked", palette.ink3),
    };
    div().text_color(ink).child(said(text))
}

/// The line in the list: `Streams · Subtitles`, `12 catalogues, not on Home · Details`.
fn brings(service: &Service) -> String {
    let Some(facts) = &service.addon else {
        return match service.kind {
            ServiceKind::Provider => "Music".into(),
            ServiceKind::Addon => "Not read yet".into(),
        };
    };
    let offers = offers(facts);
    if offers.is_empty() {
        return "Not read yet".into();
    }
    let catalogues = facts.catalogs.len();
    let home = if service.hide_catalogs {
        ", not on Home"
    } else {
        ""
    };
    words::joined(offers.into_iter().map(|offer| {
        if offer == CATALOGUES && catalogues > 0 {
            let counted = words::counted(catalogues, "catalogue", "catalogues");
            Some(format!("{counted}{home}"))
        } else {
            Some(offer.to_owned())
        }
    }))
}

/// Everything an add-on offers, in words.
pub fn offers(facts: &AddonFacts) -> Vec<&'static str> {
    let named = |known: &[(&str, &'static str)], keys: &[String]| -> Vec<&'static str> {
        let known = known
            .iter()
            .filter(|(key, _)| keys.iter().any(|k| k == key));
        known.map(|(_, name)| *name).collect()
    };
    let mut offers = named(&OFFERS, &facts.resources);
    offers.extend(named(&MUSIC_OFFERS, &facts.abilities));
    offers
}
