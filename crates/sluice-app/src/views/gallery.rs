//! Every building block on one page, to check the look in every color scheme.

mod lists;
mod samples;

use gpui_kit::{
    AnyElement, App, Context, InteractiveElement as _, IntoElement, ParentElement as _, Render,
    StatefulInteractiveElement as _, Styled as _, Window, div, px,
};
use sluice_core::FileKind;

use crate::{
    components::{
        ActionButton, ButtonKind, DockTab, FileEntry, FileRow, Status, ToolButton, Transfer,
        TransferState, dock, file_icon, mono_box, server_icon, status_text, transfer_table,
    },
    strings, theme,
};

/// An invented fingerprint.
const FINGERPRINT: &str = "SHA256:h7KcW2xPq9BtZ4nVrE1sLmD8yGfUo5JaTi3NbXw6RvQ";

/// The component gallery.
pub(crate) struct Gallery {
    lists: lists::Lists,
}

impl Gallery {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            lists: lists::Lists::new(window, cx),
        }
    }
}

fn preview_rows() -> impl Iterator<Item = FileRow> {
    let rows = [
        ("projekte", true, None),
        ("index.html", false, Some(Status::Changed)),
        ("kontakt.html", false, None),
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
                note: (name == "kontakt.html").then(|| strings::OPEN_IN_EDITOR.into()),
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
            server: "web-01".into(),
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
    let words =
        [Status::New, Status::Changed, Status::ServerNewer].map(|status| status_text(status, cx));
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

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = theme::current(cx).colors.clone();
        let content = div()
            .w_full()
            .max_w(px(820.))
            .mx_auto()
            .flex()
            .flex_col()
            .child(samples::tabs(cx))
            .child(parts(cx))
            .child(samples::dialog_parts(cx))
            .child(samples::search_parts(cx))
            .child(
                div()
                    .mt(px(16.))
                    .p(px(6.))
                    .rounded(px(11.))
                    .bg(c.bg)
                    .children(preview_rows()),
            )
            .child(self.lists.element(cx))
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
                    .child(mono_box(FINGERPRINT, cx)),
            )
            .child(samples::terminal(cx))
            .child(div().mt(px(16.)).h(px(190.)).child(dock(
                vec![DockTab::new(
                    "gallery-transfers",
                    strings::TRANSFERS,
                    true,
                    |_, _| {},
                )],
                Vec::new(),
                transfer_table(TRANSFERS.len(), |range, _, _| transfers(range), cx),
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
