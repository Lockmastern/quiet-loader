//! Colors, fonts and base style, following the classic "Windows" style that PyQt5 includes.
use egui::{self, vec2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, TextStyle};
use std::sync::Arc;

/// Selections, labels and the title bar.
pub const NAVY: Color32 = Color32::from_rgb(0, 0, 128);
/// The right end of the title bar.
pub const TITLE_END: Color32 = Color32::from_rgb(16, 132, 208);
pub const GOOD: Color32 = Color32::from_rgb(0, 112, 0);
pub const WARN: Color32 = Color32::from_rgb(128, 64, 0);
pub const ERROR: Color32 = Color32::from_rgb(170, 0, 0);

pub const TEXT: Color32 = Color32::BLACK;
pub const TEXT_DIM: Color32 = Color32::from_rgb(70, 70, 70);
/// Text outside the groups. The glass version needs its own color there.
pub const TEXT_ON_GLASS: Color32 = TEXT;
/// The gray of windows and buttons, and the shades that make edges look raised or sunken.
pub const FACE: Color32 = Color32::from_rgb(198, 198, 198);
pub const LIGHT: Color32 = Color32::WHITE;
pub const SOFT_LIGHT: Color32 = Color32::from_rgb(223, 223, 223);
pub const SHADOW: Color32 = Color32::from_rgb(128, 128, 128);
pub const DARK: Color32 = Color32::from_rgb(10, 10, 10);
/// Text fields and lists.
pub const WELL: Color32 = Color32::WHITE;
pub const FIELD: Color32 = WELL;
/// The volume a player is set to, and how loud they are right now.
pub const VOLUME: Color32 = Color32::from_rgb(150, 190, 235);
pub const VOLUME_OFF: Color32 = Color32::from_rgb(210, 210, 210);
pub const VOICE: Color32 = NAVY;
pub const HAIRLINE: Color32 = Color32::from_rgb(178, 178, 178);

pub const NOTICE: Color32 = Color32::from_rgb(255, 255, 225);
pub const NOTICE_BORDER: Color32 = Color32::BLACK;
pub const NOTICE_RADIUS: u8 = 0;
pub const ROW_HEIGHT: f32 = 32.0;
pub const TITLE_BUTTON: egui::Vec2 = vec2(20.0, 18.0);
pub const TITLE_BUTTON_GAP: f32 = 1.0;

/// Headings are bold and no larger than needed.
pub fn semibold(size: f32) -> FontId {
    FontId::new(size.min(15.0), FontFamily::Name("bold".into()))
}

pub fn icon_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Uses the fonts that come with Windows. None are built in, to keep the program small.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let dir = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), std::path::PathBuf::from).join("Fonts");
    for (name, files) in [
        ("regular", &["tahoma.ttf", "segoeui.ttf", "arial.ttf"][..]),
        ("bold", &["tahomabd.ttf", "segoeuib.ttf", "arialbd.ttf"]),
        ("icons", &["SegoeIcons.ttf", "segmdl2.ttf"]),
    ] {
        if let Some(bytes) = files.iter().find_map(|f| std::fs::read(dir.join(f)).ok()) {
            fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
        }
    }
    let loaded: Vec<String> = fonts.font_data.keys().cloned().collect();
    for (family, first) in [
        (FontFamily::Proportional, "regular"),
        (FontFamily::Monospace, "regular"),
        (FontFamily::Name("bold".into()), "bold"),
        (FontFamily::Name("icons".into()), "icons"),
    ] {
        let order = [first, "regular"].into_iter().map(str::to_owned);
        let mut list: Vec<String> = order.filter(|name| loaded.contains(name)).collect();
        list.dedup();
        fonts.families.insert(family, list);
    }
    fonts
}

pub fn apply(ctx: &egui::Context) {
    // Shared, because the menu in the game has a context of its own.
    static FONTS: std::sync::OnceLock<FontDefinitions> = std::sync::OnceLock::new();
    ctx.set_fonts(FONTS.get_or_init(fonts).clone());
    ctx.set_theme(egui::Theme::Light);
    ctx.all_styles_mut(|s| {
        s.text_styles = [
            (TextStyle::Heading, semibold(15.0)),
            (TextStyle::Body, FontId::proportional(13.0)),
            (TextStyle::Button, FontId::proportional(13.0)),
            (TextStyle::Small, FontId::proportional(12.0)),
            (TextStyle::Monospace, FontId::monospace(12.0)),
        ]
        .into();
        s.animation_time = 0.0; // This style has no animations, and each one costs frames.
        s.spacing.item_spacing = vec2(8.0, 6.0);
        s.spacing.button_padding = vec2(12.0, 3.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.menu_margin = egui::Margin::same(3);
        s.spacing.scroll = egui::style::ScrollStyle::solid();

        let v = &mut s.visuals;
        v.panel_fill = FACE;
        v.window_fill = FACE;
        v.window_stroke = Stroke::new(1.0, DARK);
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        v.popup_shadow = Shadow { offset: [2, 2], blur: 0, spread: 0, color: Color32::from_black_alpha(70) };
        v.text_edit_bg_color = Some(WELL);
        v.extreme_bg_color = SOFT_LIGHT;
        v.weak_text_color = Some(TEXT_DIM);
        v.selection.bg_fill = NAVY;
        v.selection.stroke = Stroke::new(1.0, Color32::WHITE);

        // `parts::raised` and `parts::sunken` draw the edges.
        let w = &mut v.widgets;
        for (state, fill) in [
            (&mut w.noninteractive, FACE),
            (&mut w.inactive, FACE),
            (&mut w.hovered, SOFT_LIGHT),
            (&mut w.active, HAIRLINE),
            (&mut w.open, HAIRLINE),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke = Stroke::new(1.0, TEXT);
            state.corner_radius = CornerRadius::ZERO;
            state.expansion = 0.0;
        }
        // Scroll bar handles need to stand out from their track.
        w.inactive.bg_fill = Color32::from_gray(160);
        w.hovered.bg_fill = SHADOW;
        w.active.bg_fill = SHADOW;
    });
}
