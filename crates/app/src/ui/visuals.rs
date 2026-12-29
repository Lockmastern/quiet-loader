use super::{modules, section};
use super::widgets::{divider, drop_down, drop_down_edge, footnote, row, segmented, slider, toggle, warning};
use crate::app::App;
use egui::{vec2, Align, ComboBox, Layout, Response, Ui};
use protocol::{Category, Command, Weather};

/// True once an edit is finished, so dragging does not send a command per frame.
pub fn finished(r: &Response) -> bool {
    r.drag_stopped() || (r.changed() && !r.dragged())
}

pub fn show(app: &mut App, ui: &mut Ui) {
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
pub fn number_repeats(names: &[String]) -> Vec<String> {
    let count = |list: &[String], name: &String| list.iter().filter(|n| *n == name).count();
    let label = |(i, name): (usize, &String)| match count(names, name) {
        1 => name.clone(),
        _ => format!("{name} {}", count(&names[..=i], name)),
    };
    names.iter().enumerate().map(label).collect()
}

/// Drop-down whose first entry is the game's own value. Returns a new selection.
pub fn choice(ui: &mut Ui, label: &str, current: Option<i32>, names: &[String]) -> Option<Option<i32>> {
    let mut entries = vec![(None, "Game default".to_owned())];
    entries.extend(names.iter().enumerate().map(|(i, name)| (Some(i as i32), name.clone())));
    row(ui, label, "", |ui| pick(ui, label, current, entries))
}

/// A drop-down. Returns a new selection.
pub fn pick<T: PartialEq + Copy>(ui: &mut Ui, id: &str, current: T, entries: Vec<(T, String)>) -> Option<T> {
    let mut picked = None;
    let shown = entries.iter().find(|(value, _)| *value == current).map_or("Unknown", |(_, name)| name);
    let combo = ComboBox::from_id_salt(id).width(150.0).selected_text(shown);
    let combo = drop_down(ui, combo).show_ui(ui, |ui| {
        for (value, name) in &entries {
            if ui.selectable_label(current == *value, name).clicked() {
                picked = Some(*value);
                super::sound::click();
            }
        }
    });
    drop_down_edge(ui, &combo.response);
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
