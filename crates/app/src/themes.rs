//! Color schemes. A theme has five colors, and the look works out every other shade from them.
use serde::{Deserialize, Serialize};

pub type Rgb = [u8; 3];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Theme {
    /// 0 for the ones that come with Quiet Loader, which the name tells apart.
    pub id: u32,
    pub name: String,
    /// Windows and buttons.
    pub window: Rgb,
    /// Text fields, lists and check boxes.
    pub field: Rgb,
    pub text: Rgb,
    /// Selections, and the left end of the title bar.
    pub accent: Rgb,
    /// The right end of the title bar.
    pub bar_end: Rgb,
    /// Thin outlines in place of raised and sunken edges.
    pub flat: bool,
}

impl Default for Theme {
    fn default() -> Self {
        built_in().swap_remove(0)
    }
}

/// The first one is the default.
pub fn built_in() -> Vec<Theme> {
    let theme = |name: &str, colors: [u32; 5], flat| {
        let [window, field, text, accent, bar_end] = colors.map(|c| [(c >> 16) as u8, (c >> 8) as u8, c as u8]);
        Theme { id: 0, name: name.into(), window, field, text, accent, bar_end, flat }
    };
    vec![
        theme("Classic", [0xC6C6C6, 0xFFFFFF, 0x000000, 0x000080, 0x1084D0], false),
        theme("Dark", [0x2B2B2E, 0x1B1B1D, 0xF0F0F0, 0x2F6FC4, 0x5AA0F0], false),
        theme("Midnight", [0x161B2E, 0x0D101D, 0xE4E8F5, 0x6A4FD8, 0xB07CF0], true),
        theme("Forest", [0x24332A, 0x17211B, 0xEAF2E8, 0x2E8B57, 0x9CCB5A], false),
        theme("Banana", [0xF3DC83, 0xFFF9E0, 0x33260A, 0x7A4A12, 0xD99A1C], false),
        theme("Bubblegum", [0xF7CFE0, 0xFFF5F9, 0x3D1229, 0xB82E72, 0xF08AB8], true),
        theme("Lava", [0x2A1A18, 0x1A0F0E, 0xF8E9E2, 0xC23A1E, 0xF59A2C], false),
        theme("High contrast", [0x000000, 0x000000, 0xFFFFFF, 0xFFE000, 0xFFE000], true),
    ]
}

impl Theme {
    /// The same theme, even if its colors have changed since.
    pub fn is(&self, other: &Theme) -> bool {
        self.id == other.id && (self.id != 0 || self.name == other.name)
    }

    /// A copy that can be changed.
    pub fn copy(&self, id: u32) -> Theme {
        Theme { id, name: format!("My theme {id}"), ..self.clone() }
    }

    pub fn is_dark(&self) -> bool {
        brightness(self.window) < 0.18
    }

    /// The color of the dot that shows where the user points in the game.
    pub fn pointer(&self) -> Rgb {
        if contrast(self.accent, self.window) >= 2.0 { self.accent } else { self.readable_text() }
    }

    /// The chosen color, unless it could not be read on the window.
    pub fn readable_text(&self) -> Rgb {
        if contrast(self.text, self.window) >= READABLE { self.text } else { on(self.window) }
    }

    /// The chosen color, unless the text could not be read on it.
    pub fn readable_field(&self) -> Rgb {
        if contrast(self.readable_text(), self.field) >= READABLE { self.field } else { self.window }
    }

    /// Some colors were too close to each other and are not used.
    pub fn adjusted(&self) -> bool {
        self.readable_text() != self.text || self.readable_field() != self.field
    }
}

const READABLE: f32 = 3.0;

/// Black or white, whichever is easier to read on this color.
pub fn on(back: Rgb) -> Rgb {
    if contrast([255; 3], back) >= contrast([0; 3], back) { [255; 3] } else { [0; 3] }
}

/// From 0 for black to 1 for white, the way eyes see it.
fn brightness([r, g, b]: Rgb) -> f32 {
    let line = |c: u8| {
        let c = c as f32 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * line(r) + 0.7152 * line(g) + 0.0722 * line(b)
}

/// From 1 for the same color to 21 for black on white.
pub fn contrast(a: Rgb, b: Rgb) -> f32 {
    let (a, b) = (brightness(a), brightness(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_can_be_read() {
        for theme in built_in() {
            assert!(!theme.adjusted(), "{}", theme.name);
            assert!(contrast(theme.text, theme.window) >= 7.0, "{}", theme.name);
            assert!(contrast(on(theme.accent), theme.accent) >= 4.0, "{}", theme.name);
        }
        // Even one with everything in the same color.
        for color in [[0; 3], [90; 3], [128; 3], [255; 3], [255, 0, 0]] {
            let same = Theme { window: color, field: color, text: color, accent: color, bar_end: color, ..Default::default() };
            assert!(same.adjusted());
            assert!(contrast(same.readable_text(), color) >= READABLE);
            assert!(contrast(same.readable_text(), same.readable_field()) >= READABLE);
            assert!(contrast(same.pointer(), color) >= 2.0);
        }
    }
}
