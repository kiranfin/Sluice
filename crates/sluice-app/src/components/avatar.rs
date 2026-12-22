//! The colored initial that stands for a server.

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement as _, ParentElement as _, SharedString, Styled as _,
    div, px,
};

use crate::theme;

/// Color of an avatar, chosen by the user per server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AvatarTint {
    /// Blue.
    Blue,
    /// Orange.
    Orange,
    /// Violet.
    Violet,
    /// Teal.
    Teal,
}

impl AvatarTint {
    /// The color number `index`, repeating after the last.
    #[must_use]
    pub fn number(index: u8) -> Self {
        [Self::Blue, Self::Orange, Self::Violet, Self::Teal][usize::from(index % 4)]
    }
}

/// The first letter of `name` on a colored square.
pub fn avatar(name: &str, tint: AvatarTint, cx: &App) -> AnyElement {
    let c = &theme::current(cx).colors;
    let (fill, ink) = match tint {
        AvatarTint::Blue => (c.kind_folder, c.kind_folder_ink),
        AvatarTint::Orange => (c.kind_code, c.kind_code_ink),
        AvatarTint::Violet => (c.kind_image, c.kind_image_ink),
        AvatarTint::Teal => (c.kind_config, c.kind_config_ink),
    };
    let initial: SharedString = name
        .chars()
        .next()
        .map_or_else(String::new, |letter| letter.to_uppercase().collect())
        .into();
    div()
        .size(px(30.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(9.))
        .bg(fill)
        .text_color(ink)
        .font_weight(FontWeight::SEMIBOLD)
        .child(initial)
        .into_any_element()
}
