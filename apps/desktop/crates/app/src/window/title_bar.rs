use crate::theme::{Layout, Palette};
use gpui_kit::{
    App, ClickEvent, FontWeight, IntoElement, RenderOnce, Rgba, SharedString, Window,
    WindowControlArea, div, prelude::*, px, rgb,
};

pub const BAR_HEIGHT: f32 = 48.0;
pub(super) const BUTTON_WIDTH: f32 = 46.0;
const CLOSE_RED: u32 = 0xc42b1c;
/// Windows 11's own symbols for the three buttons.
const SYMBOL_FONT: &str = "Segoe Fluent Icons";

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A page the title bar leads to.
#[derive(IntoElement)]
pub struct Tab {
    name: SharedString,
    count: Option<SharedString>,
    is_chosen: bool,
    layout: Layout,
    palette: Palette,
    on_click: OnClick,
}

pub fn tab(
    name: impl Into<SharedString>,
    is_chosen: bool,
    layout: Layout,
    palette: Palette,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Tab {
    Tab {
        name: name.into(),
        count: None,
        is_chosen,
        layout,
        palette,
        on_click: Box::new(on_click),
    }
}

impl Tab {
    /// How much a search found there.
    pub fn count(mut self, count: Option<String>) -> Self {
        self.count = count.map(Into::into);
        self
    }
}

impl RenderOnce for Tab {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let palette = self.palette;
        let side = px(if self.layout.is_narrow { 9. } else { 12. });
        let underline = div()
            .absolute()
            .left(side)
            .right(side)
            .bottom(px(8.))
            .h(px(2.))
            .rounded(px(1.));

        div()
            .id(self.name.clone())
            .tab_index(0)
            .aria_label(self.name.clone())
            .relative()
            .h_full()
            .px(side)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .cursor_pointer()
            .rounded(px(6.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(if self.is_chosen {
                palette.ink
            } else {
                palette.ink2
            })
            .hover(|tab| tab.text_color(palette.ink))
            .focus_visible(|tab| tab.bg(palette.up2))
            .on_click(self.on_click)
            .child(self.name)
            .children(self.count.map(|count| {
                let count = div()
                    .text_size(px(12.))
                    .font_weight(FontWeight::NORMAL)
                    .child(count);
                count.text_color(palette.ink3)
            }))
            .when(self.is_chosen, |tab| tab.child(underline.bg(palette.ink)))
    }
}

/// Minimise, Maximise and Close. Windows itself acts on them, which also gives the snap menu.
#[derive(IntoElement)]
pub struct CaptionButtons {
    pub palette: Palette,
}

impl RenderOnce for CaptionButtons {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let Palette { ink2, up2, .. } = self.palette;
        let (middle, middle_name) = if window.is_maximized() {
            ("\u{e923}", "Restore")
        } else {
            ("\u{e922}", "Maximise")
        };
        let button = |name: &'static str, symbol: &'static str, area, hover: Rgba, ink: Rgba| {
            div()
                .id(name)
                .aria_label(name)
                .w(px(BUTTON_WIDTH))
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .font_family(SYMBOL_FONT)
                .text_size(px(10.))
                .text_color(ink2)
                .hover(move |button| button.bg(hover).text_color(ink))
                .window_control_area(area)
                .child(symbol)
        };

        div()
            .h_full()
            .flex()
            .flex_none()
            .child(button(
                "Minimise",
                "\u{e921}",
                WindowControlArea::Min,
                up2,
                ink2,
            ))
            .child(button(
                middle_name,
                middle,
                WindowControlArea::Max,
                up2,
                ink2,
            ))
            .child(button(
                "Close",
                "\u{e8bb}",
                WindowControlArea::Close,
                rgb(CLOSE_RED),
                rgb(0xffffff),
            ))
    }
}
