//! Invented data that makes the showcase look like the mockup.

use sluice_core::FileKind;

use crate::components::{FileEntry, Status, Transfer};

pub(super) const SERVER_NAME: &str = "web-01";
pub(super) const LOCAL_PATH: &str = "Projekte / portfolio / dist";
pub(super) const REMOTE_PATH: &str = "var / www / portfolio";
pub(super) const FINGERPRINT: &str = "SHA256:h7KcW2xPq9BtZ4nVrE1sLmD8yGfUo5JaTi3NbXw6RvQ";

/// Rows of the local list; enough to show that only visible rows cost anything.
const LOCAL_ROWS: usize = 10_000;

type Sample = (&'static str, &'static str, &'static str, Option<Status>);

const LOCAL: [Sample; 11] = [
    ("assets", "14 Dateien", "Heute, 18:55", None),
    ("fonts", "4 Dateien", "2. Dez.", None),
    ("projekte", "9 Dateien", "Heute, 18:55", None),
    (
        "index.html",
        "8,4 KB",
        "Heute, 18:55",
        Some(Status::Changed),
    ),
    (
        "kontakt.html",
        "5,9 KB",
        "Heute, 18:55",
        Some(Status::Changed),
    ),
    (
        "leistungen.html",
        "7,2 KB",
        "Heute, 18:51",
        Some(Status::New),
    ),
    ("vorschau.jpg", "1,8 MB", "20. Dez.", Some(Status::New)),
    ("404.html", "3,1 KB", "18. Dez.", None),
    ("favicon.svg", "1,2 KB", "14. Nov.", None),
    ("robots.txt", "96 B", "14. Nov.", None),
    ("sitemap.xml", "2,7 KB", "18. Dez.", None),
];

const REMOTE: [Sample; 11] = [
    ("assets", "14 Dateien", "18. Dez.", None),
    ("fonts", "4 Dateien", "2. Dez.", None),
    ("logs", "6 Dateien", "Heute, 19:40", None),
    ("projekte", "9 Dateien", "18. Dez.", None),
    ("404.html", "3,1 KB", "18. Dez.", None),
    ("favicon.svg", "1,2 KB", "14. Nov.", None),
    ("index.html", "8,2 KB", "18. Dez.", None),
    ("kontakt.html", "5,7 KB", "18. Dez.", None),
    ("nginx.conf", "1,6 KB", "Heute, 19:42", None),
    ("robots.txt", "96 B", "14. Nov.", None),
    ("sitemap.xml", "2,7 KB", "18. Dez.", None),
];

fn entry((name, size, date, status): Sample) -> FileEntry {
    FileEntry {
        name: name.into(),
        kind: FileKind::of(name, !name.contains('.')),
        size: size.into(),
        date: date.into(),
        status,
    }
}

pub(super) fn local_files() -> Vec<FileEntry> {
    let generated = (LOCAL.len()..LOCAL_ROWS).map(|number| {
        let extension = ["html", "css", "jpg", "txt", "json"][number % 5];
        let name = format!("datei-{number:05}.{extension}");
        FileEntry {
            kind: FileKind::of(&name, false),
            name: name.into(),
            size: format!("{},{} KB", number % 90 + 1, number % 10).into(),
            date: "18. Dez.".into(),
            status: None,
        }
    });
    LOCAL.into_iter().map(entry).chain(generated).collect()
}

pub(super) fn remote_files() -> Vec<FileEntry> {
    REMOTE.into_iter().map(entry).collect()
}

pub(super) fn transfers() -> Vec<Transfer> {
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
