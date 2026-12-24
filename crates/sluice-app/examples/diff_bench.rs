//! Risk test: does the kit's `Diff` stay smooth with files of 1 MB?
//!
//! `cargo run --release -p sluice-app --example diff_bench`
//! Compares two versions of a file, shows them side by side and goes from change to change.
//! Prints what the background and what the window has to do for it.

#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use gpui_kit::{
    AppContext as _, AsyncWindowContext, Bounds, Context, Entity, IntoElement, ParentElement as _,
    Render, Styled as _, WeakEntity, Window, WindowBounds, WindowOptions,
    component::diff::{Diff, DiffFile, DiffHunkSeparator, DiffMode, DiffState},
    div, px, size,
};
use similar::TextDiff;
use sluice_app::{app, theme};

const KB: usize = 1024;
/// Name, size and after how many lines one differs.
const CASES: [(&str, usize, usize); 4] = [
    ("64 KB, every 50th line", 64 * KB, 50),
    ("1 MB, every 1000th line", KB * KB, 1000),
    ("1 MB, every 50th line", KB * KB, 50),
    ("1 MB, every line", KB * KB, 1),
];
/// Lines shown around a change.
const CONTEXT: usize = 3;
/// After this the comparison gets coarser instead of slower.
const LIMIT: Duration = Duration::from_secs(2);
/// Changes that are jumped to.
const JUMPS: usize = 100;
/// Time between two jumps, in which the background goes on.
const PAUSE: Duration = Duration::from_millis(30);

struct Bench {
    shown: Option<Entity<DiffState>>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let surface = theme::current(cx).colors.code_surface();
        let diff = self.shown.as_ref().map(|state| {
            Diff::new(state)
                .header_visible(false)
                .hunk_separator(DiffHunkSeparator::Simple)
                .size_full()
        });
        div().size_full().bg(surface).children(diff)
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        app::init(cx);
        let bounds = Bounds::centered(None, size(px(1440.), px(900.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..WindowOptions::default()
        };
        gpui_kit::open_window(options, cx, |window, cx| {
            let view = cx.new(|_| Bench { shown: None });
            let weak = view.downgrade();
            window
                .spawn(cx, async move |cx| {
                    for (name, bytes, every) in CASES {
                        measure(&weak, name, bytes, every, cx).await;
                    }
                    cx.update(|_, cx| cx.quit()).ok();
                })
                .detach();
            view
        })
        .detach();
        cx.activate(true);
    });
}

/// Two versions of a file of about `bytes` bytes, in which one of `every` lines differs.
fn versions(bytes: usize, every: usize) -> (String, String) {
    let (mut old, mut new) = (String::new(), String::new());
    for number in 0.. {
        if old.len() >= bytes {
            break;
        }
        let line = format!("  <p id=\"absatz-{number}\">Ein Absatz mit etwas Text.</p>\n");
        old.push_str(&line);
        if number % every == 0 {
            new.push_str(&line.replace("etwas", "mehr"));
        } else {
            new.push_str(&line);
        }
    }
    (old, new)
}

/// The differences as a patch, in which the names are never those of the server.
fn patch(old: &str, new: &str) -> String {
    TextDiff::configure()
        .timeout(LIMIT)
        .diff_lines(old, new)
        .unified_diff()
        .context_radius(CONTEXT)
        .header("a/file", "b/file")
        .to_string()
}

async fn measure(
    view: &WeakEntity<Bench>,
    name: &str,
    bytes: usize,
    every: usize,
    cx: &mut AsyncWindowContext,
) {
    let (old, new) = versions(bytes, every);
    let started = Instant::now();
    let patch = patch(&old, &new);
    let compared = started.elapsed();
    let files = match DiffFile::parse(&patch) {
        Ok(files) => files,
        Err(error) => return println!("{name}: {error}"),
    };
    let parsed = started.elapsed().saturating_sub(compared);
    let opened = timed(view, cx, |bench, cx| {
        bench.shown = Some(cx.new(|cx| {
            DiffState::new(files, cx)
                .with_context_lines(None)
                .with_mode(DiffMode::Split)
        }));
        cx.notify();
    });
    let mut jumps = Vec::with_capacity(JUMPS);
    for _ in 0..JUMPS {
        cx.background_executor().timer(PAUSE).await;
        jumps.extend(timed(view, cx, |bench, cx| {
            if let Some(state) = &bench.shown {
                state.update(cx, DiffState::next_change);
            }
        }));
    }
    jumps.sort_unstable();
    let at = |percent: usize| jumps.get(jumps.len().saturating_sub(1) * percent / 100);
    if let (Some(opened), Some(median), Some(most), Some(slowest)) =
        (opened, at(50), at(95), at(100))
    {
        println!(
            "{name}: compared in {compared:?}, read in {parsed:?}, opened in {opened:?}, \
             jumps: median {median:?}, 95% {most:?}, slowest {slowest:?}"
        );
    }
}

/// Does something to the view and draws the frame right away. Returns what both took,
/// or nothing if the window is gone.
fn timed(
    view: &WeakEntity<Bench>,
    cx: &mut AsyncWindowContext,
    act: impl FnOnce(&mut Bench, &mut Context<Bench>),
) -> Option<Duration> {
    let started = Instant::now();
    view.update(cx, act).ok()?;
    // Drawn in a second step: only then the changes have reached the window.
    cx.update(|window, cx| window.draw(cx).clear(cx)).ok()?;
    Some(started.elapsed())
}
