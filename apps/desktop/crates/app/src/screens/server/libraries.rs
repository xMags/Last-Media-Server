use super::{
    DialogSlot, dialogs::ConfirmDialog, failed_load, hint, library_dialog::LibraryDialog,
    page_heading, section_heading,
};
use crate::{
    controls::{
        BoxTable, Column, KeyStop, TALL_ROW, box_cell, box_control, button, cell_note, link,
        main_button, path_cell, remove_button, row_button, said,
    },
    icons::Icon,
    screens::{NamingRequest, ScreenEvent, Sources},
    state::{Remote, save},
    theme::Palette,
};
use gpui_kit::{
    AnyElement, ClickEvent, Context, Div, EventEmitter, FocusHandle, IntoElement, Render, Stateful,
    Subscription, Window, div, prelude::*, px,
};
use lms_api::{Client, Error, LibraryDetails, UnnamedFile};
use lms_library::{FileToName, ScanState, Shelf, dates, scan_state, words};

/// The libraries, how their scans went, and the files that aren't in any.
pub struct LibrariesPage {
    sources: Sources,
    dialog: DialogSlot,
    focus: FocusHandle,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<ScreenEvent> for LibrariesPage {}

impl LibrariesPage {
    pub fn new(sources: Sources, cx: &mut Context<Self>) -> Self {
        let owned = &sources.owned;
        owned.libraries.update(cx, Remote::refresh);
        owned.ignored_files.update(cx, Remote::refresh);
        owned.overview.update(cx, Remote::refresh);
        let subscriptions = vec![
            cx.observe(&owned.libraries, |this: &mut Self, _, cx| {
                this.sources.owned.overview.update(cx, Remote::refresh);
                cx.notify();
            }),
            cx.observe(&owned.overview, |_, _, cx| cx.notify()),
            cx.observe(&owned.ignored_files, |_, _, cx| cx.notify()),
            cx.observe(&sources.unnamed, |this: &mut Self, _, cx| {
                // An ignored file has left the one list for the other.
                this.sources.owned.ignored_files.update(cx, Remote::refresh);
                cx.notify();
            }),
        ];
        let focus = cx.focus_handle();
        Self {
            sources,
            dialog: DialogSlot::new(focus.clone()),
            focus,
            _subscriptions: subscriptions,
        }
    }

    pub fn open_dialog(
        &mut self,
        library: Option<LibraryDetails>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let sources = self.sources.clone();
        let dialog = cx.new(|cx| LibraryDialog::new(sources, library, window, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    fn ask_to_remove(
        &mut self,
        library: &LibraryDetails,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (title, id) = (format!("Remove {}?", library.name), library.id.clone());
        let libraries = self.sources.owned.libraries.clone();
        let text = "Apps stop seeing this library. Your files stay where they are.";
        let remove = move |client: &Client| client.remove_library(&id);
        let dialog =
            cx.new(|cx| ConfirmDialog::new(title, text, "Remove library", &libraries, remove, cx));
        self.dialog
            .show(dialog, |page| &mut page.dialog, window, cx);
    }

    /// Changes something and says so when it didn't work.
    fn change<T: PartialEq + Send + 'static>(
        &mut self,
        remote: &gpui_kit::Entity<Remote<T>>,
        change: impl FnOnce(&Client) -> Result<(), Error> + Send + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        save(
            remote,
            change,
            window,
            cx,
            |this: &mut Self, result, _, cx| {
                match result {
                    // A file that came back, or was found, may be in the library now.
                    Ok(()) => this
                        .sources
                        .catalogue
                        .update(cx, |catalogue, cx| catalogue.refresh(cx)),
                    Err(error) => cx.emit(ScreenEvent::Say(error.to_string().into())),
                }
            },
        );
    }

    fn table(&self, libraries: &[LibraryDetails], cx: &mut Context<Self>) -> Stateful<Div> {
        let table = BoxTable {
            columns: [
                Column::Share(1.0),
                Column::Fixed(84.),
                Column::Fixed(100.),
                Column::Fixed(152.),
                Column::Fixed(124.),
            ],
            palette: Palette::of(cx),
        };
        let header = table.header(["Library", "Files", "Size", "Last scan", ""]);
        let last = libraries.len().saturating_sub(1);
        let mut rows = vec![header.into_any_element()];
        for (index, library) in libraries.iter().enumerate() {
            let cells = self.library_cells(library, &table, cx);
            let row = table
                .row(library.id.clone().into(), cells, index == last)
                .h(px(TALL_ROW));
            rows.push(row.into_any_element());
        }
        table.body("Libraries", rows)
    }

    fn library_cells(
        &self,
        library: &LibraryDetails,
        table: &BoxTable<5>,
        cx: &mut Context<Self>,
    ) -> [Div; 5] {
        let palette = Palette::of(cx);
        [
            table
                .name_cell()
                .child(div().truncate().child(said(library.name.clone())))
                .child(cell_note(folders_line(&library.folders), palette).text_ellipsis_start()),
            box_cell().child(said(words::count(library.files))),
            box_cell().child(said(words::size(library.bytes))),
            box_cell().child(last_scan(library, palette)),
            box_control()
                .px(px(8.))
                .justify_end()
                .child(self.library_actions(library, cx)),
        ]
    }

    fn library_actions(&self, library: &LibraryDetails, cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let (id, is_scanning) = (library.id.clone(), library.scan.is_some());
        let scan = cx.listener(move |this, _: &ClickEvent, window, cx| {
            let (id, libraries) = (id.clone(), this.sources.owned.libraries.clone());
            let change = move |client: &Client| {
                if is_scanning {
                    client.stop_scan(&id)
                } else {
                    client.scan_library(&id)
                }
            };
            this.change(&libraries, change, window, cx);
        });
        let edited = library.clone();
        let edit = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.open_dialog(Some(edited.clone()), window, cx);
        });
        let removed = library.clone();
        let remove = cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.ask_to_remove(&removed, window, cx);
        });
        let (label, icon) = if is_scanning {
            ("Stop scanning", Icon::Stop)
        } else {
            ("Scan", Icon::Refresh)
        };
        let named = |action: &str| format!("{action} {}", library.name);
        div()
            .flex()
            .gap(px(4.))
            .child(row_button("scan", named(label), icon, palette, scan))
            .child(row_button("edit", named("Edit"), Icon::Edit, palette, edit))
            .child(remove_button(named("Remove"), palette, remove))
    }

    /// Starts a scan of every library that isn't being scanned.
    fn scan_all(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let libraries = self.sources.owned.libraries.clone();
        let idle = libraries.read(cx).value().into_iter().flatten();
        let idle = idle.filter(|library| library.scan.is_none());
        let ids: Vec<_> = idle.map(|library| library.id.clone()).collect();
        let scan = move |client: &Client| ids.iter().try_for_each(|id| client.scan_library(id));
        self.change(&libraries, scan, window, cx);
    }

    /// The heading, with how much the libraries hold and what can be done with them.
    fn heading(&self, libraries: &[LibraryDetails], cx: &mut Context<Self>) -> Div {
        let palette = Palette::of(cx);
        let add = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.open_dialog(None, window, cx);
        });
        let scan_all = (libraries.len() > 1).then(|| {
            let are_all_scanning = libraries.iter().all(|library| library.scan.is_some());
            let scan = cx.listener(|this, _: &ClickEvent, window, cx| this.scan_all(window, cx));
            button("Scan all", palette, scan).disabled(are_all_scanning)
        });
        let actions = div()
            .flex()
            .gap(px(8.))
            .children(scan_all)
            .child(main_button("Add folder", palette, add));
        let overview = self.sources.owned.overview.read(cx).value();
        let tally = overview.map(|overview| words::holdings(overview.totals));
        div()
            .child(page_heading("Libraries", Some(actions)))
            .children(tally.map(|tally| hint(tally, palette)))
    }

    /// Files the server found no title for.
    fn waiting_files(&self, cx: &mut Context<Self>) -> Option<Div> {
        let files = self.sources.unnamed.read(cx).all().to_vec();
        self.file_table("Files that need a name", &files, cx, |file, cx| {
            let palette = Palette::of(cx);
            // After it come the others of its shelf.
            let queue = Some(Shelf::of_file(file));
            let name = format!("Name it: {}", folder_and_name(&file.path).1);
            let file = FileToName::waiting(file);
            let open = cx.listener(move |_, _: &ClickEvent, _, cx| {
                let file = file.clone();
                cx.emit(ScreenEvent::Name(NamingRequest { file, queue }));
            });
            link("name-it", "Name it", palette, open).spoken(name)
        })
    }

    /// Files the owner left out of the library.
    fn ignored_files(&self, cx: &mut Context<Self>) -> Option<Div> {
        let files = self.sources.owned.ignored_files.read(cx).value()?.clone();
        self.file_table("Ignored files", &files, cx, |file, cx| {
            let (palette, id) = (Palette::of(cx), file.id.clone());
            let restore = cx.listener(move |this, _: &ClickEvent, window, cx| {
                let (id, ignored) = (id.clone(), this.sources.owned.ignored_files.clone());
                let change = move |client: &Client| client.restore_file(&id);
                this.change(&ignored, change, window, cx);
            });
            let (_, name) = folder_and_name(&file.path);
            link("bring-back", "Bring back", palette, restore).spoken(format!("Bring back: {name}"))
        })
    }

    /// Files with one thing to do for each, or nothing when there are none.
    fn file_table(
        &self,
        name: &'static str,
        files: &[UnnamedFile],
        cx: &mut Context<Self>,
        action: impl Fn(&UnnamedFile, &mut Context<Self>) -> KeyStop,
    ) -> Option<Div> {
        let last = files.len().checked_sub(1)?;
        let palette = Palette::of(cx);
        let table = BoxTable {
            columns: [
                Column::Share(1.0),
                Column::Share(1.4),
                Column::Fixed(100.),
                Column::Fixed(112.),
            ],
            palette,
        };
        let header = table.header(["File", "Folder", "Size", ""]);
        let mut rows: Vec<AnyElement> = vec![header.into_any_element()];
        for (index, file) in files.iter().enumerate() {
            let (folder, file_name) = folder_and_name(&file.path);
            let cells = [
                table.name_with_note(file_name.to_owned(), file.problem.clone()),
                path_cell(folder.to_owned(), palette),
                box_cell().child(said(words::size(file.size_bytes))),
                box_control().justify_end().child(action(file, cx)),
            ];
            let row = table
                .row(file.id.clone().into(), cells, index == last)
                .when(file.problem.is_some(), |row| row.h(px(TALL_ROW)));
            rows.push(row.into_any_element());
        }
        Some(
            div()
                .child(section_heading(name))
                .child(table.body(name, rows)),
        )
    }
}

impl Render for LibrariesPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let owned = self.sources.owned.clone();
        let libraries = owned.libraries.read(cx).value().cloned();
        let page = div()
            .track_focus(&self.focus)
            .child(self.heading(libraries.as_deref().unwrap_or_default(), cx))
            .children(self.dialog.view());
        let Some(libraries) = libraries else {
            return page.children(failed_load(&owned.libraries, palette, cx));
        };
        if libraries.is_empty() {
            let text = "No libraries yet. Add a folder with films, shows, videos or music.";
            return page.child(hint(text, palette).pt(px(24.)));
        }

        let is_server_here = self.sources.session.read(cx).is_server_here();
        let notes = libraries
            .iter()
            .flat_map(|library| notes(library, is_server_here, palette));
        page.child(self.table(&libraries, cx).mt(px(14.)))
            .children(notes.collect::<Vec<_>>())
            .children(self.waiting_files(cx))
            .children(self.ignored_files(cx))
    }
}

/// The first folder, and how many more there are.
fn folders_line(folders: &[String]) -> String {
    match folders {
        [] => String::new(),
        [only] => only.clone(),
        [first, more @ ..] => format!("{first} and {} more", more.len()),
    }
}

fn last_scan(library: &LibraryDetails, palette: Palette) -> Div {
    let text = div();
    if let Some(scan) = &library.scan {
        let ScanState { doing, so_far } = scan_state(scan);
        return text
            .text_color(palette.ink)
            .child(said(doing))
            .children(so_far.map(|so_far| cell_note(so_far, palette)));
    }
    if !library.closed_folders.is_empty() {
        return text.text_color(palette.warn).child(said("Not allowed yet"));
    }
    if library.last_scan_error.is_some() {
        return text
            .text_color(palette.red)
            .child(said("Problem, see below"));
    }
    text.text_color(palette.ink2)
        .child(said(dates::when(library.last_scan_at.as_deref())))
}

/// What is wrong with a library, in full, below the table.
fn notes(library: &LibraryDetails, is_server_here: bool, palette: Palette) -> Vec<Div> {
    let mut notes = Vec::new();
    if !library.closed_folders.is_empty() {
        let folders = library.closed_folders.join(", ");
        // In this window it is said above the page, with the button.
        let where_to_allow = match is_server_here {
            true => "",
            false => " Allow it in the app on the PC the server runs on.",
        };
        let text = format!(
            "{}: the server isn't allowed to read {folders} yet.{where_to_allow}",
            library.name
        );
        notes.push(div().pt(px(12.)).text_color(palette.warn).child(said(text)));
    }
    if let Some(error) = library
        .last_scan_error
        .as_ref()
        .filter(|_| library.scan.is_none())
    {
        let text = format!("{}: {error}", library.name);
        notes.push(div().pt(px(12.)).text_color(palette.red).child(said(text)));
    }
    if !library.overlaps.is_empty() {
        let others = library.overlaps.join(", ");
        let text = format!(
            "{} shares a folder with {others}, so its files are scanned twice.",
            library.name
        );
        notes.push(div().pt(px(12.)).text_color(palette.warn).child(said(text)));
    }
    notes
}

/// Paths come from Windows and from other systems.
fn folder_and_name(path: &str) -> (&str, &str) {
    path.rsplit_once(['/', '\\']).unwrap_or(("", path))
}
