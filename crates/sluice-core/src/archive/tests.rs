use super::*;

fn read(format: ListingFormat, lines: &[&str]) -> Result<ArchiveContents, Refusal> {
    let mut reading = ArchiveReading::new(format);
    for line in lines {
        reading.line(line)?;
    }
    reading.finish()
}

/// A listing of GNU `tar` with these entries, each given as type letter and name.
fn gnu(entries: &[(char, &str)]) -> Result<ArchiveContents, Refusal> {
    let lines: Vec<String> = entries
        .iter()
        .map(|(kind, name)| format!("{kind}rw-r--r-- 0/0 4 2026-12-27 12:00 {name}"))
        .collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    read(ListingFormat::GnuTar, &lines)
}

#[test]
fn an_archive_of_one_folder_is_counted() {
    let contents = read(
        ListingFormat::GnuTar,
        &[
            "drwxrwxr-x 1000/1000         0 2026-12-27 12:00 shop/",
            "-rw-rw-r-- 1000/1000       120 2026-12-27 12:00 shop/index.html",
            "-rw-rw-r-- 1000/1000         2 2026-12-27 12:00 shop/css/ü ö.css",
            "lrwxrwxrwx 1000/1000         0 2026-12-27 12:00 shop/in -> index.html",
            "hrw-rw-r-- 1000/1000         0 2026-12-27 12:00 shop/hard link to shop/index.html",
        ],
    )
    .unwrap();

    assert_eq!((contents.files, contents.folders), (4, 2));
    assert_eq!((contents.bytes, contents.entries), (122, 5));
    assert_eq!(contents.only_folder.as_deref(), Some("shop"));
    assert_eq!(contents.first[..2], ["shop/", "shop/index.html"]);
}

#[test]
fn files_beside_a_folder_are_not_in_one_folder() {
    let contents = gnu(&[('d', "shop/"), ('-', "readme.txt")]).unwrap();
    assert_eq!(contents.only_folder, None);
    // A single file is no folder either.
    assert_eq!(gnu(&[('-', "shop")]).unwrap().only_folder, None);
    // Names that start with "./" say the same.
    let contents = gnu(&[('d', "./shop/"), ('-', "./shop/a")]).unwrap();
    assert_eq!(contents.only_folder.as_deref(), Some("shop"));
}

#[test]
fn a_path_that_leads_out_is_refused_and_named() {
    for name in ["/etc/passwd", "../x", "shop/../../etc/cron.d/werbung"] {
        let refused = gnu(&[('-', name)]);
        assert_eq!(refused, Err(Refusal::Outside(name.into())), "{name}");
    }
    // GNU writes a backslash twice; it is a letter of the name there.
    assert!(gnu(&[('-', r"a\\..\\b")]).is_ok());
    let line = "-rw-r--r--  3.0 unx        3 tx        3 stor 26-Dec-27 12:00 a\\..\\..\\b";
    let refused = read(ListingFormat::InfoZip, &[line]);
    assert!(matches!(refused, Err(Refusal::Outside(_))));
}

#[test]
fn nothing_may_lie_below_what_is_no_folder() {
    let refused = gnu(&[('-', "shop/cache"), ('-', "shop/cache/leer.php")]);
    let entry = Refusal::BelowNonFolder("shop/cache/leer.php".into());
    assert_eq!(refused, Err(entry));

    let refused = gnu(&[('l', "out -> ."), ('d', "out/"), ('-', "out/x")]);
    assert!(matches!(refused, Err(Refusal::BelowNonFolder(_))));
}

#[test]
fn a_link_must_stay_in_the_folder_it_ends_up_in() {
    let out = |link: &str, target: &str| {
        Err(Refusal::LinkOutside {
            link: link.into(),
            target: target.into(),
        })
    };
    let refused = gnu(&[('l', "shop/uploads -> /etc"), ('-', "shop/a")]);
    assert_eq!(refused, out("shop/uploads", "/etc"));
    // Everything is in "shop", which becomes the new folder itself.
    let refused = gnu(&[('l', "shop/up -> ../other"), ('-', "shop/a")]);
    assert_eq!(refused, out("shop/up", "../other"));
    // With more than one thing at the top, the same target stays inside.
    assert!(gnu(&[('l', "shop/up -> ../other"), ('-', "other")]).is_ok());
    assert!(gnu(&[('l', "a/b/c -> ../d/../../e"), ('-', "e")]).is_ok());
    let refused = gnu(&[('h', "x link to ../../etc/shadow")]);
    assert!(matches!(refused, Err(Refusal::LinkOutside { .. })));
}

#[test]
fn a_link_line_that_could_mean_two_things_is_refused() {
    let refused = gnu(&[('l', "x -> y -> /etc")]);
    assert!(matches!(refused, Err(Refusal::Unreadable(_))));
}

#[test]
fn control_characters_in_a_name_are_refused_and_made_visible() {
    let refused = gnu(&[('-', r"shop/bild\n.php")]);
    assert_eq!(refused, Err(Refusal::ControlName("shop/bild␊.php".into())));

    let line = "-rw-rw-r--  3.0 unx        1 tx        1 stor 26-Dec-27 12:00 shop/nl^Jx";
    let refused = read(ListingFormat::InfoZip, &[line]);
    assert!(matches!(refused, Err(Refusal::ControlName(_))));
}

#[test]
fn names_outside_ascii_come_back_from_their_escapes() {
    let contents = gnu(&[('-', r"\303\274 \303\266.css")]).unwrap();
    assert_eq!(contents.first, ["ü ö.css"]);
}

#[test]
fn info_zip_shows_links_folders_and_encryption() {
    let listing = [
        "Archive:  s.zip",
        "Zip file size: 1381 bytes, number of entries: 3",
        "drwxrwxr-x  3.0 unx        0 bx        0 stor 26-Dec-27 12:00 shop/",
        "-rw----     2.0 fat      300 bx       90 defN 26-Dec-27 12:00 shop/a b.txt",
        "lrwxrwxrwx  3.0 unx        4 bx        4 stor 26-Dec-27 12:00 shop/out",
        "3 files, 304 bytes uncompressed, 94 bytes compressed:  69.1%",
    ];
    let contents = read(ListingFormat::InfoZip, &listing).unwrap();
    assert_eq!((contents.files, contents.folders), (2, 1));
    assert_eq!(contents.bytes, 304);

    let line = "-rw-rw-r--  3.0 unx        3 TX       15 stor 26-Dec-27 12:00 shop/index.html";
    let refused = read(ListingFormat::InfoZip, &[line]);
    assert_eq!(refused, Err(Refusal::Encrypted));
}

#[test]
fn busybox_unzip_is_read_between_its_dashes() {
    let listing = [
        "Archive:  s.zip",
        "  Length      Date    Time    Name",
        "---------  ---------- -----   ----",
        "        0  12-27-2026 12:00   shop/",
        "        3  12-27-2026 12:00   shop/a -> b",
        " --------                     -------",
        "        3                     2 files",
    ];
    let contents = read(ListingFormat::BusyZip, &listing).unwrap();
    assert_eq!((contents.files, contents.folders), (1, 1));
    assert_eq!(contents.first, ["shop/", "shop/a -> b"]);
}

#[test]
fn busybox_tar_shows_hard_links_as_files_that_point_somewhere() {
    let line = "-rw-r--r-- u/g         0 2026-12-27 12:00:45 shop/hard -> /etc/shadow";
    let refused = read(ListingFormat::BusyTar, &[line]);
    assert!(matches!(refused, Err(Refusal::LinkOutside { .. })));
}

#[test]
fn a_line_that_says_nothing_clear_refuses_the_archive() {
    // The rest of a name with a line break, as `BusyBox` writes it.
    let refused = read(ListingFormat::BusyTar, &["x"]);
    assert_eq!(refused, Err(Refusal::Unreadable("x".into())));
    let refused = read(ListingFormat::InfoZip, &["caution: something"]);
    assert!(matches!(refused, Err(Refusal::Unreadable(_))));
}

#[test]
fn the_ending_says_the_kind_and_what_the_folder_is_called() {
    assert_eq!(ArchiveKind::of("a.TAR.GZ"), Some(ArchiveKind::TarGz));
    assert_eq!(ArchiveKind::of("a.tgz"), Some(ArchiveKind::TarGz));
    assert_eq!(ArchiveKind::of("a.zip"), Some(ArchiveKind::Zip));
    assert_eq!(ArchiveKind::of("a.gz"), None);
    assert_eq!(bare_name("shop.tar.gz"), "shop");
    assert_eq!(bare_name(".zip"), "archiv");
    assert_eq!(bare_name("...zip"), "archiv");
    assert_eq!(bare_name("css"), "css");
}

#[test]
fn a_taken_name_gets_a_number() {
    let taken = |name: &str| ["shop", "shop (2)", "a.zip"].contains(&name);
    assert_eq!(free_name("shop", "", taken), "shop (3)");
    assert_eq!(free_name("a", ".zip", taken), "a (2).zip");
    assert_eq!(free_name("b", ".zip", taken), "b.zip");
}

#[test]
fn a_new_archive_ends_as_its_kind_says() {
    let cases = [
        ("shop", ArchiveKind::TarGz, "shop.tar.gz"),
        ("shop.TGZ", ArchiveKind::TarGz, "shop.TGZ"),
        ("shop.zip", ArchiveKind::Zip, "shop.zip"),
        ("shop.zip", ArchiveKind::TarGz, "shop.zip.tar.gz"),
    ];
    for (name, kind, expected) in cases {
        assert_eq!(named_as(name, kind), expected, "{name}");
    }
}

#[test]
fn only_so_many_names_are_packed_at_once() {
    let name = "a".repeat(95);
    let most = vec![name.as_str(); MOST_PACKED_LETTERS / 100];
    assert!(fits_one_command(most.iter().copied()));
    assert!(!fits_one_command(most.into_iter().chain(["b"])));
}
