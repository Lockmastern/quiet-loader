use super::widgets::{footnote, stats};
use crate::app::App;
use eframe::egui::Ui;

pub fn show(app: &mut App, ui: &mut Ui) {
    let s = &app.state;
    let display = if s.vr { "VR" } else { "Monitor" };
    stats(ui, &[("FPS", format!("{:.0}", s.fps)), ("Display", display.into())]);
    if let Some(h) = &app.hello {
        footnote(ui, format!("Game {}, Unity {}", h.game_version, h.unity_version));
    }
}
