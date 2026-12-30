//! The modules the agent offers. Names, texts, ranges and categories come from the agent.
use super::section;
use super::visuals::{optional_slider, pick};
use super::widgets::{divider, empty, footnote, list, row, star, toggle, warning};
use crate::app::App;
use egui::Ui;
use protocol::{Category, Command, Module, NoticeKind};

const PERFORMANCE: &str = "Performance";
const RESTRICTED: &str = "Using these in public rooms can put your account at risk.";

/// A tab with nothing but modules.
pub fn page(app: &mut App, ui: &mut Ui, category: Category) {
    if app.state.modules.iter().any(|m| m.category == category) {
        groups(app, ui, category);
    } else {
        list(ui, |ui| empty(ui, "Nothing here yet."));
    }
}

/// The modules of one category, with a card for each group.
pub fn groups(app: &mut App, ui: &mut Ui, category: Category) {
    let modules: Vec<Module> = app.state.modules.iter().filter(|m| m.category == category).cloned().collect();
    for group in modules.chunk_by(|a, b| a.group == b.group).filter(|g| g[0].group != PERFORMANCE) {
        if group.iter().any(|m| m.paused) {
            warning(ui, "Paused: this is a normal public room.");
        }
        section(app, ui, "modules", &group[0].group, |app, ui| lines(app, ui, group));
        if category == Category::Visual && group.iter().any(|m| m.restricted) {
            footnote(ui, RESTRICTED);
        }
        ui.add_space(12.0);
    }
    if category != Category::Visual && modules.iter().any(|m| m.restricted) {
        footnote(ui, RESTRICTED);
    }
}

/// The modules that belong in the Dashboard's own Performance card, below its other rows.
pub fn performance(app: &mut App, ui: &mut Ui) {
    let modules: Vec<Module> = app.state.modules.iter().filter(|m| m.group == PERFORMANCE).cloned().collect();
    if !modules.is_empty() {
        divider(ui);
        lines(app, ui, &modules);
    }
}

/// A row for each module, with a star that makes it a favorite.
pub fn lines(app: &mut App, ui: &mut Ui, modules: &[Module]) {
    for (i, module) in modules.iter().enumerate() {
        if i > 0 {
            divider(ui);
        }
        let saved = app.settings.modules.get(&module.id).copied();
        let edit = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if star(ui, app.settings.favorites.contains(&module.id)) && !app.settings.favorites.remove(&module.id) {
                app.settings.favorites.insert(module.id.clone());
            }
            ui.vertical(|ui| line(ui, module, saved)).inner
        });
        let Some((value, finished)) = edit.inner else { continue };
        if value.is_some() != saved.is_some() {
            let (kind, state) = if value.is_some() { (NoticeKind::On, "on") } else { (NoticeKind::Off, "off") };
            app.toast(kind, &format!("{}: {state}", module.name));
        }
        match value {
            Some(value) => app.settings.modules.insert(module.id.clone(), value),
            None => app.settings.modules.remove(&module.id),
        };
        if finished {
            app.send(module.name.clone(), Command::SetModule { module: module.id.clone(), value });
        }
    }
}

/// Returns the new value after an edit, and whether the edit is finished.
fn line(ui: &mut Ui, module: &Module, saved: Option<f32>) -> Option<(Option<f32>, bool)> {
    if let Some(reason) = &module.unavailable {
        row(ui, &module.name, "Not available in this game version", |ui| ui.weak("Off").on_hover_text(reason));
        return None;
    }
    let mut on = saved.is_some();
    let mut value = saved.unwrap_or(module.default);
    let finished = if !module.choices.is_empty() {
        row(ui, &module.name, &module.about, |ui| {
            let toggled = toggle(ui, &mut on, &module.name).changed();
            let choices = module.choices.iter().enumerate().map(|(i, name)| (i as f32, name.clone()));
            let picked = ui.add_enabled_ui(on, |ui| pick(ui, &module.id, value, choices.collect())).inner;
            value = picked.unwrap_or(value);
            (toggled || picked.is_some()).then_some(true)
        })?
    } else if module.max > module.min {
        let range = module.min..=module.max;
        optional_slider(ui, &module.name, &module.about, &mut on, &mut value, range, module.step, &module.suffix)?
    } else {
        row(ui, &module.name, &module.about, |ui| toggle(ui, &mut on, &module.name).changed().then_some(true))?
    };
    Some((on.then_some(value), finished))
}

#[cfg(test)]
mod tests {
    use super::super::widgets::tests::{frame, press};
    use super::*;
    use egui::{pos2, Context, Event};

    /// Clicks at several places along the row and returns every edit.
    fn click_along(module: &Module, saved: Option<f32>) -> Vec<(Option<f32>, bool)> {
        let mut edits = Vec::new();
        for x in (4..600).step_by(8) {
            let (ctx, at) = (Context::default(), pos2(x as f32, 18.0));
            for events in [vec![], vec![Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)]] {
                edits.extend(frame(&ctx, events, |ui| line(ui, module, saved)));
            }
        }
        edits
    }

    #[test]
    fn switches_and_sliders_report_edits() {
        let mut module = Module { name: "A".into(), default: 1.0, step: 1.0, ..Default::default() };
        let edits = click_along(&module, None);
        assert!(!edits.is_empty() && edits.iter().all(|e| *e == (Some(1.0), true)));
        assert!(click_along(&module, Some(1.0)).iter().all(|e| *e == (None, true)));

        module.max = 100.0;
        module.default = 50.0;
        // The slider does nothing until the module is on.
        assert!(click_along(&module, None).iter().all(|e| *e == (Some(50.0), true)));
        let edits = click_along(&module, Some(50.0));
        assert!(edits.contains(&(None, true)));
        assert!(edits.iter().any(|(value, _)| value.is_some_and(|v| v > 80.0)));

        // A list, which opens on a click and sends only what is picked in it.
        module.choices = vec!["Box".into(), "Chams".into()];
        module.default = 0.0;
        assert!(click_along(&module, None).iter().all(|e| *e == (Some(0.0), true)));
        assert!(click_along(&module, Some(1.0)).iter().all(|e| *e == (None, true)));
        let ctx = Context::default();
        let mut picked = Vec::new();
        let mut click = |at| {
            for events in [vec![], vec![Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)]] {
                picked.extend(frame(&ctx, events, |ui| line(ui, &module, Some(1.0))));
            }
        };
        let open = (300..600).step_by(8).map(|x| pos2(x as f32, 18.0));
        let entry = (30..90).step_by(6).map(|y| pos2(500.0, y as f32));
        open.chain(entry).for_each(&mut click);
        assert!(picked.contains(&(Some(0.0), true)), "{picked:?}");

        module.unavailable = Some("missing".into());
        assert!(click_along(&module, Some(50.0)).is_empty());
    }
}
