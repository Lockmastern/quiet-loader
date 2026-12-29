use super::{modules, section};
use super::widgets::{card, divider, drop_down, drop_down_edge, footnote, row, segmented, slider, toggle, warning};
use crate::app::App;
use egui::{vec2, Align, ComboBox, Layout, Response, Ui};
use protocol::{Category, Command, Weather};

/// True once an edit is finished, so dragging does not send a command per frame.
fn finished(r: &Response) -> bool {
    r.drag_stopped() || (r.changed() && !r.dragged())
}

pub fn show(app: &mut App, ui: &mut Ui) {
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
    });
    if app.state.vr {
        footnote(ui, "In VR the headset sets the frame rate, so the cap mostly affects monitor play.");
    }
    ui.add_space(12.0);

    if let Some(reason) = &app.state.sky_blocked {
        warning(ui, reason);
    }
    section(app, ui, "sky", "Sky", |app, ui| {
        let slots = number_repeats(&app.state.time_slots);
        if let Some(value) = choice(ui, "Time of day", app.settings.time, &slots) {
            app.settings.time = value;
            app.send("Time of day", Command::SetTime { value });
        }
        divider(ui);
        let kinds = [(Weather::Default, "Game default"), (Weather::Clear, "Clear"), (Weather::Rain, "Rain or snow")];
        if let Some(value) = row(ui, "Weather", "", |ui| segmented(ui, app.settings.weather, &kinds)) {
            app.settings.weather = value;
            app.send("Weather", Command::SetWeather { value });
        }
    });
    ui.add_space(12.0);
    modules::groups(app, ui, Category::Visual);
    footnote(ui, "Only you see these changes.");
    ui.add_space(12.0);

    card(ui, |ui| {
        row(ui, "Remember these settings", "And every module, whenever I connect", |ui| {
            toggle(ui, &mut app.settings.reapply, "Remember these settings")
        });
    });
}

/// A switch and a slider that works while the switch is on. Returns whether the edit is finished.
pub fn optional_slider(
    ui: &mut Ui,
    name: &str,
    about: &str,
    on: &mut bool,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    suffix: &str,
) -> Option<bool> {
    row(ui, name, about, |ui| {
        let toggled = toggle(ui, on, name).changed();
        let size = vec2(ui.available_width(), 30.0);
        let enabled = *on;
        let edit = ui
            .allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
                ui.add_enabled_ui(enabled, |ui| slider(ui, value, range, step, suffix)).inner
            })
            .inner;
        (toggled || edit.changed() || edit.drag_stopped()).then(|| toggled || finished(&edit))
    })
}

/// The game reuses some names, so repeats become "sunrise 1", "sunrise 2".
fn number_repeats(names: &[String]) -> Vec<String> {
    let count = |list: &[String], name: &String| list.iter().filter(|n| *n == name).count();
    let label = |(i, name): (usize, &String)| match count(names, name) {
        1 => name.clone(),
        _ => format!("{name} {}", count(&names[..=i], name)),
    };
    names.iter().enumerate().map(label).collect()
}

/// Drop-down whose first entry is the game's own value. Returns a new selection.
fn choice(ui: &mut Ui, label: &str, current: Option<i32>, names: &[String]) -> Option<Option<i32>> {
    const DEFAULT: &str = "Game default";
    let name = |v: Option<i32>| match v {
        None => DEFAULT.to_owned(),
        Some(i) => names.get(i as usize).cloned().unwrap_or_else(|| format!("#{i}")),
    };
    let mut picked = None;
    row(ui, label, "", |ui| {
        let combo = ComboBox::from_id_salt(label).width(150.0).selected_text(name(current));
        let combo = drop_down(ui, combo).show_ui(ui, |ui| {
            for value in std::iter::once(None).chain((0..names.len() as i32).map(Some)) {
                if ui.selectable_label(current == value, name(value)).clicked() {
                    picked = Some(value);
                }
            }
        });
        drop_down_edge(ui, &combo.response);
    });
    picked
}

#[cfg(test)]
mod tests {
    #[test]
    fn repeated_names_are_numbered() {
        let names = ["night", "sunrise", "sunrise", "noon"].map(String::from);
        assert_eq!(super::number_repeats(&names), ["night", "sunrise 1", "sunrise 2", "noon"]);
    }
}
