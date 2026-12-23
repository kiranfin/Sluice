//! The look settings and every building block on one page.

use gpui_kit::{
    AnyElement, App, Context, FontWeight, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use sluice_core::{Accent, Appearance, ColorScheme, Density, FileKind, Typeface};

use crate::{
    components::{
        ActionButton, ButtonKind, FileEntry, FileRow, MessageKind, Segmented, Status, ToolButton,
        Transfer, TransferState, file_icon, fingerprint_box, form_row, message, path_box,
        server_icon, status_text, transfer_panel,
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
                hidden: false,
            };
            FileRow::new(("preview", index), entry, index == 1, |_, _, _| {}).with_status(true)
        })
}

const TRANSFERS: [(&str, &str, u8, TransferState); 3] = [
    ("vorschau.jpg", strings::UPLOADING, 62, TransferState::Busy),
    ("leistungen.html", strings::WAITING, 0, TransferState::Busy),
    ("index.html", strings::UPLOADED, 100, TransferState::Done),
];

fn transfers(range: std::ops::Range<usize>) -> Vec<Transfer> {
    TRANSFERS[range]
        .iter()
        .map(|&(name, status, percent, state)| Transfer {
            name: name.into(),
            kind: FileKind::of(name, false),
            target: "/var/www/portfolio".into(),
            size: "1,8 MB".into(),
            status: status.into(),
            percent,
            state,
            action: None,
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
        .min_h(px(48.))
        .child(
            div()
                .child(div().font_weight(FontWeight::MEDIUM).child(name))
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

fn tools() -> [ToolButton; 5] {
    let tool = |id, icon, label| ToolButton::new(id, icon, label, |_, _, _| {});
    [
        tool("tool-main", "upload-all", strings::UPLOAD_ALL).main(5),
        tool("tool", "upload", strings::UPLOAD),
        tool("tool-off", "rename", strings::RENAME).enabled(false),
        tool("tool-on", "transfers", strings::TRANSFERS).switched_on(true),
        tool("tool-icon", "trash", strings::DELETE).icon_only(true),
    ]
}

fn parts(cx: &App) -> AnyElement {
    let buttons = [
        ("button", strings::CONNECT, ButtonKind::Primary),
        ("button-secondary", strings::CANCEL, ButtonKind::Secondary),
        (
            "button-remove",
            strings::REMOVE,
            ButtonKind::SecondaryDanger,
        ),
        ("button-danger", strings::OVERWRITE, ButtonKind::Danger),
    ]
    .map(|(id, label, kind)| ActionButton::new(id, label, kind));
    let words = [
        Status::New,
        Status::Changed,
        Status::Open,
        Status::ServerNewer,
    ]
    .map(|status| status_text(status, cx));
    let files = [
        FileKind::Folder,
        FileKind::Code,
        FileKind::Image,
        FileKind::Text,
        FileKind::Config,
    ]
    .map(|kind| file_icon(kind, cx));
    let servers = [0, 1, 2, 3].map(|color| server_icon(color, cx));
    let row = || div().flex().items_center().gap(px(8.));
    div()
        .mt(px(12.))
        .flex()
        .flex_col()
        .gap(px(14.))
        .child(row().children(tools()))
        .child(row().children(buttons))
        .child(row().gap(px(16.)).children(words))
        .child(row().children(files).children(servers))
        .into_any_element()
}

/// The parts of forms and of questions that need a closer look.
fn dialog_parts(cx: &App) -> AnyElement {
    let folder = form_row(
        strings::FIELD_LOCAL_DIR,
        div().flex().child(path_box(None, strings::HOME_FOLDER, cx)),
    );
    let explained = vec![div().child(strings::UNKNOWN_BODY).into_any_element()];
    let question = message(
        MessageKind::Question,
        strings::unknown_title("web-01"),
        explained,
        cx,
    );
    let warning = message(
        MessageKind::Warning,
        strings::changed_title("web-01"),
        Vec::new(),
        cx,
    );
    div()
        .mt(px(16.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .child(folder)
        .child(question)
        .child(warning)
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
            .child(dialog_parts(cx))
            .child(
                div()
                    .mt(px(16.))
                    .p(px(6.))
                    .rounded(px(11.))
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
            .child(div().mt(px(16.)).child(transfer_panel(
                TRANSFERS.len(),
                |range, _, _| transfers(range),
                Vec::new(),
                cx,
            )));
        div()
            .id("gallery")
            .size_full()
            .overflow_y_scroll()
            .rounded(px(11.))
            .bg(c.panel)
            .px(px(24.))
            .py(px(16.))
            .child(content)
    }
}
