use sluice_core::READABLE;

use super::*;

const LIGHT: [ColorScheme; 3] = [ColorScheme::Hell, ColorScheme::Sand, ColorScheme::Nebel];

fn schemes() -> impl Iterator<Item = ColorScheme> {
    BUILT_IN.iter().map(|(_, scheme, _)| scheme.clone())
}

#[test]
fn every_scheme_file_provides_every_token() {
    for scheme in schemes() {
        let palette = Palette::load(&scheme, Accent::Neutral);
        assert_eq!(palette.is_light(), LIGHT.contains(&scheme), "{scheme:?}");
    }
}

const ACCENTS: [Accent; 3] = [Accent::Neutral, Accent::Blue, Accent::Peach];
/// The contrast at which signs, borders and focus rings can be seen (WCAG AA).
const SEEN: f32 = 3.;

/// Every look a list or a form can have: each scheme with each accent.
fn looks() -> impl Iterator<Item = (String, Palette)> {
    schemes().flat_map(|scheme| {
        ACCENTS.map(|accent| {
            let name = format!("{scheme:?} {accent:?}");
            (name, Palette::load(&scheme, accent))
        })
    })
}

/// What a row of a list lies on: the panel, hovered or selected.
fn rows(c: &Palette) -> [Rgba; 3] {
    [c.panel, c.panel.blend(c.control), c.selection]
}

/// Everything texts and signs stand on.
fn surfaces(c: &Palette) -> Vec<Rgba> {
    let mut all = vec![c.bg, c.float, c.bg.blend(c.control), c.code_surface()];
    all.extend(rows(c));
    all
}

fn expect(look: &str, what: &str, inks: &[Rgba], surfaces: &[Rgba], needed: f32) {
    for (ink, surface) in inks
        .iter()
        .flat_map(|ink| surfaces.iter().map(move |s| (ink, s)))
    {
        let ratio = opaque(surface.blend(*ink)).contrast(opaque(*surface));
        let (ink, behind) = (opaque(*ink).text(), opaque(*surface).text());
        assert!(
            ratio >= needed,
            "{look}: {what} {ink} on {behind} is {ratio:.2}:1"
        );
    }
}

#[test]
fn texts_can_be_read_on_every_surface_they_stand_on() {
    for (look, c) in looks() {
        expect(&look, "text", &[c.text, c.muted], &surfaces(&c), READABLE);
        expect(
            &look,
            "error",
            &[c.bad],
            &[c.bg, c.panel, c.float],
            READABLE,
        );
        let words = [c.status_new, c.status_changed, c.kind_image, c.accent, c.ok];
        expect(&look, "status word", &words, &rows(&c), READABLE);
    }
}

#[test]
fn hidden_files_can_still_be_read() {
    for (look, c) in looks() {
        let dimmed = |ink| Rgba {
            a: HIDDEN_OPACITY,
            ..ink
        };
        let [plain, hovered, selected] = rows(&c);
        expect(&look, "hidden", &[dimmed(c.muted)], &[plain], READABLE);
        // Hovered and selected, a hidden row has the text color.
        let lifted = [hovered, selected];
        expect(&look, "hidden", &[dimmed(c.text)], &lifted, READABLE);
    }
}

#[test]
fn borders_icons_and_focus_rings_can_be_seen() {
    for (look, c) in looks() {
        let [panel, _, selected] = rows(&c);
        // A hover is no state that has to be made out, so it is not asked of borders.
        let under = [c.bg, panel, c.float];
        expect(&look, "border", &[c.line_strong], &under, SEEN);
        // On the selected line of the comparison an empty box takes the muted color.
        expect(&look, "border", &[c.muted], &[selected], SEEN);
        expect(&look, "focus ring", &[c.accent], &surfaces(&c), SEEN);
        let icons = [
            c.kind_folder,
            c.kind_code,
            c.kind_image,
            c.kind_text,
            c.kind_config,
        ];
        expect(&look, "icon", &icons, &rows(&c), SEEN);
    }
}

#[test]
fn an_accent_replaces_the_main_button_colors() {
    for scheme in schemes() {
        let neutral = Palette::load(&scheme, Accent::Neutral);
        let peach = Palette::load(&scheme, Accent::Peach);
        assert_ne!(neutral.primary, peach.primary, "{scheme:?}");
        assert_eq!(neutral.bg, peach.bg, "{scheme:?}");
    }
}

#[test]
fn a_color_of_ones_own_can_be_seen_in_every_scheme() {
    let colors = [
        "#000000", "#000080", "#FFFF00", "#FFFFFF", "#7F7F7F", "#FF0044",
    ];
    for (scheme, color) in schemes().flat_map(|s| colors.map(|color| (s.clone(), color))) {
        let color = AccentColor::parse(color).unwrap_or(AccentColor::WHITE);
        let c = Palette::load(&scheme, Accent::Custom(color));
        let told = |ink, surface| opaque(ink).contrast(opaque(surface));
        assert_eq!(opaque(c.primary), color, "buttons keep it");
        assert!(
            told(c.primary_ink, c.primary) >= READABLE,
            "{scheme:?} {}",
            color.text()
        );
        assert!(
            told(c.accent, c.panel) >= READABLE,
            "{scheme:?} {}",
            color.text()
        );
    }
}
