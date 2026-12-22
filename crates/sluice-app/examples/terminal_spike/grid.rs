//! The screen of the emulated terminal and how it is drawn.

use alacritty_terminal::{
    Term,
    event::{Event, EventListener},
    term::{Config, cell::Flags, test::TermSize},
    vte::ansi::{Color, NamedColor, Processor},
};
use gpui_kit::{
    AnyElement, FontWeight, IntoElement as _, ParentElement as _, Rgba, Styled as _, Window, div,
    font, px, rgb,
};
use sluice_app::theme::Palette;

const FONT: &str = "Geist Mono";
const FONT_SIZE: f32 = 13.;
const LINE_HEIGHT: f32 = 18.;

/// The 16 colors a program picks by name: eight normal ones, then their bright variants.
const ANSI: [u32; 16] = [
    0x2F_32_39, 0xFF_9E_93, 0x74_DC_A4, 0xF5_C7_6A, 0x8D_B8_FF, 0xCF_A6_FF, 0x74_DC_C4, 0xC3_C8_D2,
    0x6B_70_7B, 0xFF_BC_B4, 0xA4_EA_C4, 0xFF_DB_96, 0xB5_D0_FF, 0xE0_C6_FF, 0xA4_EA_DA, 0xF0_F1_F3,
];

struct Silent;

impl EventListener for Silent {
    fn send_event(&self, _: Event) {}
}

/// Neighbouring cells that look the same.
struct Run {
    text: String,
    cells: usize,
    ink: Rgba,
    fill: Option<Rgba>,
    bold: bool,
}

pub(crate) struct Screen {
    term: Term<Silent>,
    parser: Processor,
    columns: usize,
}

impl Screen {
    pub(crate) fn new(columns: u16, rows: u16) -> Self {
        let size = TermSize::new(columns.into(), rows.into());
        Self {
            term: Term::new(Config::default(), &size, Silent),
            parser: Processor::new(),
            columns: columns.into(),
        }
    }

    pub(crate) fn feed(&mut self, bytes: &[u8]) {
        self.parser.advance(&mut self.term, bytes);
    }

    pub(crate) fn render(&self, colors: &Palette, window: &mut Window) -> AnyElement {
        let text = window.text_system();
        let cell = text
            .advance(text.resolve_font(&font(FONT)), px(FONT_SIZE), 'M')
            .map_or(px(FONT_SIZE * 0.6), |size| size.width);
        let lines = self.runs(colors).into_iter().map(|line| {
            let runs = line.into_iter().map(|run| {
                let mut element = div()
                    .w(cell * run.cells)
                    .h_full()
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_color(run.ink)
                    .child(run.text);
                if let Some(fill) = run.fill {
                    element = element.bg(fill);
                }
                if run.bold {
                    element = element.font_weight(FontWeight::SEMIBOLD);
                }
                element
            });
            div().flex().h(px(LINE_HEIGHT)).children(runs)
        });
        div()
            .font_family(FONT)
            .text_size(px(FONT_SIZE))
            .line_height(px(LINE_HEIGHT))
            .children(lines)
            .into_any_element()
    }

    fn runs(&self, colors: &Palette) -> Vec<Vec<Run>> {
        let mut lines: Vec<Vec<Run>> = Vec::new();
        for (index, indexed) in self.term.renderable_content().display_iter.enumerate() {
            if index % self.columns == 0 {
                lines.push(Vec::new());
            }
            let cell = indexed.cell;
            let mut ink = color(cell.fg, colors);
            let mut fill =
                (cell.bg != Color::Named(NamedColor::Background)).then(|| color(cell.bg, colors));
            if cell.flags.contains(Flags::INVERSE) {
                (ink, fill) = (fill.unwrap_or(colors.panel), Some(ink));
            }
            let bold = cell.flags.contains(Flags::BOLD);
            let Some(line) = lines.last_mut() else {
                continue;
            };
            match line.last_mut() {
                Some(run) if run.ink == ink && run.fill == fill && run.bold == bold => {
                    run.text.push(cell.c);
                    run.cells += 1;
                }
                _ => line.push(Run {
                    text: cell.c.to_string(),
                    cells: 1,
                    ink,
                    fill,
                    bold,
                }),
            }
        }
        lines
    }
}

fn color(color: Color, colors: &Palette) -> Rgba {
    match color {
        Color::Spec(c) => rgb(u32::from_be_bytes([0, c.r, c.g, c.b])),
        Color::Indexed(index) => indexed(index),
        Color::Named(NamedColor::Background) => colors.panel,
        Color::Named(name) => ANSI
            .get(name as usize)
            .map_or(colors.text, |&value| rgb(value)),
    }
}

/// The xterm palette: 16 named colors, a 6x6x6 cube and 24 shades of grey.
fn indexed(index: u8) -> Rgba {
    let value = match index {
        0..16 => ANSI[usize::from(index)],
        16..232 => {
            let n = index - 16;
            let level = |step: u8| if step == 0 { 0 } else { 55 + 40 * step };
            u32::from_be_bytes([0, level(n / 36), level(n / 6 % 6), level(n % 6)])
        }
        _ => {
            let grey = 8 + 10 * (index - 232);
            u32::from_be_bytes([0, grey, grey, grey])
        }
    };
    rgb(value)
}
