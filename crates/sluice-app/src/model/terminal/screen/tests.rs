#![allow(clippy::unwrap_used, reason = "a failing helper fails the test")]

use sluice_core::{CellColor, Screenful, Style, TerminalSize};
use sluice_remote::{Shell, ShellPeer, ShellRequest};

use super::{Grain, Screen, Spot};

fn screen(columns: u16, rows: u16) -> (Screen, Shell, ShellPeer) {
    let (shell, peer) = Shell::pair();
    let size = TerminalSize { columns, rows };
    (Screen::new(size, shell.input.clone()), shell, peer)
}

fn text(image: &Screenful, row: usize) -> String {
    let line: String = image.rows[row].iter().map(|cell| cell.c).collect();
    line.trim_end().to_owned()
}

fn spot(row: usize, column: usize) -> Spot {
    Spot {
        row,
        column,
        right_half: false,
    }
}

#[test]
fn shows_text_with_its_colors() {
    let (mut screen, _shell, _peer) = screen(20, 3);

    screen.feed(b"ok \x1b[1;31mfail\x1b[0m \x1b[7mx");

    let image = screen.image();
    assert_eq!(text(&image, 0), "ok fail x");
    let failed = &image.rows[0][3];
    assert_eq!(failed.ink, CellColor::Indexed(1));
    assert!(failed.style.has(Style::BOLD));
    let inverted = &image.rows[0][8];
    assert_eq!(inverted.ink, CellColor::Background);
    assert_eq!(inverted.fill, CellColor::Text);
    assert_eq!(image.cursor.map(|cursor| cursor.column), Some(9));
}

#[test]
fn wide_characters_take_two_columns() {
    let (mut screen, _shell, _peer) = screen(10, 2);

    screen.feed("漢a".as_bytes());

    let image = screen.image();
    assert_eq!(image.rows[0][0].width, 2);
    assert_eq!(image.rows[0][1].c, 'a');
    assert_eq!(image.rows[0].len(), 9);
}

#[test]
fn scrolls_back_through_what_has_left_the_screen() {
    let (mut screen, _shell, _peer) = screen(10, 2);
    screen.feed(b"one\r\ntwo\r\nthree\r\nfour");

    screen.scroll(5);

    let image = screen.image();
    assert_eq!(text(&image, 0), "one");
    assert_eq!((image.above, image.history), (2, 2));
    assert_eq!(image.cursor, None);
}

#[test]
fn copies_what_is_selected() {
    let (mut screen, _shell, _peer) = screen(20, 2);
    screen.feed(b"deploy to /var/www");

    screen.select(spot(0, 0), Grain::Character);
    screen.select_to(Spot {
        row: 0,
        column: 5,
        right_half: true,
    });
    assert_eq!(screen.selected_text().as_deref(), Some("deploy"));
    assert!(screen.image().rows[0][0].selected);

    screen.select(spot(0, 8), Grain::Line);
    assert_eq!(
        screen.selected_text().as_deref(),
        Some("deploy to /var/www\n")
    );

    screen.select(spot(0, 3), Grain::Character);
    assert_eq!(screen.selected_text(), None);
}

#[test]
fn a_link_runs_on_into_the_next_line() {
    let (mut screen, _shell, _peer) = screen(12, 4);
    screen.feed(b"a https://example.com/x ok");

    let link = screen.link(spot(1, 2)).unwrap();

    assert_eq!(link.url, "https://example.com/x");
    assert_eq!(link.cells, vec![(0, 2..12), (1, 0..11)]);
    assert_eq!(screen.link(spot(0, 0)), None);
}

#[test]
fn answers_where_the_cursor_is() {
    let (mut screen, _shell, mut peer) = screen(10, 2);

    screen.feed(b"ab\x1b[6n");

    let reply = peer.requests.try_recv().ok();
    assert_eq!(reply, Some(ShellRequest::Data(b"\x1b[1;3R".to_vec())));
}

#[test]
fn the_server_cannot_read_the_clipboard() {
    let (mut screen, _shell, mut peer) = screen(10, 2);

    screen.feed(b"\x1b]52;c;?\x07\x1b]52;c;aGk=\x07");

    assert!(peer.requests.try_recv().is_err());
}
