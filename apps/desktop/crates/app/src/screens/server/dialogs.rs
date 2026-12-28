use crate::{
    controls::{button, dialog, said},
    state::{Remote, save},
    theme::Palette,
};
use gpui_kit::{
    AnyView, App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Focusable, IntoElement,
    Render, SharedString, Subscription, Window, div, prelude::*,
};
use lms_api::{Client, Error};
use std::rc::Rc;

/// How a dialog ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogEnd {
    Cancelled,
    Done,
}

/// The one dialog a page can have open.
pub struct DialogSlot {
    open: Option<(AnyView, Subscription)>,
    /// Where the keyboard was before.
    before: Option<FocusHandle>,
    page: FocusHandle,
}

impl DialogSlot {
    /// `page` gets the keyboard when what had it before may be gone.
    pub fn new(page: FocusHandle) -> Self {
        Self {
            open: None,
            before: None,
            page,
        }
    }

    pub fn view(&self) -> Option<AnyView> {
        self.open.as_ref().map(|(dialog, _)| dialog.clone())
    }

    /// `slot` finds this slot again in the page that shows the dialog.
    pub fn show<P: 'static, D: Render + Focusable + EventEmitter<DialogEnd>>(
        &mut self,
        dialog: Entity<D>,
        slot: fn(&mut P) -> &mut Self,
        window: &mut Window,
        cx: &mut Context<P>,
    ) {
        self.before = window.focused(cx);
        dialog.focus_handle(cx).focus(window, cx);
        let on_end = cx.subscribe_in(&dialog, window, move |page, _, end, window, cx| {
            slot(page).close(*end, window, cx);
            cx.notify();
        });
        self.open = Some((dialog.into(), on_end));
        cx.notify();
    }

    fn close(&mut self, end: DialogEnd, window: &mut Window, cx: &mut App) {
        self.open = None;
        let before = self.before.take().filter(|_| end == DialogEnd::Cancelled);
        before.unwrap_or(self.page.clone()).focus(window, cx);
    }
}

type Confirm = Rc<dyn Fn(&mut Window, &mut Context<ConfirmDialog>)>;

/// Asks before something is taken away.
pub struct ConfirmDialog {
    title: SharedString,
    text: SharedString,
    action: &'static str,
    confirm: Confirm,
    is_busy: bool,
    problem: Option<SharedString>,
    focus: FocusHandle,
}

impl EventEmitter<DialogEnd> for ConfirmDialog {}

impl ConfirmDialog {
    pub fn new<T: PartialEq + Send + 'static>(
        title: impl Into<SharedString>,
        text: impl Into<SharedString>,
        action: &'static str,
        remote: &Entity<Remote<T>>,
        change: impl Fn(&Client) -> Result<(), Error> + Clone + Send + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let remote = remote.clone();
        let confirm = move |window: &mut Window, cx: &mut Context<Self>| {
            save(
                &remote,
                change.clone(),
                window,
                cx,
                |this, result, _, cx| {
                    this.finish(result, cx);
                },
            );
        };
        Self {
            title: title.into(),
            text: text.into(),
            action,
            confirm: Rc::new(confirm),
            is_busy: false,
            problem: None,
            focus: cx.focus_handle(),
        }
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_busy {
            return;
        }
        self.is_busy = true;
        self.problem = None;
        self.confirm.clone()(window, cx);
        cx.notify();
    }

    fn finish(&mut self, result: Result<(), Error>, cx: &mut Context<Self>) {
        self.is_busy = false;
        match result {
            Ok(()) => cx.emit(DialogEnd::Done),
            Err(error) => self.problem = Some(error.to_string().into()),
        }
        cx.notify();
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        if !self.is_busy {
            cx.emit(DialogEnd::Cancelled);
        }
    }
}

impl Focusable for ConfirmDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for ConfirmDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = Palette::of(cx);
        let cancel = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let close = cx.listener(|this, _: &ClickEvent, _, cx| this.cancel(cx));
        let confirm = cx.listener(|this, _: &ClickEvent, window, cx| this.confirm(window, cx));
        let submit = cx.listener(|this, _: &ClickEvent, window, cx| this.confirm(window, cx));
        dialog(self.title.clone(), &self.focus, palette, close, submit)
            .child(
                div()
                    .text_color(palette.ink2)
                    .child(said(self.text.clone())),
            )
            .problem(self.problem.clone())
            .button(button("Cancel", palette, cancel).disabled(self.is_busy))
            .button(
                button(self.action, palette, confirm)
                    .removing()
                    .disabled(self.is_busy),
            )
            .finish(window, cx)
    }
}
