//! The Misc tab: Quiet Loader's own switches, then the modules.
use super::visuals::{self, pick};
use super::widgets::{caption, card, divider, row, slider, toggle};
use super::{modules, presets};
use crate::app::{App, Status};
use egui::Ui;
use protocol::{Category, NoticeKind};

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
        divider(ui);
        row(ui, "Start minimized", "Opens in the taskbar", |ui| {
            toggle(ui, &mut app.settings.start_minimized, "Start minimized")
        });
    });
    ui.add_space(12.0);
    notices(app, ui);
    presets::show(app, ui);
}

const TRY: &str = "Notifications look like this";

fn notices(app: &mut App, ui: &mut Ui) {
    caption(ui, "In-game notifications");
    let before = app.settings.clone();
    let mut finished = false;
    card(ui, |ui| {
        let about = "Joins, tags, modules and errors, without opening the menu. Only you see them";
        row(ui, "Show notifications", about, |ui| toggle(ui, &mut app.settings.notices, "Show notifications"));
        if !app.settings.notices {
            return;
        }
        divider(ui);
        row(ui, "Corner", "", |ui| {
            let corners = ["Top right", "Top left", "Bottom right", "Bottom left"];
            let entries = corners.iter().enumerate().map(|(i, name)| (i as u8, name.to_string())).collect();
            if let Some(corner) = pick(ui, "notice corner", app.settings.notice_corner, entries) {
                app.settings.notice_corner = corner;
            }
        });
        divider(ui);
        row(ui, "How long they stay", "", |ui| {
            let edit = slider(ui, &mut app.settings.notice_seconds, 2.0..=15.0, 1.0, " s");
            finished = visuals::finished(&edit);
        });
        divider(ui);
        row(ui, "Sound", "A soft tone with each one", |ui| toggle(ui, &mut app.settings.notice_sound, "Sound"));
    });
    let now = &app.settings;
    let changed = now.notices != before.notices
        || now.notice_corner != before.notice_corner
        || now.notice_sound != before.notice_sound;
    // Shows what the change looks like.
    if changed || finished {
        app.toast(NoticeKind::Info, TRY);
    }
    ui.add_space(12.0);
}
