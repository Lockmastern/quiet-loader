//! The Misc tab: the soundboard and music player, then the modules.
use super::widgets::pages;
use super::{audio, modules};
use crate::app::{App, Status};
use egui::Ui;
use protocol::Category;

pub fn show(app: &mut App, ui: &mut Ui) {
    // The modules need the game.
    let names = if app.status() == Status::Connected { &["Audio", "Modules"][..] } else { &["Audio"] };
    pages(ui, names, &mut app.misc);
    match app.misc {
        0 => audio::show(app, ui),
        _ => modules::groups(app, ui, Category::Misc),
    }
}
