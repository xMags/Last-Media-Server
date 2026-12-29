use super::{
    dialogs::DialogEnd,
    folder_browser::{Browsed, FolderBrowser},
    hint,
};
use crate::{
    controls::{ChoiceBar, button, dialog, field, field_label, main_button, remove_button, said},
    screens::Sources,
    state::{open_folder, save},
    theme::Palette,
};
use gpui_kit::{
    App, ClickEvent, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    PathPromptOptions, Render, SharedString, Subscription, Task, Window,
    base::input::{InputEvent, InputState},
    div,
    prelude::*,
    px,
};
use lms_api::{Client, FolderCounts, LibraryDetails, LibraryKind};
use lms_library::folders::{folder_name, suggested_kind, suggested_name};
use std::path::PathBuf;

const KINDS: [(LibraryKind, &str); 4] = [
    (LibraryKind::Movies, "Films"),
    (LibraryKind::Shows, "Shows"),
    (LibraryKind::Videos, "Videos"),
    (LibraryKind::Music, "Music"),
];

/// Adds a library, or changes one.
pub struct LibraryDialog {
    sources: Sources,
    library: Option<LibraryDetails>,
    name: Entity<InputState>,
    /// The name is the owner's own, so no folder suggests another one.
    is_name_typed: bool,
    kind: LibraryKind,
    is_kind_chosen: bool,
    folders: Vec<String>,
    /// Open while a folder is looked for on a server somewhere else.
    browser: Option<(Entity<FolderBrowser>, Subscription)>,
    /// The window of Windows that asks for a folder, or the server that looks into one.
    choosing: Task<()>,
    /// The folder is being opened to the server, or Windows asks the person about it.
    is_opening: bool,
    is_saving: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
    _name: Subscription,
}

impl EventEmitter<DialogEnd> for LibraryDialog {}

impl LibraryDialog {
    pub fn new(
        sources: Sources,
        library: Option<LibraryDetails>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let known_name = library.as_ref().map(|library| library.name.clone());
        let is_new = library.is_none();
        let name =
            cx.new(|cx| InputState::new(window, cx).default_value(known_name.unwrap_or_default()));
        let on_name = cx.subscribe_in(&name, window, |this, _, event, window, cx| match event {
            InputEvent::Change => {
                this.is_name_typed = !this.name.read(cx).value().trim().is_empty();
                cx.notify();
            }
            InputEvent::PressEnter { .. } => this.submit(window, cx),
            _ => {}
        });
        let mut dialog = Self {
            sources,
            name,
            is_name_typed: !is_new,
            kind: library
                .as_ref()
                .map_or(LibraryKind::Movies, |library| library.kind),
            is_kind_chosen: false,
            folders: library
                .as_ref()
                .map(|library| library.folders.clone())
                .unwrap_or_default(),
            library,
            browser: None,
            choosing: Task::ready(()),
            is_opening: false,
            is_saving: false,
            problem: None,
            focus: cx.focus_handle(),
            _name: on_name,
        };
        if is_new {
            dialog.choose_folder(window, cx);
        }
        dialog
    }

    /// On this PC with the window everyone knows from Windows. A server elsewhere, for example
    /// in Docker, can only be asked for the folders it has been given.
    fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.problem = None;
        if self.sources.session.read(cx).is_server_here() {
            return self.ask_windows(window, cx);
        }
        let session = self.sources.session.clone();
        let browser = cx.new(|cx| FolderBrowser::new(session, cx));
        let on_browsed = cx.subscribe(&browser, |_, _, _: &Browsed, cx| cx.notify());
        self.browser = Some((browser, on_browsed));
        cx.notify();
    }

    fn ask_windows(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: None,
        });
        self.choosing = cx.spawn_in(window, async move |this, cx| {
            // Nothing is chosen when the window is closed or can't be opened.
            let Ok(Ok(Some(paths))) = answer.await else {
                return;
            };
            let Some(path) = paths.first() else {
                return;
            };
            let path = path.clone();
            this.update_in(cx, |this, window, cx| this.open_to_server(path, window, cx))
                .ok();
        });
    }

    /// The server sees only the folders that the app has opened to it.
    fn open_to_server(&mut self, folder: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        let server = self.sources.session.read(cx).local_server().clone();
        let opened = cx.background_spawn(async move { open_folder(&server, &folder) });
        self.is_opening = true;
        self.choosing = cx.spawn_in(window, async move |this, cx| {
            let opened = opened.await;
            this.update_in(cx, |this, window, cx| {
                this.is_opening = false;
                match opened {
                    Ok(path) => this.look_into(path, window, cx),
                    Err(problem) => this.show_problem(problem, cx),
                }
            })
            .ok();
        });
        cx.notify();
    }

    /// Asks the server what is in a folder that Windows gave. It also knows the path as it
    /// will be kept.
    fn look_into(&mut self, path: String, window: &mut Window, cx: &mut Context<Self>) {
        let ask = move |client: &Client| client.browse(Some(&path));
        let session = self.sources.session.clone();
        let answer = session.update(cx, |session, cx| session.request(ask, cx));
        self.choosing = cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            this.update_in(cx, |this, window, cx| match answer {
                Ok(page) => this.add_folder(page.path, page.here.counts, window, cx),
                Err(error) => this.show_problem(error.to_string(), cx),
            })
            .ok();
        });
    }

    fn take_browsed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((browser, _)) = &self.browser else {
            return;
        };
        let Some(page) = browser.read(cx).folder() else {
            return;
        };
        let (path, counts) = (page.path.clone(), page.here.counts);
        self.add_folder(path, counts, window, cx);
    }

    fn add_folder(
        &mut self,
        path: String,
        counts: FolderCounts,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.browser = None;
        self.problem = None;
        let is_first = self.folders.is_empty() && self.library.is_none();
        if is_first && !self.is_kind_chosen {
            self.kind = suggested_kind(counts);
        }
        if is_first && !self.is_name_typed {
            let name = suggested_name(folder_name(&path));
            self.name
                .update(cx, |input, cx| input.set_value(name, window, cx));
        }
        if !self.folders.contains(&path) {
            self.folders.push(path);
        }
        self.name.update(cx, |name, cx| name.focus(window, cx));
        cx.notify();
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_saving {
            return;
        }
        if self.browser.is_some() {
            return self.take_browsed(window, cx);
        }
        let name = self.name.read(cx).value().trim().to_owned();
        if self.folders.is_empty() {
            return self.show_problem("Choose a folder first.", cx);
        }
        if name.is_empty() {
            return self.show_problem("Give the library a name.", cx);
        }

        let (library, kind, folders) = (self.library.clone(), self.kind, self.folders.clone());
        let change = move |client: &Client| match library {
            Some(library) => {
                let new_kind = (library.kind != kind).then_some(kind);
                let new_folders = (library.folders != folders).then_some(folders.as_slice());
                client.change_library(&library.id, &name, new_kind, new_folders)
            }
            None => client.add_library(&name, kind, &folders),
        };
        self.is_saving = true;
        self.problem = None;
        let libraries = self.sources.owned.libraries.clone();
        save(
            &libraries,
            change,
            window,
            cx,
            |this: &mut Self, result, _, cx| {
                this.is_saving = false;
                match result {
                    Ok(_) => cx.emit(DialogEnd::Done),
                    Err(error) => this.show_problem(error.to_string(), cx),
                }
            },
        );
        cx.notify();
    }

    /// Closes the browser first, when there is something behind it.
    fn cancel(&mut self, cx: &mut Context<Self>) {
        if self.is_saving {
            return;
        }
        let has_more = !self.folders.is_empty();
        if self.browser.take().is_some() && has_more {
            return cx.notify();
        }
        cx.emit(DialogEnd::Cancelled);
    }

    fn show_problem(&mut self, problem: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.problem = Some(problem.into());
        cx.notify();
    }

    fn folder_list(&self, palette: Palette, cx: &mut Context<Self>) -> Div {
        let rows = self.folders.iter().enumerate().map(|(index, folder)| {
            let remove = cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.folders.remove(index);
                cx.notify();
            });
            div()
                .id(("folder", index))
                .flex()
                .items_center()
                .gap(px(8.))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_ellipsis_start()
                        .child(said(folder.clone())),
                )
                .child(remove_button(
                    format!("Leave out {folder}"),
                    palette,
                    remove,
                ))
        });
        let rows: Vec<_> = rows.collect();
        let label = if self.is_opening {
            "Opening the folder…"
        } else if self.folders.is_empty() {
            "Choose a folder"
        } else {
            "Add another folder"
        };
        let choose = cx.listener(|this, _: &ClickEvent, window, cx| {
            this.choose_folder(window, cx);
        });
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(field_label(said("Folders"), palette))
            .children(rows)
            .child(
                div()
                    .flex()
                    .child(button(label, palette, choose).disabled(self.is_opening)),
            )
    }

    /// What a library can hold. Music is read in another way, so it can't become anything else,
    /// and nothing else can become music.
    fn kinds(&self) -> Vec<(LibraryKind, &'static str)> {
        let is_new = self.library.is_none();
        KINDS
            .into_iter()
            .filter(|(kind, _)| is_new || *kind != LibraryKind::Music)
            .collect()
    }

    fn kind_choice(&self, palette: Palette, cx: &Context<Self>) -> Div {
        let kinds = self.kinds();
        let names: Vec<_> = kinds.iter().map(|(_, name)| *name).collect();
        let chosen = kinds.iter().position(|(kind, _)| *kind == self.kind);
        let dialog = cx.weak_entity();
        let choose = move |index: usize, _: &mut Window, cx: &mut App| {
            let chosen = dialog.update(cx, |this, cx| {
                this.kind = kinds[index].0;
                this.is_kind_chosen = true;
                cx.notify();
            });
            // The dialog was closed meanwhile.
            chosen.ok();
        };
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(field_label(said("What it holds"), palette))
            .child(ChoiceBar::new(
                "What it holds",
                names,
                chosen.unwrap_or(0),
                palette,
                choose,
            ))
    }
}

impl Focusable for LibraryDialog {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        if self.library.is_some() {
            return self.name.focus_handle(cx);
        }
        self.focus.clone()
    }
}

impl Render for LibraryDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let title = match &self.library {
            Some(library) => format!("Edit {}", library.name),
            None => "Add folder".into(),
        };
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let enter = cx.listener(|this, _: &ClickEvent, window, cx| this.submit(window, cx));
        let frame = dialog(title, &self.focus, palette, close, enter)
            .wide()
            .problem(self.problem.clone())
            .button(button("Cancel", palette, cancel).disabled(self.is_saving));

        if let Some((browser, _)) = &self.browser {
            let can_use = browser.read(cx).folder().is_some();
            let advice = "These are the folders the server has been given.";
            return frame
                .child(hint(advice, palette))
                .child(browser.clone())
                .button(main_button("Use this folder", palette, submit).disabled(!can_use))
                .finish(window, cx)
                .into_any_element();
        }
        let is_new = self.library.is_none();
        let action = if is_new { "Add and scan" } else { "Save" };
        let is_music =
            self.library.as_ref().map(|library| library.kind) == Some(LibraryKind::Music);
        let kind = (!is_music).then(|| self.kind_choice(palette, cx));
        let folders = self.folder_list(palette, cx);
        frame
            .child(folders)
            .child(field("Name", &self.name, palette, window, cx))
            .children(kind)
            .button(
                main_button(action, palette, submit)
                    .disabled(self.is_saving || self.folders.is_empty()),
            )
            .finish(window, cx)
            .into_any_element()
    }
}
