//! Risk test: can a GPUI view draw a full screen program such as htop?
//!
//! `cargo run -p sluice-app --example terminal_spike`
//! Needs the Docker test servers. Output only, the real terminal is milestone 4.

#![allow(clippy::print_stderr)]

#[path = "../../../../tests/servers/test_server.rs"]
mod test_server;

mod grid;
mod session;

use gpui_kit::{
    AppContext as _, Context, IntoElement, ParentElement as _, Render, Styled as _, Window,
    WindowOptions, div, px,
};
use sluice_app::{app, theme};

use grid::Screen;

const COLUMNS: u16 = 128;
const ROWS: u16 = 36;

struct TerminalView {
    screen: Screen,
}

impl TerminalView {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut output = session::start("htop", COLUMNS, ROWS);
        cx.spawn(async move |view, cx| {
            while let Some(bytes) = output.recv().await {
                let fed = view.update(cx, |view, cx| {
                    view.screen.feed(&bytes);
                    cx.notify();
                });
                if fed.is_err() {
                    break;
                }
            }
        })
        .detach();
        Self {
            screen: Screen::new(COLUMNS, ROWS),
        }
    }
}

impl Render for TerminalView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = theme::current(cx).colors.clone();
        div()
            .size_full()
            .p(px(18.))
            .bg(colors.panel)
            .text_color(colors.text)
            .child(self.screen.render(&colors, window))
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        app::init(cx);
        gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
            cx.new(TerminalView::new)
        })
        .detach();
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        cx.activate(true);
    });
}
