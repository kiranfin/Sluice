//! The look settings and every building block on one page.

use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
};
use sluice_core::{Accent, ColorScheme, Density, FileKind, Typeface};

use super::{Showcase, change_look, sample};
use crate::{
    components::{
        ActionButton, AvatarTint, ButtonKind, FileRow, Segmented, Status, avatar, file_tile,
        fingerprint_box, status_tag, transfer_popover,
    },
    strings, theme,
};

pub(super) fn header() -> (AnyElement, Vec<AnyElement>) {
    let title = div()
        .text_size(px(22.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(strings::GALLERY_PARTS)
        .into_any_element();
    (title, Vec::new())
}

pub(super) fn render(_: &Showcase, cx: &mut Context<Showcase>) -> AnyElement {
    let c = theme::current(cx).colors.clone();
    let preview = sample::local_files()
        .into_iter()
        .skip(2)
        .take(4)
        .enumerate()
        .map(|(index, entry)| FileRow::new(("preview", index), entry, index == 1, |_, _, _| {}));
    let content = div()
        .w_full()
        .max_w(px(820.))
        .mx_auto()
        .flex()
        .flex_col()
        .children(settings(cx))
        .child(parts(cx))
        .child(
            div()
                .mt(px(16.))
                .p(px(10.))
                .rounded(px(18.))
                .bg(c.bg)
                .children(preview),
        )
        .child(
            div()
                .mt(px(16.))
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .text_color(c.muted)
                        .child(strings::GALLERY_FINGERPRINT),
                )
                .child(fingerprint_box(sample::FINGERPRINT, cx)),
        )
        .child(
            div()
                .mt(px(16.))
                .child(transfer_popover(&sample::transfers(), cx)),
        );
    div()
        .id("gallery")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .rounded(px(20.))
        .bg(c.panel)
        .px(px(32.))
        .py(px(24.))
        .child(content)
        .into_any_element()
}

fn setting(
    (name, info): (&'static str, &'static str),
    control: impl IntoElement,
    cx: &Context<Showcase>,
) -> AnyElement {
    let muted = theme::current(cx).colors.muted;
    div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(24.))
        .min_h(px(78.))
        .child(
            div()
                .child(div().font_weight(FontWeight::SEMIBOLD).child(name))
                .child(div().text_color(muted).child(info)),
        )
        .child(control)
        .into_any_element()
}

fn settings(cx: &mut Context<Showcase>) -> [AnyElement; 4] {
    let appearance = theme::current(cx).appearance;
    let view = cx.entity();
    macro_rules! pick {
        ($field:ident) => {{
            let view = view.clone();
            move |value, _: &mut gpui_kit::Window, cx: &mut gpui_kit::App| {
                view.update(cx, |_, cx| change_look(|look| look.$field = value, cx));
            }
        }};
    }
    let schemes = [
        (ColorScheme::Graphit, strings::SCHEME_GRAPHIT),
        (ColorScheme::Aubergine, strings::SCHEME_AUBERGINE),
        (ColorScheme::Hell, strings::SCHEME_HELL),
    ];
    let accents = [
        (Accent::Neutral, strings::ACCENT_NEUTRAL),
        (Accent::Blue, strings::ACCENT_BLUE),
        (Accent::Peach, strings::ACCENT_PEACH),
    ];
    let densities = [
        (Density::Compact, strings::DENSITY_COMPACT),
        (Density::Normal, strings::DENSITY_NORMAL),
        (Density::Airy, strings::DENSITY_AIRY),
    ];
    let typefaces =
        [Typeface::Geist, Typeface::Figtree, Typeface::SegoeUi].map(|face| (face, face.family()));
    [
        setting(
            strings::SCHEME,
            Segmented::new("scheme", &schemes, appearance.scheme, pick!(scheme)),
            cx,
        ),
        setting(
            strings::ACCENT,
            Segmented::new("accent", &accents, appearance.accent, pick!(accent)),
            cx,
        ),
        setting(
            strings::DENSITY,
            Segmented::new("density", &densities, appearance.density, pick!(density)),
            cx,
        ),
        setting(
            strings::TYPEFACE,
            Segmented::new("typeface", &typefaces, appearance.typeface, pick!(typeface)),
            cx,
        ),
    ]
}

fn parts(cx: &Context<Showcase>) -> AnyElement {
    let buttons = [
        (strings::UPLOAD, ButtonKind::Primary),
        (strings::RENAME, ButtonKind::Quiet),
        (strings::DELETE, ButtonKind::QuietDanger),
        (strings::EDIT, ButtonKind::Subtle),
    ]
    .map(|(label, kind)| ActionButton::new(ElementId::Name(label.into()), label, kind));
    let tags = [Status::New, Status::Changed, Status::Open].map(|status| status_tag(status, cx));
    let tiles = [
        FileKind::Folder,
        FileKind::Code,
        FileKind::Image,
        FileKind::Text,
        FileKind::Config,
    ]
    .map(|kind| file_tile(kind, cx));
    let avatars = [
        ("web-01", AvatarTint::Blue),
        ("staging", AvatarTint::Orange),
        ("nas-keller", AvatarTint::Violet),
        ("drucker", AvatarTint::Teal),
    ]
    .map(|(name, tint)| avatar(name, tint, cx));
    div()
        .mt(px(12.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(div().flex().gap(px(8.)).children(buttons))
        .child(div().flex().gap(px(8.)).children(tags))
        .child(div().flex().gap(px(8.)).children(tiles))
        .child(div().flex().gap(px(8.)).children(avatars))
        .into_any_element()
}
