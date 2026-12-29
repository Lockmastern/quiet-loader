//! Themes and the user's own colors.
use super::visuals::pick;
use super::widgets::{button, caption, card, delete_button, divider, field_edge, footnote, row, toggle};
use crate::app::App;
use crate::themes::built_in;
use egui::{vec2, Margin, TextEdit, Ui};

pub fn show(app: &mut App, ui: &mut Ui) {
    let s = &mut app.settings;
    caption(ui, "Theme");
    let mut themes = built_in();
    themes.extend(s.themes.iter().cloned());
    let entries = || themes.iter().enumerate().map(|(i, theme)| (i, theme.name.clone()));
    let current = themes.iter().position(|t| t.is(&s.theme)).unwrap_or(0);
    card(ui, |ui| {
        row(ui, "Theme", "", |ui| {
            if let Some(i) = pick(ui, "theme", current, entries().collect()) {
                s.theme = themes[i].clone();
            }
        });
        divider(ui);
        row(ui, "In the game", "The menu inside Gorilla Tag can look different", |ui| {
            let chosen = s.game_theme.as_ref().and_then(|t| themes.iter().position(|other| other.is(t)));
            let mut list = vec![(None, "Same as the window".to_owned())];
            list.extend(entries().map(|(i, name)| (Some(i), name)));
            if let Some(choice) = pick(ui, "game theme", chosen, list) {
                s.game_theme = choice.map(|i| themes[i].clone());
            }
        });
        divider(ui);
        row(ui, "Make your own", "Starts as a copy of the theme above", |ui| {
            if button(ui, true, "New theme").clicked() {
                s.new_theme();
            }
        });
    });
    ui.add_space(12.0);
    // Only the user's own can be changed.
    let Some(own) = s.themes.iter().find(|t| t.is(&s.theme)).cloned() else { return };
    let mut theme = own.clone();
    let mut delete = false;
    caption(ui, "Your theme");
    card(ui, |ui| {
        row(ui, "Name", "", |ui| {
            delete = delete_button(ui, ("theme", own.id));
            let edit = TextEdit::singleline(&mut theme.name).char_limit(24).margin(Margin::symmetric(8, 5));
            let edit = ui.add(edit.min_size(vec2(0.0, 26.0)).desired_width(170.0));
            field_edge(ui, &edit);
        });
        for (name, about, color) in [
            ("Window", "Background and buttons", &mut theme.window),
            ("Fields", "Lists, text fields and check boxes", &mut theme.field),
            ("Text", "", &mut theme.text),
            ("Accent", "Title bar, selections and the pointer in the game", &mut theme.accent),
            ("Second accent", "Right end of the title bar, volume bars", &mut theme.bar_end),
        ] {
            divider(ui);
            row(ui, name, about, |ui| {
                ui.spacing_mut().interact_size.x = 78.0;
                let response = ui.color_edit_button_srgb(color);
                field_edge(ui, &response);
                super::widgets::click_sound(&response);
            });
        }
        divider(ui);
        row(ui, "Flat", "Thin outlines in place of raised edges", |ui| toggle(ui, &mut theme.flat, "Flat"));
    });
    if theme.adjusted() {
        footnote(ui, "Some of these colors are too close to read the text, so a similar one is used in their place.");
    }
    if delete {
        s.delete_theme(&own);
    } else if theme != own {
        s.edit_theme(theme);
    }
}
