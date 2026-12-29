//! The Misc tab: Quiet Loader's own switches, then the modules.
use super::modules;
use super::widgets::{caption, card, divider, row, toggle};
use crate::app::{App, Status};
use egui::Ui;
use protocol::Category;

pub fn show(app: &mut App, ui: &mut Ui) {
    own(app, ui);
    modules::groups(app, ui, Category::Misc);
}

/// The switches that also work without the game.
pub fn own(app: &mut App, ui: &mut Ui) {
    caption(ui, "Quiet Loader");
    card(ui, |ui| {
        let about = "Press Y for this window inside the game. Point with your right hand, click with the trigger";
        let menu = row(ui, "In-game menu", about, |ui| toggle(ui, &mut app.settings.game_menu, "In-game menu"));
        if menu.changed() && app.status() == Status::Connected {
            app.allow_menu();
        }
        divider(ui);
        row(ui, "Always on top", "Keeps this window above the game", |ui| {
            toggle(ui, &mut app.settings.on_top, "Always on top")
        });
    });
    ui.add_space(12.0);
}
