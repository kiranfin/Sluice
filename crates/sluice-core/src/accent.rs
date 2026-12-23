//! A color of the user's choosing, and the rules that keep it usable: what the color wheel
//! shows, which ink goes on it and how light it has to be to be seen.

use serde::{Deserialize, Serialize};

/// The contrast at which text and thin lines can be read (WCAG AA).
pub const READABLE: f32 = 4.5;
/// How finely the lightness is moved until a color can be read.
const STEPS: u8 = 100;

/// A color without transparency. The settings file has it as `#RRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AccentColor {
    /// Red, from none to full.
    pub red: u8,
    /// Green, from none to full.
    pub green: u8,
    /// Blue, from none to full.
    pub blue: u8,
}

/// Hue, saturation and brightness, as the color wheel and its slider set them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsv {
    /// Degrees around the wheel, from 0 up to 360.
    pub hue: f32,
    /// From white to the full color, 0 to 1.
    pub saturation: f32,
    /// From black to the full color, 0 to 1.
    pub value: f32,
}

/// A share of full as a byte.
fn byte(share: f32) -> u8 {
    // Clamped to what a byte holds.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let byte = (share.clamp(0., 1.) * 255.).round() as u8;
    byte
}

/// A byte of a color as the light it stands for.
fn linear(channel: u8) -> f32 {
    let share = f32::from(channel) / 255.;
    if share <= 0.040_45 {
        share / 12.92
    } else {
        ((share + 0.055) / 1.055).powf(2.4)
    }
}

impl AccentColor {
    /// Ink for bright colors.
    pub const BLACK: Self = Self::new(0, 0, 0);
    /// Ink for dark colors.
    pub const WHITE: Self = Self::new(255, 255, 255);

    /// The color with these parts.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue }
    }

    /// Reads `#RRGGBB`, also without the `#`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#').unwrap_or(text);
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
        Some(Self::new(part(0)?, part(2)?, part(4)?))
    }

    /// The form in the settings file and in the field below the wheel.
    #[must_use]
    pub fn text(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }

    /// Where the wheel and the slider stand for it.
    #[must_use]
    pub fn hsv(self) -> Hsv {
        let [r, g, b] = [self.red, self.green, self.blue].map(|c| f32::from(c) / 255.);
        let value = r.max(g).max(b);
        let span = value - r.min(g).min(b);
        let sector = if span == 0. {
            0.
        } else if self.red >= self.green && self.red >= self.blue {
            ((g - b) / span).rem_euclid(6.)
        } else if self.green >= self.blue {
            (b - r) / span + 2.
        } else {
            (r - g) / span + 4.
        };
        Hsv {
            hue: sector * 60.,
            saturation: if value == 0. { 0. } else { span / value },
            value,
        }
    }

    fn luminance(self) -> f32 {
        0.2126 * linear(self.red) + 0.7152 * linear(self.green) + 0.0722 * linear(self.blue)
    }

    /// How far two colors are apart, from 1 (the same) to 21 (black on white).
    #[must_use]
    pub fn contrast(self, other: Self) -> f32 {
        let (one, two) = (self.luminance(), other.luminance());
        (one.max(two) + 0.05) / (one.min(two) + 0.05)
    }

    /// Black or white, whichever is read better on this color. One of them always is.
    #[must_use]
    pub fn ink(self) -> Self {
        if self.contrast(Self::WHITE) >= self.contrast(Self::BLACK) {
            Self::WHITE
        } else {
            Self::BLACK
        }
    }

    /// This color with its lightness moved, away from `surface`, as far as it takes to be
    /// read on it. A color that can be read already stays as it is.
    #[must_use]
    pub fn readable_on(self, surface: Self) -> Self {
        let away = surface.ink();
        (0..=STEPS)
            .map(|step| self.towards(away, f32::from(step) / f32::from(STEPS)))
            .find(|color| color.contrast(surface) >= READABLE)
            .unwrap_or(away)
    }

    fn towards(self, other: Self, share: f32) -> Self {
        let mix = |from: u8, to: u8| {
            let (from, to) = (f32::from(from) / 255., f32::from(to) / 255.);
            byte(from + (to - from) * share)
        };
        Self::new(
            mix(self.red, other.red),
            mix(self.green, other.green),
            mix(self.blue, other.blue),
        )
    }
}

impl TryFrom<String> for AccentColor {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        Self::parse(&text).ok_or_else(|| format!("\"{text}\" is not a color like #3366CC"))
    }
}

impl From<AccentColor> for String {
    fn from(color: AccentColor) -> Self {
        color.text()
    }
}

impl Hsv {
    /// The color these three stand for.
    #[must_use]
    pub fn color(self) -> AccentColor {
        let sector = self.hue.rem_euclid(360.) / 60.;
        let part = |offset: f32| {
            let k = (offset + sector).rem_euclid(6.);
            let off = k.min(4. - k).clamp(0., 1.);
            byte(self.value - self.value * self.saturation * off)
        };
        AccentColor::new(part(5.), part(3.), part(1.))
    }

    /// What the wheel shows at a point: `x` to the right and `y` up from its middle, with
    /// the rim at a distance of 1. The angle is the hue, the distance the saturation.
    #[must_use]
    pub fn at_wheel(x: f32, y: f32, value: f32) -> Self {
        Self {
            hue: y.atan2(x).to_degrees().rem_euclid(360.),
            saturation: x.hypot(y).min(1.),
            value,
        }
    }

    /// Where on the wheel it lies, in the coordinates of [`Hsv::at_wheel`].
    #[must_use]
    pub fn on_wheel(self) -> (f32, f32) {
        let angle = self.hue.to_radians();
        (self.saturation * angle.cos(), self.saturation * angle.sin())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DARK: AccentColor = AccentColor::new(0x15, 0x16, 0x1A);
    const DARK_BLUE: AccentColor = AccentColor::new(0, 0, 0x80);
    const YELLOW: AccentColor = AccentColor::new(255, 255, 0);

    #[test]
    fn a_color_is_read_as_it_is_written() {
        let color = AccentColor::new(0x33, 0x66, 0xCC);
        assert_eq!(AccentColor::parse("#3366cc"), Some(color));
        assert_eq!(AccentColor::parse("3366CC"), Some(color));
        assert_eq!(color.text(), "#3366CC");
        for wrong in ["", "#36C", "#3366CG", "#3366CCFF", "#+1+2+3", "#ää6"] {
            assert_eq!(AccentColor::parse(wrong), None, "{wrong}");
        }
        let saved: AccentColor = serde_json::from_str(r##""#3366CC""##).unwrap();
        assert_eq!(serde_json::to_string(&saved).unwrap(), r##""#3366CC""##);
    }

    #[test]
    fn hue_saturation_and_brightness_lead_back_to_the_color() {
        for color in [DARK, DARK_BLUE, YELLOW, AccentColor::new(200, 40, 130)] {
            assert_eq!(color.hsv().color(), color);
        }
        assert_eq!(YELLOW.hsv().hue, 60.);
    }

    #[test]
    fn the_wheel_has_red_on_the_right_and_white_in_the_middle() {
        let color = |x, y| Hsv::at_wheel(x, y, 1.).color();
        assert_eq!(color(1., 0.), AccentColor::new(255, 0, 0));
        assert_eq!(color(0., 0.), AccentColor::WHITE);
        // Beyond the rim counts as on it.
        assert_eq!(color(3., 0.), color(1., 0.));

        let (x, y) = Hsv::at_wheel(-0.3, 0.4, 1.).on_wheel();
        assert!((x + 0.3).abs() < 0.001 && (y - 0.4).abs() < 0.001);
    }

    #[test]
    fn the_ink_is_the_one_that_is_read_better() {
        assert_eq!(DARK_BLUE.ink(), AccentColor::WHITE);
        assert_eq!(YELLOW.ink(), AccentColor::BLACK);
        let middle = AccentColor::new(118, 118, 118);
        assert!(middle.contrast(middle.ink()) >= READABLE);
        assert!((AccentColor::BLACK.contrast(AccentColor::WHITE) - 21.).abs() < 0.01);
    }

    #[test]
    fn a_color_that_cannot_be_seen_gets_lighter_or_darker() {
        let light = AccentColor::WHITE;
        for (color, surface) in [(DARK_BLUE, DARK), (YELLOW, light), (light, light)] {
            let moved = color.readable_on(surface);
            assert!(moved.contrast(surface) >= READABLE, "{}", color.text());
        }
        assert_eq!(YELLOW.readable_on(DARK), YELLOW, "nothing to do");
    }
}
