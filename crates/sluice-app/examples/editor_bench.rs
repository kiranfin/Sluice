//! Risk test: does typing into the editor stay smooth in large files?
//!
//! `cargo run --release -p sluice-app --example editor_bench`
//! Opens HTML files of several sizes, types in the middle and then inside a comment opened
//! at the top, which recolors everything below. Prints what a key takes, drawing included.

#![allow(clippy::print_stdout)]

use std::time::{Duration, Instant};

use gpui_kit::{
    AppContext as _, AsyncWindowContext, Bounds, Context, Entity, IntoElement, ParentElement as _,
    Render, Styled as _, WeakEntity, Window, WindowBounds, WindowOptions,
    base::input::{Position, RopeExt as _},
    div, px, size,
};
use sluice_app::{
    app,
    components::{CodeEditor, CodeState, code_state},
    theme,
};

const KB: usize = 1024;
/// Name, size and syntax of each file.
const CASES: [(&str, usize, Option<&str>); 4] = [
    ("10 KB", 10 * KB, Some("html")),
    ("64 KB", 64 * KB, Some("html")),
    ("1 MB", KB * KB, Some("html")),
    ("10 MB without colors", 10 * KB * KB, None),
];
/// What is typed, over and over. It does not close the comment opened at the top.
const TYPED: &str = "<b id=\"x\">Ein Wort</b> {\n";
/// Keys at each of the two places.
const KEYS: usize = 150;
/// Time between keys, in which the background goes on coloring.
const PAUSE: Duration = Duration::from_millis(30);

/// No HTML comment in here, so that one opened at the top reaches to the end.
const BLOCK: &str = r#"<section class="card" data-id="7">
  <h2>Titel</h2>
  <p>Ein Absatz mit <a href="https://example.com/seite?x=1">Link</a> &amp; Text.</p>
  <style>.card > h2 { color: #fff; margin: 0 4px; } /* Kopf */</style>
  <script>const total = items.reduce((sum, item) => sum + item.price, 0); // Summe</script>
</section>
"#;

struct Bench {
    editor: Option<Entity<CodeState>>,
}

impl Render for Bench {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = &theme::current(cx).colors;
        let editor = self.editor.as_ref().map(CodeEditor::new);
        div()
            .size_full()
            .bg(colors.bg)
            .text_color(colors.text)
            .children(editor)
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
            let view = cx.new(|_| Bench { editor: None });
            let weak = view.downgrade();
            window
                .spawn(cx, async move |cx| {
                    for (name, bytes, language) in CASES {
                        measure(&weak, name, bytes, language, cx).await;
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

async fn measure(
    view: &WeakEntity<Bench>,
    name: &str,
    bytes: usize,
    language: Option<&str>,
    cx: &mut AsyncWindowContext,
) {
    let text = BLOCK.repeat(bytes.div_ceil(BLOCK.len()));
    let opening = timed(view, cx, |bench, window, cx| {
        bench.editor = Some(code_state(text, language, false, window, cx));
        cx.notify();
    });
    let mut keys = Vec::with_capacity(2 * KEYS);
    for place in [Place::Middle, Place::CommentAtTheTop] {
        timed(view, cx, |bench, window, cx| {
            go_to(bench, place, window, cx);
        });
        for key in TYPED.chars().cycle().take(KEYS) {
            cx.background_executor().timer(PAUSE).await;
            let typed = timed(view, cx, |bench, window, cx| {
                type_text(bench, &key.to_string(), window, cx);
            });
            keys.extend(typed);
        }
    }
    if let Some(opening) = opening {
        report(name, opening, keys);
    }
}

/// Does something to the view and draws the frame right away. Returns what both took,
/// or nothing if the window is gone.
fn timed(
    view: &WeakEntity<Bench>,
    cx: &mut AsyncWindowContext,
    act: impl FnOnce(&mut Bench, &mut Window, &mut Context<Bench>),
) -> Option<Duration> {
    let started = Instant::now();
    cx.update(|window, cx| view.update(cx, |bench, cx| act(bench, window, cx)))
        .ok()?
        .ok()?;
    // Drawn in a second step: only then the changes have reached the window.
    cx.update(|window, cx| window.draw(cx).clear(cx)).ok()?;
    Some(started.elapsed())
}

#[derive(Clone, Copy)]
enum Place {
    Middle,
    CommentAtTheTop,
}

fn go_to(bench: &mut Bench, place: Place, window: &mut Window, cx: &mut Context<Bench>) {
    let Some(editor) = &bench.editor else {
        return;
    };
    editor.update(cx, |state, cx| {
        let line = match place {
            Place::Middle => state.text().lines_len() / 2,
            Place::CommentAtTheTop => 0,
        };
        let line = u32::try_from(line).unwrap_or(u32::MAX);
        state.set_cursor_position(Position::new(line, 0), window, cx);
        if matches!(place, Place::CommentAtTheTop) {
            state.insert("<!--", window, cx);
        }
    });
}

fn type_text(bench: &mut Bench, key: &str, window: &mut Window, cx: &mut Context<Bench>) {
    if let Some(editor) = &bench.editor {
        editor.update(cx, |state, cx| state.insert(key.to_owned(), window, cx));
    }
}

fn report(name: &str, opening: Duration, mut keys: Vec<Duration>) {
    keys.sort_unstable();
    let at = |percent: usize| keys.get(keys.len().saturating_sub(1) * percent / 100);
    println!(
        "{name}: opened in {opening:?}, {} keys: median {:?}, 95% {:?}, slowest {:?}",
        keys.len(),
        at(50),
        at(95),
        at(100),
    );
}
