//! The Keybinds tab: the button for everything a module does, and buttons that switch modules.
use super::section;
use super::theme::*;
use super::visuals::pick;
use super::widgets::{button, divider, empty, footnote, row};
use crate::app::{App, Binding};
use egui::{vec2, Align, Button, Event, Key, Layout, RichText, Ui};
use protocol::{Bind, ToggleBind};
use std::collections::BTreeMap;

pub fn show(app: &mut App, ui: &mut Ui) {
    listen_here(app, ui);
    let mut act = None;
    section(app, ui, "keybinds", "Switch a module on and off", |app, ui| toggles(app, ui, &mut act));
    ui.add_space(12.0);
    section(app, ui, "keybinds", "Buttons of modules", |app, ui| uses(app, ui, &mut act));
    footnote(ui, "The first button is for keyboard and mouse, the second for controllers in VR. Click one, then press the new button. Shift, Ctrl, Alt and mouse buttons can only be chosen while the game is in front. Y (menu), F8 (panic key) and Esc (cancel) are taken.");
    match act {
        Some(Act::Listen(binding, vr)) => app.listen(binding, vr),
        Some(Act::Cancel) => app.stop_listening(),
        Some(Act::Clear(binding, vr)) => app.bind(&binding, vr, ""),
        Some(Act::Reset(id)) => {
            app.settings.keys.remove(&id);
            app.settings.hands.remove(&id);
        }
        Some(Act::Remove(module)) => {
            app.settings.toggles.remove(&module);
        }
        Some(Act::Add(module)) => {
            app.settings.toggles.insert(module, ToggleBind::default());
        }
        None => {}
    }
}

enum Act {
    Listen(Binding, bool),
    Cancel,
    Clear(Binding, bool),
    /// Back to the usual buttons.
    Reset(String),
    Remove(String),
    Add(String),
}

fn uses(app: &mut App, ui: &mut Ui, act: &mut Option<Act>) {
    if app.state.binds.is_empty() {
        return empty(ui, "Nothing here yet.");
    }
    let shared = shared(app);
    for (i, bind) in app.state.binds.iter().enumerate() {
        if i > 0 {
            divider(ui);
        }
        let s = &app.settings;
        // What was just chosen shows at once, before the game reports it.
        let now = |own: &BTreeMap<String, String>, game: &Option<String>| {
            game.as_ref().map(|game| own.get(&bind.id).unwrap_or(game).clone())
        };
        let (key, hand) = (now(&s.keys, &bind.key), now(&s.hands, &bind.hand));
        let changed = s.keys.contains_key(&bind.id) || s.hands.contains_key(&bind.id);
        let binding = Binding::Use(bind.id.clone());
        let warning = shared.get(&binding_id(&binding)).map_or(String::new(), |other| format!("Same button as {other}"));
        row(ui, &bind.name, &warning, |ui| {
            // Controls are placed from the right.
            if button(ui, changed, "Reset").clicked() {
                *act = Some(Act::Reset(bind.id.clone()));
            }
            field(app, ui, &binding, true, hand.as_deref(), act);
            field(app, ui, &binding, false, key.as_deref(), act);
        });
    }
}

fn toggles(app: &mut App, ui: &mut Ui, act: &mut Option<Act>) {
    let shared = shared(app);
    for (id, toggle) in &app.settings.toggles {
        let name = app.state.modules.iter().find(|m| m.id == *id).map_or(id, |m| &m.name);
        let binding = Binding::Toggle(id.clone());
        let warning = shared.get(&binding_id(&binding)).map_or(String::new(), |other| format!("Same button as {other}"));
        row(ui, name, &warning, |ui| {
            if button(ui, true, "Remove").clicked() {
                *act = Some(Act::Remove(id.clone()));
            }
            field(app, ui, &binding, true, Some(&toggle.hand), act);
            field(app, ui, &binding, false, Some(&toggle.key), act);
        });
        divider(ui);
    }
    row(ui, "Add a module", "It comes back with the value it had last", |ui| {
        let left: Vec<_> = app.state.modules.iter().enumerate().filter(|(_, m)| !app.settings.toggles.contains_key(&m.id)).collect();
        let mut entries = vec![(None, "Choose".to_owned())];
        entries.extend(left.iter().map(|(i, m)| (Some(*i), m.name.clone())));
        entries[1..].sort_by(|a, b| a.1.cmp(&b.1));
        if let Some(Some(i)) = pick(ui, "add a toggle", None, entries) {
            *act = Some(Act::Add(app.state.modules[i].id.clone()));
        }
    });
}

/// One button that can be changed, with a cross that takes it away. `None` leaves the place empty.
fn field(app: &App, ui: &mut Ui, binding: &Binding, vr: bool, input: Option<&str>, act: &mut Option<Act>) {
    const SIZE: egui::Vec2 = vec2(104.0, 26.0);
    ui.allocate_ui_with_layout(vec2(SIZE.x + 30.0, SIZE.y), Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_width(SIZE.x + 30.0);
        ui.spacing_mut().item_spacing.x = 3.0;
        let Some(input) = input else { return };
        if button(ui, !input.is_empty(), "×").on_hover_text("No button").clicked() {
            *act = Some(Act::Clear(binding.clone(), vr));
        }
        let listening = app.listening.as_ref().is_some_and(|(b, v, _)| b == binding && *v == vr);
        let text = match input {
            _ if listening => RichText::new("Press one..."),
            "" => RichText::new("None").color(look().text_dim),
            _ => RichText::new(shown(input)),
        };
        let response = ui.add_sized(SIZE, Button::new(text).truncate());
        super::widgets::button_edge(ui, &response);
        let response = response.on_hover_text(if vr { "Controller" } else { "Keyboard and mouse" });
        if response.clicked() {
            // Otherwise Space or Enter would click it again instead of being chosen.
            response.surrender_focus();
            *act = Some(if listening { Act::Cancel } else { Act::Listen(binding.clone(), vr) });
        }
    });
}

/// The game sees keys only while it is in front, so this window looks for them as well.
fn listen_here(app: &mut App, ui: &mut Ui) {
    let Some((binding, vr, _)) = app.listening.clone() else { return };
    let pressed = ui.input_mut(|i| {
        let key = i.events.iter().find_map(|e| match e {
            Event::Key { key, physical_key, pressed: true, repeat: false, .. } => Some(physical_key.unwrap_or(*key)),
            _ => None,
        });
        i.events.retain(|e| !matches!(e, Event::Key { .. } | Event::Text(_)));
        key
    });
    match pressed {
        Some(Key::Escape) => app.stop_listening(),
        Some(key) if !vr => {
            if let Some(name) = key_name(key) {
                app.stop_listening();
                app.bind(&binding, false, &name);
            }
        }
        _ => {}
    }
}

/// The game's name of a key, if it can be chosen.
fn key_name(key: Key) -> Option<String> {
    let name = format!("{key:?}");
    let other = match name.as_str() {
        "Y" | "F8" | "Escape" => return None,
        "ArrowUp" => "UpArrow",
        "ArrowDown" => "DownArrow",
        "ArrowLeft" => "LeftArrow",
        "ArrowRight" => "RightArrow",
        "Backtick" => "Backquote",
        "OpenBracket" => "LeftBracket",
        "CloseBracket" => "RightBracket",
        "Space" | "Tab" | "Enter" | "Backspace" | "Insert" | "Delete" | "Home" | "End" | "PageUp" | "PageDown" | "Minus"
        | "Equals" | "Comma" | "Period" | "Slash" | "Backslash" | "Semicolon" | "Quote" => &name,
        n if n.len() == 1 && n.as_bytes()[0].is_ascii_uppercase() => n,
        n if n.strip_prefix('F').and_then(|n| n.parse::<u8>().ok()).is_some_and(|n| (1..=12).contains(&n)) => n,
        n => return n.strip_prefix("Num").filter(|n| n.len() == 1).map(|n| format!("Digit{n}")),
    };
    Some(other.to_owned())
}

/// As people say it: "LeftShift" is "Left Shift" and "Digit1" is "1".
fn shown(input: &str) -> String {
    let input = input.strip_prefix("Digit").unwrap_or(input);
    let mut text = String::new();
    for c in input.chars() {
        if c.is_ascii_uppercase() && text.ends_with(|c: char| c.is_ascii_lowercase()) {
            text.push(' ');
        }
        text.push(c);
    }
    text
}

fn binding_id(binding: &Binding) -> (bool, String) {
    match binding {
        Binding::Use(id) => (false, id.clone()),
        Binding::Toggle(module) => (true, module.clone()),
    }
}

/// Bindings that share their button with something else that is on now, each with the other's name.
fn shared(app: &App) -> BTreeMap<(bool, String), String> {
    let s = &app.settings;
    let own = if app.state.vr { &s.hands } else { &s.keys };
    let on = |module: &str| s.modules.contains_key(module);
    let uses = app.state.binds.iter().filter(|b| on(&b.module)).filter_map(|b| {
        let Bind { id, module, name, key, hand } = b;
        let input = if app.state.vr { hand } else { key }.as_ref()?;
        Some(((false, id.clone()), module.clone(), name.clone(), own.get(id).unwrap_or(input).clone()))
    });
    let toggles = s.toggles.iter().map(|(id, toggle)| {
        let name = app.state.modules.iter().find(|m| m.id == *id).map_or(id, |m| &m.name);
        let input = if app.state.vr { &toggle.hand } else { &toggle.key };
        ((true, id.clone()), String::new(), format!("{name} on/off"), input.clone())
    });
    clashes(uses.chain(toggles).collect())
}

/// Each entry is an id, its module, its name and its button. Two uses of one module get along.
fn clashes(all: Vec<((bool, String), String, String, String)>) -> BTreeMap<(bool, String), String> {
    let other = |(id, module, _, input): &((bool, String), String, String, String)| {
        let same = |o: &&((bool, String), String, String, String)| {
            o.0 != *id && o.3 == *input && !input.is_empty() && (module.is_empty() || o.1 != *module)
        };
        all.iter().find(same).map(|o| (id.clone(), o.2.clone()))
    };
    all.iter().filter_map(other).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_have_the_games_names() {
        for (key, name) in [(Key::F, "F"), (Key::Num7, "Digit7"), (Key::ArrowUp, "UpArrow"), (Key::F5, "F5"), (Key::Space, "Space")] {
            assert_eq!(key_name(key).as_deref(), Some(name));
        }
        for key in [Key::Y, Key::F8, Key::Escape, Key::Copy] {
            assert_eq!(key_name(key), None, "{key:?}");
        }
        assert_eq!([shown("LeftShift"), shown("Digit1"), shown("Right mouse"), shown("F5")], ["Left Shift", "1", "Right mouse", "F5"]);
    }

    #[test]
    fn only_different_modules_clash() {
        let entry = |id: &str, module: &str, input: &str| ((module.is_empty(), id.to_owned()), module.to_owned(), id.to_owned(), input.to_owned());
        let found = clashes(vec![
            entry("Dash", "dash", "F"),
            entry("Save", "checkpoint", "R"),
            entry("Return", "checkpoint", "R"),
            entry("Pull", "pull_mod", ""),
            entry("Left platform", "platforms", ""),
            entry("fly", "", "F"),
        ]);
        let names: Vec<_> = found.iter().map(|((_, id), other)| (id.as_str(), other.as_str())).collect();
        assert_eq!(names, [("Dash", "fly"), ("fly", "Dash")]);
    }
}
