//! Bundled icons, and the words that explain a button without any.

use gpui_kit::{
    AnyView, App, Rgba, SharedString, Styled as _, Svg, Window, component::tooltip::Tooltip, px,
    svg,
};
use sluice_core::{FileKind, ServerIcon};

use crate::theme;

/// The icon `name` from `assets/icons` in the size every line of the app uses.
#[must_use]
pub fn icon(name: &'static str, color: Rgba) -> Svg {
    svg()
        .path(format!("icons/{name}.svg"))
        .size(px(16.))
        .flex_shrink_0()
        .text_color(color)
}

/// The icon in front of a file name, colored by kind.
pub fn file_icon(kind: FileKind, cx: &App) -> Svg {
    let c = &theme::current(cx).colors;
    let (name, color) = match kind {
        FileKind::Folder => ("folder", c.kind_folder),
        FileKind::Code => ("code", c.kind_code),
        FileKind::Image => ("image", c.kind_image),
        FileKind::Text => ("text", c.kind_text),
        FileKind::Config => ("config", c.kind_config),
    };
    icon(name, color)
}

/// The colors a server can have. The saved number counts into them, so only append.
pub fn server_colors(cx: &App) -> [Rgba; 7] {
    let c = &theme::current(cx).colors;
    [
        c.kind_folder,
        c.kind_code,
        c.kind_image,
        c.kind_config,
        c.status_changed,
        c.bad,
        c.kind_text,
    ]
}

/// The icon of a server in the color number `color`, repeating after the last.
pub fn server_icon(picture: ServerIcon, color: u8, cx: &App) -> Svg {
    let colors = server_colors(cx);
    let name = match picture {
        ServerIcon::Server => "server",
        ServerIcon::Globe => "globe",
        ServerIcon::Cloud => "cloud",
        ServerIcon::Database => "database",
        ServerIcon::Home => "home",
        ServerIcon::Computer => "pc",
        ServerIcon::Terminal => "term",
        ServerIcon::Code => "code",
        ServerIcon::Cart => "cart",
        ServerIcon::Star => "star",
    };
    icon(name, colors[usize::from(color) % colors.len()])
}

/// A tooltip saying `text`.
pub(super) fn hint(text: SharedString) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |window, cx| {
        Tooltip::new(text.clone())
            .text_size(px(12.))
            .build(window, cx)
    }
}
