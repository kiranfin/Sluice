//! Risk test: does a list with 10,000 rows scroll without dropping frames?
//!
//! `cargo run --release -p sluice-app --example scroll_bench`
//! Opens the showcase, jumps further down on every frame and prints the frame times.

#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use gpui_kit::{AppContext as _, Entity, Window, WindowOptions};
use sluice_app::{app, views::showcase::Showcase};

const FRAMES: usize = 600;

fn main() {
    gpui_kit::application().run(|cx| {
        app::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
            let view = cx.new(Showcase::new);
            next_frame(view.clone(), Vec::with_capacity(FRAMES), window);
            view
        })
        .detach();
        cx.activate(true);
    });
}

fn next_frame(view: Entity<Showcase>, mut times: Vec<Instant>, window: &mut Window) {
    window.on_next_frame(move |window, cx| {
        times.push(Instant::now());
        if times.len() == FRAMES {
            report(&times);
            cx.quit();
            return;
        }
        view.update(cx, |showcase, cx| {
            // A different screen full of rows on every frame: the worst case.
            let row = times.len() * showcase.local_rows() / FRAMES;
            showcase.scroll_local_to(row, cx);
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
