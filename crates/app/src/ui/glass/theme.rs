//! Colors, fonts and base style, following Apple's dark appearance.
use egui::{
    self, vec2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, TextStyle,
};
use std::sync::Arc;

/// Used only for the main action, the selected tab and switched-on controls.
pub const ACCENT: Color32 = Color32::from_rgb(10, 132, 255);
/// A darker accent, so white button text stays readable.
pub const ACCENT_FILL: Color32 = Color32::from_rgb(0, 113, 227);
pub const GOOD: Color32 = Color32::from_rgb(48, 209, 88);
pub const WARN: Color32 = Color32::from_rgb(255, 179, 64);
pub const ERROR: Color32 = Color32::from_rgb(255, 105, 97);

pub const TEXT: Color32 = Color32::from_rgb(245, 245, 247);
pub const TEXT_DIM: Color32 = Color32::from_rgb(165, 165, 172);
pub const WINDOW_TOP: Color32 = Color32::from_rgb(27, 28, 33);
pub const WINDOW_BOTTOM: Color32 = Color32::from_rgb(16, 16, 19);
/// How much of the window color covers the blur. Lower shows more of what is behind, but
/// `text_stays_readable` in this file fails if text could become hard to read.
pub const WINDOW_OPACITY: f32 = 0.68;
/// Text placed straight on the glass, which can be over something bright.
pub const TEXT_ON_GLASS: Color32 = Color32::from_rgb(228, 228, 233);
/// Lighter than the window behind them, so they look raised.
pub const SIDEBAR: Color32 = Color32::from_rgba_premultiplied(7, 7, 8, 12);
pub const CARD: Color32 = Color32::from_rgba_premultiplied(24, 24, 28, 166);
pub const CONTROL: Color32 = Color32::from_rgb(58, 58, 65);
pub const CONTROL_HOVER: Color32 = Color32::from_rgb(72, 72, 80);
pub const WELL: Color32 = Color32::from_rgb(24, 24, 28);
/// The volume a player is set to, and how loud they are right now.
pub const VOLUME: Color32 = Color32::from_rgb(120, 180, 250);
pub const VOLUME_OFF: Color32 = Color32::from_rgb(72, 72, 80);
pub const VOICE: Color32 = ACCENT_FILL;
pub const HAIRLINE: Color32 = Color32::from_rgb(56, 56, 62);

pub const NOTICE: Color32 = Color32::from_rgb(52, 52, 59);
pub const NOTICE_BORDER: Color32 = Color32::from_rgba_premultiplied(28, 28, 28, 28);
pub const NOTICE_RADIUS: u8 = 18;
pub const ROW_HEIGHT: f32 = 44.0;
pub const FIELD: Color32 = CONTROL;
pub const TITLE_BUTTON: egui::Vec2 = vec2(28.0, 28.0);
pub const TITLE_BUTTON_GAP: f32 = 4.0;

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Uses the fonts that come with Windows. Anything missing falls back to the built-in font.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), std::path::PathBuf::from).join("Fonts");
    let mut load = |name: &str, files: &[&str]| {
        let bytes = files.iter().find_map(|f| std::fs::read(dir.join(f)).ok())?;
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
        Some(name.to_owned())
    };
    let regular = load("segoe", &["segoeui.ttf"]);
    let bold = load("segoe-semibold", &["seguisb.ttf", "segoeuib.ttf"]);
    let icons = load("segoe-icons", &["SegoeIcons.ttf", "segmdl2.ttf"]);

    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.splice(0..0, regular);
    let fallback = proportional.clone();
    for (family, first) in [("semibold", bold), ("icons", icons)] {
        let list = first.into_iter().chain(fallback.iter().cloned()).collect();
        fonts.families.insert(FontFamily::Name(family.into()), list);
    }
    fonts
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, semibold(26.0)),
            (TextStyle::Body, FontId::proportional(14.0)),
            (TextStyle::Button, FontId::proportional(14.0)),
            (TextStyle::Small, FontId::proportional(12.5)),
            (TextStyle::Monospace, FontId::monospace(12.5)),
        ]
        .into();
        s.spacing.item_spacing = vec2(10.0, 8.0);
        s.spacing.button_padding = vec2(14.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.spacing.scroll = egui::style::ScrollStyle::floating();

        let v = &mut s.visuals;
        v.panel_fill = Color32::TRANSPARENT;
        v.window_fill = Color32::from_rgb(44, 44, 50);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(70, 70, 77));
        v.menu_corner_radius = CornerRadius::same(12);
        v.popup_shadow = Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(120) };
        v.text_edit_bg_color = Some(WELL);
        v.extreme_bg_color = WELL;
        v.weak_text_color = Some(TEXT_DIM);
        v.selection.bg_fill = ACCENT_FILL;
        v.selection.stroke = Stroke::new(1.0, Color32::WHITE);

        let w = &mut v.widgets;
        for (state, fill) in [
            (&mut w.noninteractive, CARD),
            (&mut w.inactive, CONTROL),
            (&mut w.hovered, CONTROL_HOVER),
            (&mut w.active, CONTROL_HOVER),
            (&mut w.open, CONTROL_HOVER),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke = Stroke::new(1.0, TEXT);
            state.corner_radius = CornerRadius::same(9);
            state.expansion = 0.0;
        }
        w.noninteractive.bg_stroke = Stroke::new(1.0, HAIRLINE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws `top` over `below`.
    fn over(below: Color32, top: Color32) -> Color32 {
        below.blend(top)
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let light = |c: Color32| {
            let c = egui::Rgba::from(c);
            0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b() + 0.05
        };
        let (a, b) = (light(a), light(b));
        a.max(b) / a.min(b)
    }

    #[test]
    fn text_stays_readable() {
        // The hardest case: a plain white window behind the glass.
        for window in [WINDOW_TOP, WINDOW_BOTTOM] {
            let window = over(Color32::WHITE, window.gamma_multiply(WINDOW_OPACITY));
            for (name, text, on, least) in [
                ("sidebar", TEXT, over(window, SIDEBAR), 4.5),
                ("page", TEXT_ON_GLASS, window, 4.5),
                ("card", TEXT, over(window, CARD), 7.0),
                ("card detail", TEXT_DIM, over(window, CARD), 4.5),
            ] {
                let got = contrast(text, on);
                println!("{name}: {got:.1} to 1 on {on:?}");
                assert!(got >= least, "{name}: {got:.1} is below {least}");
            }
        }
    }
}
