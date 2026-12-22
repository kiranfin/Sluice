//! The colored square in front of a file name.

use gpui_kit::{AnyElement, App, IntoElement as _, ParentElement as _, Styled as _, div, px, svg};
use sluice_core::FileKind;

use crate::theme::{self, Tint};

/// A tile sized for the current row height.
pub fn file_tile(kind: FileKind, cx: &App) -> AnyElement {
    let theme = theme::current(cx);
    let c = &theme.colors;
    let (icon, tint) = match kind {
        FileKind::Folder => (
            "icons/folder.svg",
            Tint {
                fill: c.kind_folder,
                ink: c.kind_folder_ink,
            },
        ),
        FileKind::Code => (
            "icons/code.svg",
            Tint {
                fill: c.kind_code,
                ink: c.kind_code_ink,
            },
        ),
        FileKind::Image => (
            "icons/image.svg",
            Tint {
                fill: c.kind_image,
                ink: c.kind_image_ink,
            },
        ),
        FileKind::Text => (
            "icons/text.svg",
            Tint {
                fill: c.kind_text,
                ink: c.kind_text_ink,
            },
        ),
        FileKind::Config => (
            "icons/config.svg",
            Tint {
                fill: c.kind_config,
                ink: c.kind_config_ink,
            },
        ),
    };
    div()
        .size(px(f32::from(theme.appearance.density.tile_size())))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(9.))
        .bg(tint.fill)
        .child(svg().path(icon).size(px(16.)).text_color(tint.ink))
        .into_any_element()
}
