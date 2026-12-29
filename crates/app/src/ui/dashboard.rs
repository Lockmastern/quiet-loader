use super::modules;
use super::widgets::{footnote, stats};
use crate::app::App;
use egui::Ui;
use protocol::Category;

pub fn show(app: &mut App, ui: &mut Ui) {
    let s = &app.state;
    let display = if s.vr { "VR" } else { "Monitor" };
    stats(ui, &[("FPS", format!("{:.0}", s.fps)), ("Display", display.into())]);
    if let Some(h) = &app.hello {
        footnote(ui, format!("Game {}, Unity {}", h.game_version, h.unity_version));
    }
    ui.add_space(12.0);
    modules::groups(app, ui, Category::General);
}
