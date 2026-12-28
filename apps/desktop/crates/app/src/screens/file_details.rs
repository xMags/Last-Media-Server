//! What a film page says about one file: how it looks and sounds, and where it is.

use super::hero::{PICTURE_GAP, PICTURE_WIDTH};
use crate::{
    controls::{KeyStop, said},
    theme::{Layout, Palette, TypeScale},
};
use gpui_kit::{Div, IntoElement, Role, SharedString, div, prelude::*, px};
use lms_api::FileDetails;
use lms_library::words;

const NARROW_GAP: f32 = 14.0;

/// `play` starts this file, where there are several to choose from.
pub fn file_details(
    file: &FileDetails,
    play: Option<KeyStop>,
    layout: Layout,
    palette: Palette,
) -> impl IntoElement + use<> {
    let quality = [
        ("Picture", file.picture.clone().unwrap_or_default()),
        ("Sound", file.sound.join(", ")),
        ("Subtitles", file.subtitles.join(", ")),
    ];
    let place = [
        ("Size", words::size(file.size_bytes)),
        ("File", full_path(file)),
    ];
    let id = SharedString::from(format!("file-{}", file.id));
    div()
        .id(id)
        .role(Role::Group)
        .aria_label(file.name.clone())
        .flex()
        .flex_col()
        .gap(px(if layout.is_narrow { NARROW_GAP } else { 20.0 }))
        .child(details(&quality, layout, palette))
        .child(
            div()
                .flex()
                .items_end()
                .gap(px(PICTURE_GAP))
                .child(details(&place, layout, palette).flex_1().min_w_0())
                .children(play.map(|play| div().flex_none().child(play))),
        )
}

/// Details beside each other, the first as wide as the poster above it; below each other in a
/// narrow window. Without those the file says nothing about.
fn details(known: &[(&'static str, String)], layout: Layout, palette: Palette) -> Div {
    let known = known.iter().filter(|(_, value)| !value.is_empty());
    let places = known.enumerate().map(|(index, (name, value))| {
        let detail = div()
            .min_w_0()
            .child(
                div()
                    .text_small()
                    .text_color(palette.ink3)
                    .child(said(*name)),
            )
            .child(said(value.clone()));
        if layout.is_narrow {
            detail
        } else if index == 0 {
            detail.w(px(PICTURE_WIDTH)).flex_none()
        } else {
            detail.flex_1()
        }
    });
    div()
        .flex()
        .map(|list| {
            if layout.is_narrow {
                list.flex_col().gap(px(NARROW_GAP))
            } else {
                list.gap(px(PICTURE_GAP))
            }
        })
        .children(places)
}

/// The folder is only told to the owner.
fn full_path(file: &FileDetails) -> String {
    let Some(folder) = &file.folder else {
        return file.name.clone();
    };
    let separator = if folder.contains('\\') { '\\' } else { '/' };
    format!(
        "{}{separator}{}",
        folder.trim_end_matches(separator),
        file.name
    )
}
