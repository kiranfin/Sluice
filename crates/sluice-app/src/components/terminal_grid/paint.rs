//! Draws a grid. Every run of characters starts at its own column, so that nothing drifts.

use std::sync::Arc;

use gpui_kit::{
    App, BorderStyle, Bounds, Font, FontFeatures, FontStyle, FontWeight, Pixels, Rgba,
    SharedString, StrikethroughStyle, TextAlign, TextRun, UnderlineStyle, Window, fill, font,
    outline, point, px, size,
};
use sluice_core::{Cell, CursorKind, Style};

use super::{FONT, FONT_SIZE, GridContent, GridGeometry, colors};
use crate::theme::{self, Palette};

/// Width of a bar or underline cursor and of the scroll thumb.
const BAR: f32 = 2.;

/// Neighbouring characters that look the same.
struct Run {
    text: String,
    column: usize,
    cells: usize,
    ink: Rgba,
    style: Style,
    /// Wide or combined characters are placed one by one.
    alone: bool,
}

/// The features that join characters. DirectWrite turns all of them on by itself.
const JOINING: [&str; 3] = ["liga", "clig", "calt"];

/// A terminal shows what was written: `--` stays two characters.
fn unjoined() -> FontFeatures {
    FontFeatures(Arc::new(JOINING.map(|tag| (tag.to_owned(), 0)).into()))
}

/// How the text of a run is written.
fn text_run(text: &str, ink: Rgba, style: Style) -> TextRun {
    let mut font: Font = font(FONT);
    font.features = unjoined();
    if style.has(Style::BOLD) {
        font.weight = FontWeight::SEMIBOLD;
    }
    if style.has(Style::ITALIC) {
        font.style = FontStyle::Italic;
    }
    let underline = style.has(Style::UNDERLINE).then(|| UnderlineStyle {
        thickness: px(1.),
        ..UnderlineStyle::default()
    });
    let strikethrough = style.has(Style::STRIKEOUT).then(|| StrikethroughStyle {
        thickness: px(1.),
        ..StrikethroughStyle::default()
    });
    TextRun {
        len: text.len(),
        font,
        color: ink.into(),
        background_color: None,
        underline,
        strikethrough,
    }
}

fn draw(run: &Run, row: usize, geometry: &GridGeometry, window: &mut Window, cx: &mut App) {
    let plain = !run.style.has(Style::UNDERLINE) && !run.style.has(Style::STRIKEOUT);
    if plain && run.text.chars().all(|c| c == ' ') {
        return;
    }
    let text = SharedString::from(run.text.clone());
    let styled = text_run(&text, run.ink, run.style);
    let width = (!run.alone).then_some(geometry.cell.width);
    let line = window
        .text_system()
        .shape_line(text, px(FONT_SIZE), &[styled], width);
    let origin = geometry.corner(row, run.column);
    let height = geometry.cell.height;
    if let Err(error) = line.paint(origin, height, TextAlign::Left, None, window, cx) {
        tracing::debug!(%error, "cannot draw a line of the terminal");
    }
}

/// Where the cells of a line are and how they look.
fn placed<'a>(
    content: &'a GridContent,
    row: usize,
    theme: &'a Palette,
) -> impl Iterator<Item = (usize, &'a Cell, Rgba, Option<Rgba>, Style)> {
    let cells = content.screen.rows[row].iter();
    let columns = cells.scan(0, |column, cell| {
        let at = *column;
        *column += usize::from(cell.width);
        Some((at, cell))
    });
    columns.map(move |(column, cell)| {
        let (ink, fill) = colors::of(cell, theme);
        let marked = content
            .marked
            .iter()
            .any(|(line, range)| *line == row && range.contains(&column));
        let style = cell.style.with(Style::UNDERLINE, marked);
        (column, cell, ink, fill, style)
    })
}

fn line(
    content: &GridContent,
    row: usize,
    geometry: &GridGeometry,
    theme: &Palette,
    window: &mut Window,
    cx: &mut App,
) {
    let mut run: Option<Run> = None;
    for (column, cell, ink, behind, style) in placed(content, row, theme) {
        if let Some(behind) = behind {
            let area = size(
                geometry.cell.width * usize::from(cell.width),
                geometry.cell.height,
            );
            let bounds = Bounds::new(geometry.corner(row, column), area);
            window.paint_quad(fill(bounds, behind));
        }
        let alone = cell.width > 1 || !cell.combining.is_empty();
        match &mut run {
            Some(run) if !alone && !run.alone && run.ink == ink && run.style == style => {
                run.text.push(cell.c);
                run.cells += 1;
            }
            _ => {
                if let Some(done) = run.take() {
                    draw(&done, row, geometry, window, cx);
                }
                let text = std::iter::once(cell.c).chain(cell.combining.iter().copied());
                run = Some(Run {
                    text: text.collect(),
                    column,
                    cells: 1,
                    ink,
                    style,
                    alone,
                });
            }
        }
    }
    if let Some(done) = run {
        draw(&done, row, geometry, window, cx);
    }
}

fn cursor(
    content: &GridContent,
    geometry: &GridGeometry,
    theme: &Palette,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(cursor) = content.screen.cursor else {
        return;
    };
    let Some((column, cell, ..)) = content.screen.rows.get(cursor.row).and_then(|_| {
        placed(content, cursor.row, theme)
            .find(|(column, cell, ..)| column + usize::from(cell.width) > cursor.column)
    }) else {
        return;
    };
    let corner = geometry.corner(cursor.row, column);
    let area = size(
        geometry.cell.width * usize::from(cell.width),
        geometry.cell.height,
    );
    let bounds = Bounds::new(corner, area);
    if !content.focused {
        window.paint_quad(outline(bounds, theme.muted, BorderStyle::Solid));
        return;
    }
    let strip = |top: Pixels, width: Pixels, height: Pixels| {
        fill(
            Bounds::new(point(corner.x, top), size(width, height)),
            theme.text,
        )
    };
    match cursor.kind {
        CursorKind::Beam => {
            window.paint_quad(strip(corner.y, px(BAR), area.height));
        }
        CursorKind::Underline => {
            let top = corner.y + area.height - px(BAR);
            window.paint_quad(strip(top, area.width, px(BAR)));
        }
        CursorKind::Block => {
            window.paint_quad(fill(bounds, theme.text));
            let under = Run {
                text: cell.c.to_string(),
                column,
                cells: 1,
                ink: theme.panel,
                style: cell.style,
                alone: true,
            };
            draw(&under, cursor.row, geometry, window, cx);
        }
    }
}

/// A thumb at the right edge that shows how far the history is scrolled back.
fn thumb(content: &GridContent, geometry: &GridGeometry, theme: &Palette, window: &mut Window) {
    let (above, history) = (content.screen.above, content.screen.history);
    if above == 0 || history == 0 {
        return;
    }
    let rows = content.screen.rows.len();
    let room = geometry.cell.height * rows;
    #[allow(clippy::cast_precision_loss)] // The history is capped far below what is exact.
    let part = |count: usize| count as f32 / (history + rows) as f32;
    let right = geometry.origin.x + geometry.cell.width * usize::from(geometry.size.columns);
    let top = geometry.origin.y + room * part(history.saturating_sub(above));
    let area = size(px(BAR * 2.), room * part(rows));
    let bounds = Bounds::new(point(right - px(BAR * 2.), top), area);
    window.paint_quad(fill(bounds, theme.line_strong));
}

pub(super) fn grid(
    content: &GridContent,
    geometry: &GridGeometry,
    window: &mut Window,
    cx: &mut App,
) {
    let theme = theme::current(cx).colors.clone();
    // After a resize the screen may briefly hold more lines than there is room for.
    let rows = content.screen.rows.len().min(geometry.size.rows.into());
    for row in 0..rows {
        line(content, row, geometry, &theme, window, cx);
    }
    cursor(content, geometry, &theme, window, cx);
    thumb(content, geometry, &theme, window);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_are_never_joined_into_ligatures() {
        let run = text_run("r--", Rgba::default(), Style::default());
        let off = run.font.features.tag_value_list();
        for tag in ["liga", "clig", "calt"] {
            assert!(off.contains(&(tag.to_owned(), 0)), "{tag}");
        }
    }
}
