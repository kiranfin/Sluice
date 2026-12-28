//! Risk test: does a list with 10,000 and with 50,000 rows scroll without dropping frames,
//! in German and in English?
//!
//! `cargo run --release -p sluice-app --example scroll_bench`
//! Shows a file list and prints the frame times of three rounds: it jumps further down on
//! every frame, does the same with every row selected, and is turned by the wheel.

#![allow(clippy::print_stdout)]

use std::{
    ops::Range,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui_kit::{
    AppContext as _, Context, Entity, IntoElement, ParentElement as _, PlatformInput, Render,
    ScrollDelta, ScrollEvent, ScrollStrategy, Styled as _, UniformListScrollHandle, Window,
    WindowOptions, div, point,
};
use sluice_app::{
    app,
    components::{FileEntry, FileRow, SmoothScroll, file_list},
    strings, theme,
};
use sluice_core::{Entry, FileKind, UiLanguage};

/// The lists that are tried, one after the other, each with all three rounds.
const CASES: [(usize, UiLanguage); 3] = [
    (10_000, UiLanguage::German),
    (50_000, UiLanguage::German),
    (50_000, UiLanguage::English),
];
const FRAMES: usize = 600;
/// A notch of the wheel comes this often, in frames; faster than one arrives.
const NOTCH_EVERY: usize = 5;

/// What one round of frames does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Round {
    Jumping,
    Selected,
    Wheel,
}

struct Bench {
    files: Rc<Vec<FileEntry>>,
    /// The same as the column holds them, for what every selected row carries.
    entries: Rc<Vec<Entry>>,
    round: Round,
    /// Which of [`CASES`] is on screen.
    case: usize,
    scroll: UniformListScrollHandle,
}

impl Bench {
    fn new(case: usize) -> Self {
        let (rows, language) = CASES[case];
        strings::speak(language);
        let (size, date) = match language {
            UiLanguage::German => ("8,4 KB", "18. Dez."),
            UiLanguage::English => ("8.4 KB", "18 Dec"),
        };
        let files = (0..rows).map(|number| {
            let extension = ["html", "css", "jpg", "txt", "json"][number % 5];
            let name = format!("datei-{number:05}.{extension}");
            FileEntry {
                kind: FileKind::of(&name, false),
                name: name.into(),
                marked: Vec::new(),
                size: size.into(),
                date: date.into(),
                status: None,
                note: None,
                hidden: false,
            }
        });
        let files: Vec<FileEntry> = files.collect();
        let entries = files
            .iter()
            .map(|file| Entry::file(&file.name, 8_600, None))
            .collect();
        Self {
            files: Rc::new(files),
            entries: Rc::new(entries),
            round: Round::Jumping,
            case,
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
        let count = files.len();
        let selected = self.round == Round::Selected;
        // Once for all rows, as the column does it.
        let carried: Rc<Vec<Entry>> = Rc::new(if selected {
            self.entries.iter().cloned().collect()
        } else {
            Vec::new()
        });
        let rows = move |range: Range<usize>, _: &mut Window, _: &mut gpui_kit::App| {
            range
                .filter_map(|index| {
                    let entry = files.get(index)?.clone();
                    let row = FileRow::new(("row", index), entry, selected, |_, _, _| {});
                    let value = Rc::clone(&carried);
                    Some(row.draggable(value, count.to_string().into(), selected))
                })
                .collect()
        };
        let colors = &theme::current(cx).colors;
        let list = div()
            .size_full()
            .bg(colors.panel)
            .text_color(colors.text)
            .child(file_list("bench", count, &self.scroll, rows));
        SmoothScroll::new(list)
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        app::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let view = cx.new(|_| Bench::new(0));
            next_frame(view.clone(), Vec::with_capacity(FRAMES), window);
            view
        })
        .detach();
        cx.activate(true);
    });
}

/// One notch of the wheel down, in the middle of the window.
fn turn(window: &mut Window, cx: &mut gpui_kit::App) {
    let size = window.viewport_size();
    let event = ScrollEvent {
        position: point(size.width / 2., size.height / 2.),
        delta: ScrollDelta::Lines(point(0., -3.)),
        ..ScrollEvent::default()
    };
    window.dispatch_event(PlatformInput::Scroll(event), cx);
}

fn next_frame(view: Entity<Bench>, mut times: Vec<Instant>, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        times.push(Instant::now());
        let round = view.read(cx).round;
        if times.len() == FRAMES {
            let case = view.read(cx).case;
            report(CASES[case], round, &times);
            times.clear();
            let next = match round {
                Round::Jumping => Some((case, Round::Selected)),
                Round::Selected => Some((case, Round::Wheel)),
                Round::Wheel => (case + 1 < CASES.len()).then_some((case + 1, Round::Jumping)),
            };
            let Some((case, round)) = next else {
                return cx.quit();
            };
            view.update(cx, |bench, cx| {
                if bench.case != case {
                    *bench = Bench::new(case);
                }
                bench.round = round;
                bench.scroll.scroll_to_item(0, ScrollStrategy::Top);
                cx.notify();
            });
        } else if round == Round::Wheel {
            if times.len() % NOTCH_EVERY == 1 {
                turn(window, cx);
            }
            view.update(cx, |_, cx| cx.notify());
        } else {
            view.update(cx, |bench, cx| {
                // A different screen full of rows on every frame: the worst case.
                bench.scroll_to(times.len() * bench.files.len() / FRAMES, cx);
            });
        }
        next_frame(view, times, window);
    });
}

fn report((rows, language): (usize, UiLanguage), round: Round, times: &[Instant]) {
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
        "{rows} rows, {language:?}, {round:?}: {} frames, median {median:?}, 95% {:?}, 99% {:?}, slowest {:?}, late {late}",
        frames.len(),
        at(95),
        at(99),
        at(100),
    );
}
