//! The look settings and every building block on one page.

use gpui_kit::{
    AnyElement, App, Context, ElementId, FontWeight, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use sluice_core::{Accent, Appearance, ColorScheme, Density, FileKind, Typeface};

use crate::{
    components::{
        ActionButton, AvatarTint, ButtonKind, FileEntry, FileRow, Segmented, Status, Transfer,
        avatar, file_tile, fingerprint_box, status_tag, transfer_popover,
    },
    strings, theme,
};

/// An invented fingerprint.
const FINGERPRINT: &str = "SHA256:h7KcW2xPq9BtZ4nVrE1sLmD8yGfUo5JaTi3NbXw6RvQ";

/// The component gallery.
pub(crate) struct Gallery;

/// Applies one changed look setting and redraws.
fn change_look(change: impl FnOnce(&mut Appearance), cx: &mut Context<Gallery>) {
    let mut appearance = theme::current(cx).appearance;
    change(&mut appearance);
    theme::apply(appearance, cx);
    cx.notify();
}

fn preview_rows() -> impl Iterator<Item = FileRow> {
    let rows = [
        ("projekte", true, None),
        ("index.html", false, Some(Status::Changed)),
        ("kontakt.html", false, Some(Status::Open)),
        ("vorschau.jpg", false, Some(Status::New)),
    ];
    rows.into_iter()
        .enumerate()
        .map(|(index, (name, folder, status))| {
            let entry = FileEntry {
                name: name.into(),
                kind: FileKind::of(name, folder),
                size: "8,4 KB".into(),
                date: "Heute, 18:55".into(),
                status,
            };
            FileRow::new(("preview", index), entry, index == 1, |_, _, _| {})
        })
}

fn transfers() -> Vec<Transfer> {
    [
        ("vorschau.jpg", "62 % von 1,8 MB", 62),
        ("leistungen.html", "Wartet", 0),
        ("index.html", "Hochgeladen", 100),
    ]
    .into_iter()
    .map(|(name, info, percent)| Transfer {
        name: name.into(),
        kind: FileKind::of(name, false),
        info: info.into(),
        percent,
    })
    .collect()
}

fn setting(
    (name, info): (&'static str, &'static str),
    control: impl IntoElement,
    cx: &App,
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

fn settings(cx: &mut Context<Gallery>) -> [AnyElement; 4] {
    let appearance = theme::current(cx).appearance;
    let view = cx.entity();
    macro_rules! pick {
        ($field:ident) => {{
            let view = view.clone();
            move |value, _: &mut Window, cx: &mut App| {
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

fn parts(cx: &App) -> AnyElement {
    let buttons = [
        (strings::UPLOAD, ButtonKind::Primary),
        (strings::RENAME, ButtonKind::Quiet),
        (strings::DELETE, ButtonKind::QuietDanger),
        (strings::EDIT, ButtonKind::Subtle),
        (strings::REMOVE, ButtonKind::Danger),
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
    let avatars = ["web-01", "staging", "nas-keller", "drucker"]
        .into_iter()
        .zip(0..)
        .map(|(name, number)| avatar(name, AvatarTint::number(number), cx));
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

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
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
                    .children(preview_rows()),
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
                    .child(fingerprint_box(FINGERPRINT, cx)),
            )
            .child(div().mt(px(16.)).child(transfer_popover(&transfers(), cx)));
        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .rounded(px(20.))
            .bg(c.panel)
            .px(px(32.))
            .py(px(24.))
            .child(content)
    }
}
