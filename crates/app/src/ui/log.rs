use super::theme::{ERROR, TEXT, TEXT_DIM};
use super::widgets::{caption, card, empty, row};
use crate::app::{App, Status};
use eframe::egui::{Button, RichText, Ui};
use protocol::Command;

pub fn show(app: &mut App, ui: &mut Ui) {
    card(ui, |ui| {
        row(ui, "Unload from game", "Puts back every setting this menu changed", |ui| {
            let connected = app.status() == Status::Connected;
            if ui.add_enabled(connected, Button::new("Unload")).clicked() {
                app.send("Unload", Command::Unload);
            }
        });
    });
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        caption(ui, "Activity");
        if ui.small_button("Copy").clicked() {
            let text: String = app.log.iter().map(|l| format!("{:8.1}  {}\n", l.at.as_secs_f32(), l.text)).collect();
            ui.ctx().copy_text(text);
        }
    });
    card(ui, |ui| {
        if app.log.is_empty() {
            empty(ui, "Nothing yet.");
            return;
        }
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        for line in app.log.iter().rev() {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new(format!("{:7.1}", line.at.as_secs_f32())).monospace().color(TEXT_DIM));
                let text = RichText::new(&line.text).color(if line.error { ERROR } else { TEXT });
                ui.add(eframe::egui::Label::new(text).wrap());
            });
        }
        ui.add_space(8.0);
    });
}
