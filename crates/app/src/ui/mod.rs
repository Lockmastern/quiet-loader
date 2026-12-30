//! The window. Each tab has its own file, and `glass` and `lite` hold the two looks.
mod audio;
mod computer;
mod dashboard;
mod friends;
mod info;
mod keybinds;
#[path = "lite/sound.rs"]
pub mod sound;
#[cfg_attr(feature = "lite", path = "lite/layout.rs")]
#[cfg_attr(not(feature = "lite"), path = "glass/layout.rs")]
mod layout;
#[cfg(feature = "lite")]
pub mod keyboard;
mod configs;
mod log;
mod looks;
mod master;
mod misc;
mod mods;
mod modules;
#[cfg_attr(feature = "lite", path = "lite/parts.rs")]
#[cfg_attr(not(feature = "lite"), path = "glass/parts.rs")]
mod parts;
mod player;
mod room;
mod session;
mod settings;
mod stealth;
#[cfg_attr(feature = "lite", path = "lite/theme.rs")]
#[cfg_attr(not(feature = "lite"), path = "glass/theme.rs")]
mod theme;
mod visuals;
mod widgets;
mod window;

use crate::app::{App, Status, Tab};
use egui::{
    self, vec2, Align2, Color32, CornerRadius, FontId, Frame, Label, Margin, RichText, Shadow, Stroke, Ui,
};
use protocol::Category;
use theme::*;
use widgets::{caption, card, icon, icons, primary_button, warning};

pub use layout::show;
pub use theme::apply as style;
pub use window::draw_for_game;

const TABS: [(Tab, &str, &str); 15] = [
    (Tab::Dashboard, "Dashboard", icons::GAUGE),
    (Tab::Mods, "Mods", icons::APPS),
    (Tab::Room, "Room", icons::PEOPLE),
    (Tab::Info, "Info", icons::SEARCH),
    (Tab::Movement, "Movement", icons::WALK),
    (Tab::Visuals, "Visual", icons::SUN),
    (Tab::Advantage, "Advantage", icons::BOLT),
    (Tab::Master, "Master", icons::SHIELD),
    (Tab::Fun, "Fun", icons::EMOJI),
    (Tab::Stealth, "Stealth", icons::HIDDEN),
    (Tab::Misc, "Misc", icons::PUZZLE),
    (Tab::Keybinds, "Keybinds", icons::KEYBOARD),
    (Tab::Settings, "Settings", icons::GEAR),
    (Tab::Log, "Log", icons::DOCUMENT),
    // Drawn against the right edge by the tab bar, on its own.
    (Tab::Computer, "Computer", icons::MONITOR),
];

/// The size and RGBA pixels of a built-in picture.
fn read_png(bytes: &[u8]) -> ([usize; 2], Vec<u8>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().expect("a valid PNG");
    let mut pixels = vec![0; reader.output_buffer_size().expect("a small picture")];
    let info = reader.next_frame(&mut pixels).expect("a valid PNG");
    ([info.width as usize, info.height as usize], pixels)
}

/// The logo at the size it is shown, also used as the window's icon.
pub fn logo() -> egui::IconData {
    const SIZE: usize = 64;
    let ([side, _], full) = read_png(include_bytes!("../../assets/icon.png"));
    // The file is a square RGBA image whose side is a multiple of SIZE. Average each block.
    let step = side / SIZE;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            for channel in 0..4 {
                let sum: usize = (0..step * step)
                    .map(|i| full[((y * step + i / step) * side + x * step + i % step) * 4 + channel] as usize)
                    .sum();
                rgba.push((sum / (step * step)) as u8);
            }
        }
    }
    egui::IconData { rgba, width: SIZE as u32, height: SIZE as u32 }
}

/// Loaded when first needed, once for the window and once for the menu in the game.
fn logo_texture(ctx: &egui::Context) -> egui::TextureHandle {
    let id = egui::Id::unique("logo");
    if let Some(logo) = ctx.data(|d| d.get_temp(id)) {
        return logo;
    }
    let icon = logo();
    let image = egui::ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
    let smooth = egui::TextureOptions::LINEAR.with_mipmap_mode(Some(egui::TextureFilter::Linear));
    let logo = ctx.load_texture("logo", image, smooth);
    ctx.data_mut(|d| d.insert_temp(id, logo.clone()));
    logo
}

fn page_body(app: &mut App, ui: &mut Ui) {
    if app.tab != Tab::Stealth {
        app.confirm = None;
    }
    match app.tab {
        Tab::Log => log::show(app, ui),
        Tab::Stealth => stealth::show(app, ui),
        Tab::Settings => settings::show(app, ui),
        Tab::Misc if app.status() != Status::Connected => misc::show(app, ui),
        _ if app.status() != Status::Connected => {
            card(ui, |ui| {
                ui.add_space(26.0);
                ui.vertical_centered(|ui| {
                    ui.add(icon(icons::LINK, 30.0, look().text_dim));
                    ui.add_space(10.0);
                    ui.label(RichText::new("Not connected").font(semibold(17.0)));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Start Gorilla Tag, then load the menu from the Log tab.").color(look().text_dim));
                    ui.add_space(14.0);
                    if primary_button(ui, true, "Go to Log").clicked() {
                        app.tab = Tab::Log;
                    }
                });
                ui.add_space(26.0);
            });
        }
        Tab::Dashboard => dashboard::show(app, ui),
        Tab::Mods => mods::show(app, ui),
        Tab::Keybinds => keybinds::show(app, ui),
        Tab::Misc => misc::show(app, ui),
        Tab::Visuals => visuals::show(app, ui),
        Tab::Movement => modules::page(app, ui, Category::Movement),
        Tab::Room => room::show(app, ui),
        Tab::Info => info::show(app, ui),
        Tab::Advantage => modules::page(app, ui, Category::Advantage),
        Tab::Master => master::show(app, ui),
        Tab::Fun => modules::page(app, ui, Category::Fun),
        Tab::Computer => computer::show(app, ui),
    }
}

/// A message that floats over the bottom of the page for a few seconds.
fn notice(app: &App, ui: &Ui) {
    let Some((_, error, text)) = &app.notice else { return };
    let text = app.shown(text);
    let (symbol, color) = if *error { (icons::WARNING, look().error) } else { (icons::CHECK, look().good) };
    let max = (ui.ctx().content_rect().width() - layout::LEFT - 110.0).min(460.0);
    egui::Area::new(egui::Id::unique("notice"))
        .anchor(Align2::CENTER_BOTTOM, vec2(layout::LEFT / 2.0, -18.0))
        .interactable(false)
        .show(ui.ctx(), |ui| {
            Frame::new()
                .fill(look().notice)
                .stroke(Stroke::new(1.0, look().text))
                .corner_radius(CornerRadius::same(NOTICE_RADIUS))
                .shadow(Shadow { offset: [0, 6], blur: 22, spread: 0, color: Color32::from_black_alpha(130) })
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(icon(symbol, 15.0, color));
                        let galley = ui.painter().layout(text.to_string(), FontId::proportional(14.0), look().text, max);
                        ui.add(Label::new(galley).selectable(false));
                    });
                });
        });
}

pub fn status_text(status: &Status) -> (Color32, &'static str) {
    match status {
        Status::NoGame => (Color32::GRAY, "Game not running"),
        Status::Looking => (look().warn, "Checking the game"),
        Status::Ready => (look().warn, "Ready to load"),
        Status::Injecting => (look().warn, "Loading"),
        Status::WaitingForAgent => (look().warn, "Waiting for the agent"),
        Status::Connected => (look().good, "Connected"),
    }
}

/// Draws a card of controls, greyed out with the reason if its feature is unavailable.
pub fn section(app: &mut App, ui: &mut Ui, feature: &str, title: &str, body: impl FnOnce(&mut App, &mut Ui)) {
    caption(ui, title);
    let reason = app.unavailable(feature).map(str::to_owned);
    if let Some(reason) = &reason {
        warning(ui, format!("Not available with this game version: {reason}"));
    }
    ui.add_enabled_ui(reason.is_none(), |ui| card(ui, |ui| body(app, ui)));
}
