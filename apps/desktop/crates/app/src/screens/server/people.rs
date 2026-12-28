use super::{
    ConnectedApps, DialogSlot, access::toggled, dialogs::ConfirmDialog, failed_load,
    heading_with_tally, invite_dialog::InviteDialog, person_dialog::PersonDialog,
};
use crate::{
    controls::{
        BoxTable, Column, box_cell, box_control, checkbox, link, main_button, remove_button,
        row_button, said,
    },
    icons::Icon,
    screens::{ScreenEvent, Sources},
    state::{Remote, save},
    theme::{Palette, TypeScale},
};
use gpui_kit::{
    AnyElement, App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, FontWeight,
    IntoElement, Render, Stateful, Subscription, Window, div, prelude::*, px,
};
use lms_api::{Access, Client, LibraryDetails, Person, Role};
use lms_library::{dates, words};

/// With more libraries than this, a column for each would leave no room.
const MOST_COLUMNS: usize = 4;
const LIBRARY_COLUMN: f32 = 88.0;
const SEES_COLUMN: f32 = 110.0;

/// The people who may use the server, what each of them sees, and the apps they connected.
pub struct PeoplePage {
    sources: Sources,
    apps: Entity<ConnectedApps>,
    dialog: DialogSlot,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for PeoplePage {}

impl PeoplePage {
    pub fn new(sources: Sources, cx: &mut Context<Self>) -> Self {
        let owned = sources.owned.clone();
        owned.people.update(cx, Remote::refresh);
        owned.libraries.update(cx, Remote::refresh);
        owned.settings.update(cx, Remote::refresh);
        let apps = cx.new(|cx| ConnectedApps::of_everyone(sources.clone(), cx));
        let subscriptions = vec![
            cx.observe(&owned.people, |this: &mut Self, _, cx| {
                // Whoever was removed took their apps along.
                this.sources.owned.apps.update(cx, Remote::refresh);
                cx.notify();
            }),
            cx.observe(&owned.libraries, |_, _, cx| cx.notify()),
        ];
        let focus = cx.focus_handle();
        Self {
            sources,
            apps,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _subscriptions: subscriptions,
        }
    }

    fn edit(&mut self, person: &Person, window: &mut Window, cx: &mut Context<Self>) {
        let (sources, person) = (self.sources.clone(), person.clone());
        let dialog = cx.new(|cx| PersonDialog::new(sources, person, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    /// Makes a link for `person`, or for someone new.
    fn invite(&mut self, person: Option<Person>, window: &mut Window, cx: &mut Context<Self>) {
        let sources = self.sources.clone();
        let dialog = cx.new(|cx| InviteDialog::new(sources, person, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn ask_to_remove(&mut self, person: &Person, window: &mut Window, cx: &mut Context<Self>) {
        let title = format!("Remove {}?", person.name);
        let text = format!("{}’s apps are signed out straight away.", person.name);
        let (id, people) = (person.id.clone(), self.sources.owned.people.clone());
        let remove = move |client: &Client| client.remove_person(&id);
        let dialog =
            cx.new(|cx| ConfirmDialog::new(title, text, "Remove person", &people, remove, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn change_access(
        &mut self,
        person_id: String,
        access: Access,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let people = self.sources.owned.people.clone();
        let change = move |client: &Client| client.change_access(&person_id, &access);
        save(
            &people,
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

    fn table(&self, people: &[Person], cx: &mut Context<Self>) -> Stateful<Div> {
        let palette = Palette::of(cx);
        let libraries = self.sources.owned.libraries.read(cx).value();
        let libraries = libraries.cloned().unwrap_or_default();
        let has_columns = libraries.len() <= MOST_COLUMNS;
        let access_width = if has_columns {
            libraries.len() as f32 * LIBRARY_COLUMN
        } else {
            SEES_COLUMN
        };
        let table = BoxTable {
            columns: [
                Column::Share(1.0),
                Column::Fixed(access_width),
                Column::Fixed(120.),
                Column::Fixed(124.),
            ],
            palette,
        };
        let access_header = if has_columns {
            let names = libraries.iter().map(|library| {
                let name = div().truncate().child(said(library.name.clone()));
                name.into_any_element()
            });
            library_cells(names, palette)
        } else {
            box_cell().child(said("Sees"))
        };
        let header = table.header_cells([
            box_cell().child(said("Name")),
            access_header,
            box_cell().child(said("Last here")),
            box_cell(),
        ]);

        let last = people.len().saturating_sub(1);
        let mut rows = vec![header.into_any_element()];
        for (index, person) in people.iter().enumerate() {
            let access = if has_columns {
                self.library_checkboxes(person, &libraries, cx)
            } else {
                self.sees(person, libraries.len(), cx)
            };
            let cells = [
                name_cell(person, &table),
                access,
                box_cell().child(said(dates::when(person.last_active_at.as_deref()))),
                self.actions(person, cx),
            ];
            let row = table.row(person.id.clone().into(), cells, index == last);
            rows.push(row.into_any_element());
        }
        table.body("People", rows)
    }

    fn library_checkboxes(
        &self,
        person: &Person,
        libraries: &[LibraryDetails],
        cx: &mut Context<Self>,
    ) -> Div {
        let palette = Palette::of(cx);
        let is_fixed = is_owner(person) || self.sources.owned.people.read(cx).is_saving();
        let boxes = libraries.iter().map(|library| {
            let is_seen = sees(person, &library.id);
            let label = format!("{} sees {}", person.name, library.name);
            let access = toggled(person, &library.id, libraries);
            let person_id = person.id.clone();
            let page = cx.weak_entity();
            let toggle = move |_, window: &mut Window, cx: &mut App| {
                let (person_id, access) = (person_id.clone(), access.clone());
                let change = page.update(cx, |page, cx| {
                    page.change_access(person_id, access, window, cx);
                });
                // The page was closed meanwhile.
                change.ok();
            };
            let tick = checkbox(label, is_seen, palette, toggle).disabled(is_fixed);
            tick.into_any_element()
        });
        library_cells(boxes, palette)
    }

    fn sees(&self, person: &Person, libraries: usize, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        if is_owner(person) || person.all_libraries {
            return box_cell().child(said("All"));
        }
        let label = match person.library_ids.len() {
            0 => "Nothing".to_owned(),
            seen => format!("{seen} of {libraries}"),
        };
        let opened = person.clone();
        let open = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.edit(&opened, window, cx);
        });
        box_control().child(link("sees", label, palette, open))
    }

    fn actions(&self, person: &Person, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let name = &person.name;
        let edited = person.clone();
        let edit = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.edit(&edited, window, cx);
        });
        let edit = row_button("edit", format!("Edit {name}"), Icon::Edit, palette, edit);
        let place = box_control().px(px(8.)).justify_end().gap(px(4.));
        if is_owner(person) {
            // Under the pencils of the others, whose bins come after.
            return place.child(edit).pr(px(44.));
        }

        let invited = person.clone();
        let invite = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.invite(Some(invited.clone()), window, cx);
        });
        let link_label = match (person.password_set, &person.invite_expires_at) {
            (true, _) => format!("Reset the password of {name}"),
            (false, Some(_)) => format!("New invite link for {name}"),
            (false, None) => format!("Invite {name}"),
        };
        let removed = person.clone();
        let remove = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.ask_to_remove(&removed, window, cx);
        });
        place
            .child(row_button("invite", link_label, Icon::Key, palette, invite))
            .child(edit)
            .child(remove_button(format!("Remove {name}"), palette, remove))
    }
}

impl Render for PeoplePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let people_source = self.sources.owned.people.clone();
        let people = people_source.read(cx).value().cloned();
        let invite = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.invite(None, window, cx);
        });
        let page = div()
            .track_focus(&self.focus)
            .child(heading_with_tally(
                "People",
                people.as_deref().map(tally_of),
                palette,
                Some(main_button("Invite someone", palette, invite)),
            ))
            .children(self.dialog.view());
        let Some(people) = people else {
            return page.children(failed_load(&people_source, palette, cx));
        };
        page.child(self.table(&people, cx).mt(px(14.)))
            .child(div().pt(px(36.)).child(self.apps.clone()))
    }
}

pub fn is_owner(person: &Person) -> bool {
    person.role == Role::Owner
}

pub fn sees(person: &Person, library_id: &str) -> bool {
    is_owner(person) || person.all_libraries || person.library_ids.iter().any(|id| id == library_id)
}

fn name_cell(person: &Person, table: &BoxTable<4>) -> Div {
    let state = sign_in_state(person).map(|state| {
        div()
            .flex_1()
            .min_w_0()
            .truncate()
            .text_small()
            .font_weight(FontWeight::NORMAL)
            .text_color(table.palette.ink3)
            .child(said(state))
    });
    table
        .name_cell()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(div().truncate().child(said(person.name.clone())))
        .children(state)
}

/// A column for each library inside the one that says what a person sees.
fn library_cells(contents: impl Iterator<Item = AnyElement>, palette: Palette) -> Div {
    let columns = contents.enumerate().map(|(index, content)| {
        box_control()
            .w(px(LIBRARY_COLUMN))
            .h_full()
            .flex_none()
            .border_color(palette.line)
            .when(index > 0, |column| column.border_l_1())
            .child(content)
    });
    box_control().px(px(0.)).h_full().children(columns)
}

/// `4 people, 2 here today`.
fn tally_of(people: &[Person]) -> String {
    let here = people.iter().filter(|person| {
        let last_active_at = person.last_active_at.as_deref();
        last_active_at.is_some_and(dates::is_today)
    });
    let people = words::counted(people.len(), "person", "people");
    format!("{people}, {} here today", here.count())
}

/// How far someone is with signing in, when there is something to say about it.
fn sign_in_state(person: &Person) -> Option<String> {
    if is_owner(person) {
        return Some("Owner".into());
    }
    if let Some(until) = &person.invite_expires_at {
        let link = if person.password_set {
            "New password link"
        } else {
            "Invited, link"
        };
        return Some(format!("{link} valid until {}", dates::upcoming_day(until)));
    }
    let has_password = person.password_set;
    (!has_password).then(|| "No password yet, keys only".into())
}
