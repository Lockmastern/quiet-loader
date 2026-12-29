//! Colors, fonts and base style, following the classic "Windows" style that PyQt5 includes.
use egui::{self, vec2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Shadow, Stroke, TextStyle};
use crate::themes::{self, Rgb, Theme};
use std::cell::Cell;
use std::sync::Arc;

/// Every color in use, worked out from a theme.
#[derive(Clone, Copy)]
pub struct Palette {
    /// Selections, labels and the title bar.
    pub accent: Color32,
    pub on_accent: Color32,
    /// The right end of the title bar.
    pub bar_end: Color32,
    pub good: Color32,
    pub warn: Color32,
    pub error: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    /// Windows and buttons, and the shades that make edges look raised or sunken.
    pub face: Color32,
    pub light: Color32,
    pub soft_light: Color32,
    pub shadow: Color32,
    pub dark: Color32,
    /// Text fields and lists.
    pub field: Color32,
    /// The volume a player is set to, and how loud they are right now.
    pub volume: Color32,
    pub volume_off: Color32,
    pub voice: Color32,
    pub hairline: Color32,
    /// Around radio buttons.
    pub ring: Color32,
    pub notice: Color32,
    /// The handle of a scroll bar.
    handle: Color32,
    handle_held: Color32,
    /// One thin line around everything.
    pub flat: bool,
}

/// `share` of the way from one color to another.
fn mix(from: Rgb, to: Rgb, share: f32) -> Rgb {
    std::array::from_fn(|i| egui::lerp(from[i] as f32..=to[i] as f32, share).round() as u8)
}

impl Palette {
    fn new(theme: &Theme) -> Self {
        let (black, white) = ([0; 3], [255; 3]);
        let color = |[r, g, b]: Rgb| Color32::from_rgb(r, g, b);
        let (face, field, text) = (theme.window, theme.readable_field(), theme.readable_text());
        let dark = theme.is_dark();
        // White edges would glare on a dark window.
        let shine = if dark { 0.22 } else { 1.0 };
        let edge = mix(face, text, 0.4);
        let edges = [mix(face, white, shine), mix(face, black, if dark { 0.45 } else { 0.354 }), mix(face, black, 0.95)];
        let [light, shadow, deep] = if theme.flat { [edge; 3] } else { edges };
        let [good, warn, error] = if dark {
            [[96, 214, 120], [242, 176, 84], [255, 124, 116]]
        } else {
            [[0, 112, 0], [128, 64, 0], [170, 0, 0]].map(|c| mix(c, black, if themes::contrast(c, face) < 3.5 { 0.4 } else { 0.0 }))
        };
        Self {
            accent: color(theme.accent),
            on_accent: color(themes::on(theme.accent)),
            bar_end: color(theme.bar_end),
            good: color(good),
            warn: color(warn),
            error: color(error),
            text: color(text),
            text_dim: color(mix(text, face, if dark { 0.3 } else { 0.354 })),
            face: color(face),
            light: color(light),
            soft_light: color(mix(face, white, 0.44 * shine)),
            shadow: color(shadow),
            dark: color(deep),
            field: color(field),
            volume: color(mix(theme.bar_end, if dark { face } else { white }, 0.55)),
            volume_off: color(mix(face, white, 0.21 * if dark { 0.7 } else { 1.0 })),
            voice: color(if dark { theme.bar_end } else { theme.accent }),
            hairline: color(mix(face, text, if dark { 0.18 } else { 0.1 })),
            ring: color(mix(face, text, 0.55)),
            notice: color(if dark { mix(field, theme.bar_end, 0.12) } else { mix(field, [field[0], field[1], 0], 0.12) }),
            handle: color(mix(face, text, if dark { 0.3 } else { 0.19 })),
            handle_held: color(mix(face, text, if dark { 0.45 } else { 0.354 })),
            flat: theme.flat,
        }
    }
}

thread_local! {
    static NOW: Cell<Palette> = Cell::new(Palette::new(&Theme::default()));
}

/// The colors to draw with. The window and the menu in the game take turns.
pub fn look() -> Palette {
    NOW.get()
}

/// Call before drawing anything.
pub fn choose(ui: &mut egui::Ui, theme: &Theme) {
    NOW.set(Palette::new(theme));
    let id = egui::Id::unique("theme");
    if ui.data(|d| d.get_temp::<Theme>(id)).as_ref() != Some(theme) {
        ui.data_mut(|d| d.insert_temp(id, theme.clone()));
        ui.ctx().all_styles_mut(colors);
        let style = ui.ctx().global_style();
        ui.set_style(style);
        ui.ctx().request_repaint();
    }
}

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
        colors(s);
    });
}

fn colors(s: &mut egui::Style) {
        let look = look();
        let v = &mut s.visuals;
        v.panel_fill = look.face;
        v.window_fill = look.face;
        v.window_stroke = Stroke::new(1.0, look.dark);
        v.window_corner_radius = CornerRadius::ZERO;
        v.menu_corner_radius = CornerRadius::ZERO;
        v.popup_shadow = Shadow { offset: [2, 2], blur: 0, spread: 0, color: Color32::from_black_alpha(70) };
        v.text_edit_bg_color = Some(look.field);
        v.extreme_bg_color = look.soft_light;
        v.weak_text_color = Some(look.text_dim);
        v.selection.bg_fill = look.accent;
        v.selection.stroke = Stroke::new(1.0, look.on_accent);

        // `parts::raised` and `parts::sunken` draw the edges.
        let w = &mut v.widgets;
        for (state, fill) in [
            (&mut w.noninteractive, look.face),
            (&mut w.inactive, look.face),
            (&mut w.hovered, look.soft_light),
            (&mut w.active, look.hairline),
            (&mut w.open, look.hairline),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::NONE;
            state.fg_stroke = Stroke::new(1.0, look.text);
            state.corner_radius = CornerRadius::ZERO;
            state.expansion = 0.0;
        }
        // Scroll bar handles need to stand out from their track.
        w.inactive.bg_fill = look.handle;
        w.hovered.bg_fill = look.handle_held;
        w.active.bg_fill = look.handle_held;
}
