//! What the leaderboard draws for one player: face, platform and voice.
use super::theme::*;
use super::widgets::{icon, icons};
use egui::{
    emath::GuiRounding as _, epaint::EllipseShape, pos2, vec2, Align2, Color32, ColorImage, Context, Id, Pos2, Rect,
    Response, Role, Sense, Shape, Slider, Stroke, TextStyle, TextureHandle, TextureOptions, Ui, Vec2, WidgetInfo,
};
use protocol::{Command, Platform, Player};

const BAR: f32 = 104.0;
/// How long a volume you just set wins over what the game reports.
const SETTLE: f64 = 0.6;

fn picture(ui: &mut Ui, size: Vec2, name: &str) -> (Pos2, Response) {
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Image, true, name));
    (rect.center(), response.on_hover_text(name))
}

/// Three digits from 0 to 9, as the in-game computer shows a color.
fn color_code(color: [u8; 3]) -> String {
    color.map(|c| (f32::from(c) / 255.0 * 9.0).round().to_string()).join(" ")
}

/// A gorilla's head in the player's color.
pub fn monke(ui: &mut Ui, color: Option<[u8; 3]>) {
    let name = color.map_or("Color not known yet".into(), |c| format!("Color {}", color_code(c)));
    let (c, _) = picture(ui, vec2(24.0, 24.0), &name);
    let [r, g, b] = color.unwrap_or([128; 3]);
    let fur = Color32::from_rgb(r, g, b);
    let edge = Stroke::new(1.0, Color32::from_gray(if u32::from(r) + u32::from(g) + u32::from(b) < 120 { 120 } else { 40 }));
    let skin = Color32::from_rgb(112, 96, 92);
    let oval = |x, y, w, h, fill, stroke| Shape::Ellipse(EllipseShape { center: c + vec2(x, y), radius: vec2(w, h), fill, stroke, angle: 0.0 });
    let none = Stroke::NONE;
    ui.painter().extend([
        oval(-8.5, 0.5, 2.8, 3.2, fur, edge),
        oval(8.5, 0.5, 2.8, 3.2, fur, edge),
        oval(0.0, -0.5, 8.5, 10.0, fur, edge),
        oval(-2.7, -1.5, 3.6, 3.4, skin, none),
        oval(2.7, -1.5, 3.6, 3.4, skin, none),
        oval(0.0, 4.0, 5.6, 4.2, skin, none),
        oval(-2.7, -1.5, 1.7, 1.9, Color32::WHITE, none),
        oval(2.7, -1.5, 1.7, 1.9, Color32::WHITE, none),
        oval(-2.4, -1.3, 0.9, 1.0, Color32::BLACK, none),
        oval(2.4, -1.3, 0.9, 1.0, Color32::BLACK, none),
        Shape::line_segment([c + vec2(-2.5, 5.2), c + vec2(2.5, 5.2)], Stroke::new(1.0, Color32::from_gray(30))),
    ]);
}

const LOGOS: [&[u8]; 3] = [
    include_bytes!("../../assets/quest.png"),
    include_bytes!("../../assets/steam.png"),
    include_bytes!("../../assets/meta.png"),
];
/// The widest logo, so names line up.
const LOGO_SPACE: Vec2 = vec2(36.0, 24.0);

/// Pixel art, one point per pixel. Loaded when first needed.
fn logos(ctx: &Context) -> [TextureHandle; 3] {
    let id = Id::unique("platform logos");
    if let Some(logos) = ctx.data(|d| d.get_temp(id)) {
        return logos;
    }
    let logos = LOGOS.map(|bytes| {
        let (size, rgba) = super::read_png(bytes);
        ctx.load_texture("platform", ColorImage::from_rgba_unmultiplied(size, &rgba), TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.insert_temp(id, logos.clone()));
    logos
}

pub fn platform(ui: &mut Ui, platform: Platform, guess: bool) {
    let (name, logo) = match platform {
        Platform::Quest => ("Quest", Some(0)),
        Platform::Steam => ("SteamVR", Some(1)),
        Platform::MetaPc => ("MetaVR (PC)", Some(2)),
        Platform::Unknown => ("Platform not known", None),
    };
    let probably = if guess && logo.is_some() { "Probably " } else { "" };
    let (c, _) = picture(ui, LOGO_SPACE, &format!("{probably}{name}"));
    let painter = ui.painter();
    if let Some(i) = logo {
        let logo = &logos(ui.ctx())[i];
        let size = logo.resolution_vec2();
        // On whole pixels, so the picture stays sharp.
        let corner = (c - size / 2.0).round_to_pixels(painter.pixels_per_point());
        let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        painter.image(logo.id(), Rect::from_min_size(corner, size), whole, Color32::WHITE);
    } else {
        painter.text(c, Align2::CENTER_CENTER, "?", TextStyle::Body.resolve(ui.style()), TEXT_DIM);
    }
}

/// Where the volume and the voice end, as shares of the bar. The voice never passes the volume.
fn ends(volume: f32, level: f32, muted: bool) -> (f32, f32) {
    let volume = volume.clamp(0.0, 1.0);
    (volume, if muted { 0.0 } else { volume * level.clamp(0.0, 1.0) })
}

/// The icon mutes, and the bar coming out of it sets the volume and shows how loud the player is.
/// Call from right to left. Draws nothing for players without a microphone.
pub fn voice(ui: &mut Ui, player: &Player, level: f32, can_mute: bool) -> Option<(&'static str, Command)> {
    let mic = player.mic.unwrap_or(true);
    if !mic && !player.muted {
        return None;
    }
    let actor = player.actor;
    let mut action = None;
    // No gap, so the bar touches the icon.
    ui.spacing_mut().item_spacing.x = 0.0;
    if mic {
        let id = ui.scope_id().with(("volume", actor));
        let mut percent = shown_volume(ui, id, player.volume.unwrap_or(1.0)) * 100.0;
        if player.local || player.volume.is_none() {
            let (rect, _) = ui.allocate_exact_size(vec2(BAR, 20.0), Sense::hover());
            draw_bar(ui, rect.shrink2(vec2(10.0, 0.0)), percent / 100.0, level, player.muted);
        } else {
            let bar = ui.add_enabled_ui(can_mute, |ui| hidden_slider(ui, &mut percent)).inner;
            let inset = bar.rect.height() / 2.5;
            draw_bar(ui, bar.rect.shrink2(vec2(inset, 0.0)), percent / 100.0, level, player.muted);
            if bar.has_focus() {
                ui.painter().rect_stroke(bar.rect, 0.0, Stroke::new(1.0, TEXT_DIM), egui::StrokeKind::Inside);
            }
            if bar.changed() {
                let until = ui.input(|i| i.time) + SETTLE;
                ui.data_mut(|d| d.insert_temp(id, (percent / 100.0, until)));
                action = Some(("Volume", Command::SetVolume { actor, value: percent / 100.0 }));
            }
            bar.on_hover_text(format!("Volume {percent:.0}%"));
        }
    }
    let (symbol, color) = match (player.local, player.muted) {
        (true, _) => (icons::MICROPHONE, TEXT),
        (_, true) => (icons::MUTED, ERROR),
        _ => (icons::SPEAKER, TEXT),
    };
    if player.local {
        ui.add_sized(vec2(26.0, 24.0), icon(symbol, 16.0, color)).on_hover_text("Your microphone");
    } else {
        let (rect, click) = ui
            .add_enabled_ui(can_mute, |ui| ui.allocate_exact_size(vec2(26.0, 24.0), Sense::click()))
            .inner;
        if click.hovered() || click.has_focus() {
            ui.painter().rect_filled(rect, 0.0, VOLUME_OFF);
        }
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, symbol, icon_font(16.0), color);
        click.widget_info(|| WidgetInfo::selected(Role::CheckBox, can_mute, player.muted, format!("Mute {}", player.name)));
        if click.clicked() {
            action = Some(("Mute", Command::SetMute { actor, value: !player.muted }));
        }
        click.on_hover_text(if player.muted { "Unmute" } else { "Mute" });
    }
    action
}

/// The volume you just set, until the game has had time to report it.
fn shown_volume(ui: &Ui, id: Id, reported: f32) -> f32 {
    match ui.data(|d| d.get_temp::<(f32, f64)>(id)) {
        Some((set, until)) if ui.input(|i| i.time) < until => set,
        _ => reported,
    }
}

/// egui handles the mouse and keyboard, `draw_bar` the looks.
fn hidden_slider(ui: &mut Ui, percent: &mut f32) -> Response {
    ui.spacing_mut().slider_width = BAR;
    let v = ui.visuals_mut();
    v.selection.bg_fill = Color32::TRANSPARENT;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.bg_fill = Color32::TRANSPARENT;
        w.fg_stroke = Stroke::NONE;
    }
    ui.add(Slider::new(percent, 0.0..=100.0).step_by(1.0).show_value(false))
}

fn draw_bar(ui: &Ui, rect: Rect, volume: f32, level: f32, muted: bool) {
    let (volume, voice) = ends(volume, level, muted);
    let part = |share: f32, height: f32| {
        let (top, bottom) = (rect.center().y - height / 2.0, rect.center().y + height / 2.0);
        Rect::from_min_max(pos2(rect.left(), top), pos2(rect.left() + rect.width() * share, bottom))
    };
    let painter = ui.painter();
    // The line joins the bar to the icon.
    painter.rect_filled(part(1.0, 2.0).with_min_x(rect.left() - 9.0), 0.0, HAIRLINE);
    painter.rect_filled(part(volume, 6.0), 0.0, if muted { VOLUME_OFF } else { VOLUME });
    if voice > 0.0 {
        painter.rect_filled(part(voice, 10.0), 0.0, VOICE);
    }
    // Marks the volume you set, and is what you drag.
    let end = pos2(rect.left() + rect.width() * volume, rect.center().y);
    painter.rect_filled(Rect::from_center_size(end, vec2(3.0, 14.0)), 0.0, if muted { HAIRLINE } else { TEXT_DIM });
}

#[cfg(test)]
mod tests {
    use super::super::widgets::tests::{frame, press};
    use super::*;
    use egui::Event;

    #[test]
    fn the_voice_never_passes_the_volume() {
        for volume in [0.0, 0.3, 1.0] {
            for level in [0.0, 0.5, 1.0, 9.0] {
                let (max, voice) = ends(volume, level, false);
                assert!(max == volume && voice <= max);
                assert_eq!(ends(volume, level, true).1, 0.0);
            }
        }
        assert_eq!(ends(0.5, 1.0, false).1, 0.5);
    }

    #[test]
    fn logos_fit_their_space() {
        for bytes in LOGOS {
            let ([width, height], rgba) = super::super::read_png(bytes);
            assert!(width as f32 <= LOGO_SPACE.x && height as f32 <= LOGO_SPACE.y);
            assert_eq!(rgba.len(), width * height * 4);
        }
    }

    #[test]
    fn color_codes_match_the_game() {
        assert_eq!(color_code([255, 0, 113]), "9 0 4");
        assert_eq!(color_code([28, 142, 227]), "1 5 8");
    }

    #[test]
    fn dragging_sets_the_volume_and_a_late_report_does_not_undo_it() {
        let ctx = Context::default();
        let player = Player { actor: 4, volume: Some(1.0), ..Default::default() };
        let show = |events| frame(&ctx, events, |ui| (ui.horizontal(|ui| voice(ui, &player, 0.0, true)).inner, ()).0);
        show(vec![]);
        let at = |x| pos2(x, 10.0);
        show(vec![Event::PointerMoved(at(90.0))]);
        show(vec![press(at(90.0), true)]);
        let Some(("Volume", Command::SetVolume { actor: 4, value })) = show(vec![Event::PointerMoved(at(50.0))]) else {
            panic!("no volume")
        };
        assert!((0.3..0.7).contains(&value), "{value}");
        assert_eq!(show(vec![press(at(50.0), false)]), None);
        // The report still says 100%, so this would be a new change if the bar had jumped back.
        assert_eq!(show(vec![]), None);
        let held = frame(&ctx, vec![], |ui| {
            ui.horizontal(|ui| shown_volume(ui, ui.scope_id().with(("volume", 4)), 1.0)).inner
        });
        assert_eq!(held, value);
    }
}
