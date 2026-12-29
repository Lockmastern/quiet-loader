//! Three slots that hold every switch and slider.
use super::widgets::{button, caption, card, divider, row};
use crate::app::App;
use crate::settings::Preset;
use egui::Ui;

pub fn show(app: &mut App, ui: &mut Ui) {
    caption(ui, "Presets");
    card(ui, |ui| {
        for slot in 0..app.settings.presets.len() {
            if slot > 0 {
                divider(ui);
            }
            let about = about(app.settings.presets[slot].as_ref());
            let used = app.settings.presets[slot].is_some();
            // From the right.
            let (load, save) = row(ui, &format!("Preset {}", slot + 1), &about, |ui| {
                let save = button(ui, true, "Save").on_hover_text("Replaces this preset with how everything is now");
                (button(ui, used, "Use").clicked(), save.clicked())
            });
            if save {
                app.save_preset(slot);
            } else if load {
                app.use_preset(slot);
            }
        }
    });
    ui.add_space(12.0);
}

fn about(preset: Option<&Preset>) -> String {
    match preset.map(|p| p.modules.len()) {
        None => "Empty. Save keeps every switch and slider as it is now".into(),
        Some(0) => "Every module off".into(),
        Some(1) => "1 module on".into(),
        Some(n) => format!("{n} modules on"),
    }
}
