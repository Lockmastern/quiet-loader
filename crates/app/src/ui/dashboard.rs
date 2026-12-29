use super::visuals::{choice, optional_slider};
use super::widgets::{card, divider, footnote, row, stats, toggle};
use super::{modules, section};
use crate::app::App;
use egui::Ui;
use protocol::{Category, Command};

pub fn show(app: &mut App, ui: &mut Ui) {
    stats(ui, &[("FPS", format!("{:.0}", app.state.fps))]);
    ui.add_space(12.0);
    section(app, ui, "visuals", "Performance", |app, ui| {
        let mut on = app.settings.fps_cap.is_some();
        let mut cap = app.settings.fps_cap.unwrap_or(120) as f32;
        if let Some(done) = optional_slider(ui, "FPS cap", "", &mut on, &mut cap, 30.0..=500.0, 1.0, " fps") {
            app.settings.fps_cap = on.then_some(cap.round() as i32);
            if done {
                app.send("FPS cap", Command::SetFpsCap { value: app.settings.fps_cap });
            }
        }
        divider(ui);

        let mut on = app.settings.render_scale.is_some();
        let mut percent = app.settings.render_scale.unwrap_or(1.0) * 100.0;
        if let Some(done) = optional_slider(ui, "Render scale", "", &mut on, &mut percent, 50.0..=200.0, 5.0, "%") {
            app.settings.render_scale = on.then_some(percent / 100.0);
            if done {
                app.send("Render scale", Command::SetRenderScale { value: app.settings.render_scale });
            }
        }
        divider(ui);

        let levels = app.state.quality_levels.clone();
        if levels.len() < 2 && app.settings.quality.is_none() {
            row(ui, "Quality", "", |ui| ui.weak("This game version has only one level"));
        } else if let Some(value) = choice(ui, "Quality", app.settings.quality, &levels) {
            app.settings.quality = value;
            app.send("Quality", Command::SetQuality { value });
        }
        modules::performance(app, ui);
    });
    if app.state.vr {
        footnote(ui, "In VR the headset sets the frame rate, so the cap mostly affects monitor play.");
    }
    ui.add_space(12.0);

    modules::groups(app, ui, Category::General);
    card(ui, |ui| {
        row(ui, "Remember these settings", "Every tab. Applied again whenever I connect", |ui| {
            toggle(ui, &mut app.settings.reapply, "Remember these settings")
        });
    });
}
