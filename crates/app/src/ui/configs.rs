//! Named copies of every switch, slider and the look.
use super::widgets::{button, caption, card, delete_button, divider, field_edge, footnote, primary_button, row};
use crate::app::App;
use crate::settings::Config;
use egui::{vec2, Margin, RichText, TextEdit, Ui};

pub fn show(app: &mut App, ui: &mut Ui) {
    caption(ui, "Configs");
    let now = app.settings.config(String::new());
    let (mut save, mut load, mut delete) = (None, None, None);
    card(ui, |ui| {
        row(ui, "New config", "", |ui| {
            if primary_button(ui, true, "Save").clicked() {
                save = Some(None);
            }
            let hint = RichText::new(app.settings.free_config_name()).weak();
            let edit = TextEdit::singleline(&mut app.config_name).hint_text(hint).char_limit(30);
            let edit = ui.add(edit.margin(Margin::symmetric(8, 5)).min_size(vec2(0.0, 26.0)).desired_width(170.0));
            field_edge(ui, &edit);
            if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                save = Some(None);
            }
        });
        for (i, config) in app.settings.configs.iter().enumerate() {
            divider(ui);
            // From the right.
            row(ui, &config.name, &about(config, &now), |ui| {
                if delete_button(ui, ("config", i)) {
                    delete = Some(i);
                }
                if button(ui, true, "Replace").on_hover_text("Saves how everything is now under this name").clicked() {
                    save = Some(Some(i));
                }
                if button(ui, true, "Use").clicked() {
                    load = Some(i);
                }
            });
        }
    });
    footnote(ui, "A config keeps your modules with their sliders, the performance and sky settings, and the theme.");
    if let Some(slot) = save {
        app.save_config(slot);
    } else if let Some(i) = load {
        app.use_config(i);
    } else if let Some(i) = delete {
        app.settings.configs.remove(i);
    }
}

fn about(config: &Config, now: &Config) -> String {
    let modules = match config.modules.len() {
        0 => "No modules".into(),
        1 => "1 module".into(),
        n => format!("{n} modules"),
    };
    let theme = config.theme.as_ref().map(|t| format!(", {}", t.name)).unwrap_or_default();
    // The theme's colors may have changed since, and older configs have none.
    let same = match (&config.theme, &now.theme) {
        (Some(a), Some(b)) => a.is(b),
        _ => true,
    };
    let looks = (now.name.clone(), now.theme.clone(), now.game_theme.clone());
    let plain = Config { name: looks.0, theme: looks.1, game_theme: looks.2, ..config.clone() };
    modules + &theme + if same && plain == *now { ". In use" } else { "" }
}
