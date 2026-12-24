//! Risk test: does a list with 10,000 rows scroll without dropping frames?
//!
//! `cargo run --release -p sluice-app --example scroll_bench`
//! Shows a file list, jumps further down on every frame and prints the frame times.

#![allow(clippy::print_stdout)]

use std::{
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, Render, ScrollStrategy,
    Styled as _, UniformListScrollHandle, Window, WindowOptions, div,
};
use sluice_app::{
    app,
    components::{FileEntry, FileRow, file_list},
    theme,
};
use sluice_core::FileKind;

const ROWS: usize = 10_000;
const FRAMES: usize = 600;

struct Bench {
    files: Rc<Vec<FileEntry>>,
    scroll: UniformListScrollHandle,
}

impl Bench {
    fn new() -> Self {
        let files = (0..ROWS).map(|number| {
            let extension = ["html", "css", "jpg", "txt", "json"][number % 5];
            let name = format!("datei-{number:05}.{extension}");
            FileEntry {
                kind: FileKind::of(&name, false),
                name: name.into(),
                marked: Vec::new(),
                size: "8,4 KB".into(),
                date: "18. Dez.".into(),
                status: None,
                note: None,
                hidden: false,
            }
        });
        Self {
            files: Rc::new(files.collect()),
            scroll: UniformListScrollHandle::new(),
        }
    }

    fn scroll_to(&mut self, row: usize, cx: &mut Context<Self>) {
        self.scroll.scroll_to_item_strict(row, ScrollStrategy::Top);
        cx.notify();
    }
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let files = Rc::clone(&self.files);
        let rows = move |range: Range<usize>, _: &mut Window, _: &mut gpui_kit::App| {
            range
                .filter_map(|index| {
                    let entry = files.get(index)?.clone();
                    Some(FileRow::new(("row", index), entry, false, |_, _, _| {}))
                })
                .collect()
        };
        let colors = &theme::current(cx).colors;
        div()
            .size_full()
            .bg(colors.panel)
            .text_color(colors.text)
            .child(file_list("bench", ROWS, &self.scroll, rows))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        app::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let view = cx.new(|_| Bench::new());
            next_frame(view.clone(), Vec::with_capacity(FRAMES), window);
            view
        })
        .detach();
        cx.activate(true);
    });
}

fn next_frame(view: Entity<Bench>, mut times: Vec<Instant>, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        times.push(Instant::now());
        if times.len() == FRAMES {
            report(&times);
            cx.quit();
            return;
        }
        view.update(cx, |bench, cx| {
            // A different screen full of rows on every frame: the worst case.
            bench.scroll_to(times.len() * ROWS / FRAMES, cx);
        });
        next_frame(view, times, window);
    });
}

fn report(times: &[Instant]) {
    // The first frames include opening the window.
    let mut frames: Vec<Duration> = times.windows(2).skip(10).map(|w| w[1] - w[0]).collect();
    frames.sort_unstable();
    let at = |percent: usize| frames[(frames.len() - 1) * percent / 100];
    let median = at(50);
    let late = frames
        .iter()
        .filter(|frame| **frame > median * 3 / 2)
        .count();
    println!(
        "{} frames: median {median:?}, 95% {:?}, 99% {:?}, slowest {:?}, late {late}",
        frames.len(),
        at(95),
        at(99),
        at(100),
    );
}
