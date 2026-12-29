use super::people::{is_owner, sees};
use crate::{
    controls::{Toggle, checkbox, said},
    theme::Palette,
};
use gpui_kit::{App, Div, Window, div, prelude::*, px};
use lms_api::{Access, LibraryDetails, Person};
use std::collections::HashSet;

/// The libraries a person will see, while they are being chosen in a dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessChoice {
    /// New libraries are seen as well.
    has_all: bool,
    library_ids: HashSet<String>,
}

/// One box that was ticked or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccessTick {
    All,
    Library(String),
}

impl AccessChoice {
    pub fn all() -> Self {
        Self {
            has_all: true,
            library_ids: HashSet::new(),
        }
    }

    pub fn of(person: &Person) -> Self {
        Self {
            has_all: is_owner(person) || person.all_libraries,
            library_ids: person.library_ids.iter().cloned().collect(),
        }
    }

    pub fn tick(&mut self, tick: AccessTick, is_on: bool, libraries: &[LibraryDetails]) {
        match tick {
            AccessTick::All => {
                self.has_all = is_on;
                // Someone who saw everything starts with all that is there now.
                self.library_ids = libraries.iter().map(|library| library.id.clone()).collect();
            }
            AccessTick::Library(id) if is_on => {
                self.library_ids.insert(id);
            }
            AccessTick::Library(id) => {
                self.library_ids.remove(&id);
            }
        }
    }

    pub fn access(&self, libraries: &[LibraryDetails]) -> Access {
        if self.has_all {
            return Access::All;
        }
        let ids = libraries.iter().map(|library| &library.id);
        let seen = ids.filter(|id| self.library_ids.contains(*id));
        Access::Only(seen.cloned().collect())
    }

    /// The boxes to tick: one for everything, and one for each library while that is off.
    pub fn boxes(
        &self,
        libraries: &[LibraryDetails],
        palette: Palette,
        on_tick: impl Fn(AccessTick, bool, &mut Window, &mut App) + Clone + 'static,
    ) -> Div {
        let named = |name: String, is_on, tick: AccessTick| {
            let on_tick = on_tick.clone();
            let toggle = move |is_on, window: &mut Window, cx: &mut App| {
                on_tick(tick.clone(), is_on, window, cx);
            };
            box_row(checkbox(name, is_on, palette, toggle))
        };
        let all = named(
            "All, including new ones".into(),
            self.has_all,
            AccessTick::All,
        );
        let shown = if self.has_all { &[] } else { libraries };
        let single = shown.iter().map(|library| {
            let is_seen = self.library_ids.contains(&library.id);
            let tick = AccessTick::Library(library.id.clone());
            named(library.name.clone(), is_seen, tick)
        });
        div()
            .child(
                div()
                    .pb(px(4.))
                    .text_color(palette.ink2)
                    .child(said("Libraries")),
            )
            .child(all)
            .children(single)
    }
}

/// What a person sees after one library is ticked or not in the list of people. Someone who
/// sees everything also sees new libraries; that ends once one is taken away.
pub fn toggled(person: &Person, library_id: &str, libraries: &[LibraryDetails]) -> Access {
    let ids = libraries.iter().map(|library| &library.id);
    let seen = ids.filter(|id| sees(person, id) != (*id == library_id));
    Access::Only(seen.cloned().collect())
}

fn box_row(checkbox: Toggle) -> Div {
    // The room at the left is for the line around a box that has the keyboard.
    div()
        .flex()
        .py(px(5.))
        .pl(px(5.))
        .child(checkbox.with_label())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lms_api::{LibraryKind, Role};

    fn library(id: &str) -> LibraryDetails {
        LibraryDetails {
            id: id.into(),
            name: id.to_uppercase(),
            kind: LibraryKind::Movies,
            folders: Vec::new(),
            closed_folders: Vec::new(),
            files: 0,
            bytes: 0,
            bytes_by_kind: None,
            titles: 0,
            unmatched: 0,
            overlaps: Vec::new(),
            last_scan_at: None,
            last_scan_error: None,
            scan: None,
        }
    }

    fn person(all_libraries: bool, library_ids: &[&str]) -> Person {
        Person {
            id: "p".into(),
            name: "Tomas".into(),
            role: Role::Member,
            all_libraries,
            library_ids: library_ids.iter().map(|&id| id.to_owned()).collect(),
            password_set: true,
            invite_expires_at: None,
            last_active_at: None,
        }
    }

    fn only(ids: &[&str]) -> Access {
        Access::Only(ids.iter().map(|&id| id.to_owned()).collect())
    }

    #[test]
    fn ticks_libraries_in_the_list() {
        let libraries = [library("a"), library("b"), library("c")];

        let everything = person(true, &[]);
        assert_eq!(toggled(&everything, "b", &libraries), only(&["a", "c"]));
        let some = person(false, &["a", "c"]);
        assert_eq!(toggled(&some, "a", &libraries), only(&["c"]));
        // Having all of them ticked is not the same as seeing new ones too.
        assert_eq!(toggled(&some, "b", &libraries), only(&["a", "b", "c"]));
        // A library that was removed meanwhile is not asked for.
        let old = person(false, &["gone"]);
        assert_eq!(toggled(&old, "a", &libraries), only(&["a"]));
    }

    #[test]
    fn chooses_libraries_in_a_dialog() {
        let libraries = [library("a"), library("b")];
        let mut choice = AccessChoice::all();
        assert_eq!(choice.access(&libraries), Access::All);

        choice.tick(AccessTick::All, false, &libraries);
        assert_eq!(choice.access(&libraries), only(&["a", "b"]));
        choice.tick(AccessTick::Library("a".into()), false, &libraries);
        assert_eq!(choice.access(&libraries), only(&["b"]));
        choice.tick(AccessTick::All, true, &libraries);
        assert_eq!(choice.access(&libraries), Access::All);
    }
}
