//! The Mods tab: every module in one place, with a search box, favorites and what is on.
use super::modules::lines;
use super::theme::*;
use super::widgets::{button, caption, card, empty, field_edge, pages};
use crate::app::App;
use egui::{vec2, Margin, RichText, TextEdit, Ui};
use protocol::{Category, Module};

const FAVORITES: usize = 1;
const ENABLED: usize = 2;

pub fn show(app: &mut App, ui: &mut Ui) {
    pages(ui, &["All", "Favorites", "Enabled"], &mut app.mods_page);
    let page = app.mods_page;
    ui.horizontal(|ui| {
        let hint = RichText::new("Search").color(look().text_dim);
        let edit = TextEdit::singleline(&mut app.search).hint_text(hint).char_limit(40);
        let edit = ui.add(edit.margin(Margin::symmetric(10, 6)).min_size(vec2(0.0, 30.0)).desired_width(240.0));
        field_edge(ui, &edit);
        if !app.search.is_empty() && button(ui, true, "Clear").clicked() {
            app.search.clear();
        }
        if page == ENABLED && button(ui, !app.settings.modules.is_empty(), "Turn all off").clicked() {
            app.modules_off();
        }
    });
    ui.add_space(8.0);

    let s = &app.settings;
    let chosen = |m: &&Module| match page {
        FAVORITES => s.favorites.contains(&m.id),
        ENABLED => s.modules.contains_key(&m.id),
        _ => true,
    };
    let found: Vec<Module> = app.state.modules.iter().filter(chosen).filter(|m| matches(m, &app.search)).cloned().collect();
    if found.is_empty() {
        let text = match page {
            _ if !app.search.trim().is_empty() => "Nothing found.",
            FAVORITES => "No favorites yet. Click the star beside a module.",
            ENABLED => "Every module is off.",
            _ => "Nothing here yet.",
        };
        card(ui, |ui| empty(ui, text));
        return;
    }
    for category in CATEGORIES {
        let here: Vec<Module> = found.iter().filter(|m| m.category == category).cloned().map(told).collect();
        if !here.is_empty() {
            caption(ui, tab(category));
            card(ui, |ui| lines(app, ui, &here));
            ui.add_space(12.0);
        }
    }
}

/// The favorites as a card of their own, for the Dashboard.
pub fn favorites(app: &mut App, ui: &mut Ui) {
    let chosen = |m: &&Module| app.settings.favorites.contains(&m.id);
    let found: Vec<Module> = app.state.modules.iter().filter(chosen).cloned().map(told).collect();
    if !found.is_empty() {
        caption(ui, "Favorites");
        card(ui, |ui| lines(app, ui, &found));
        ui.add_space(12.0);
    }
}

/// Pages elsewhere say above the card that a module waits. Here it stands in its own line.
fn told(mut module: Module) -> Module {
    if module.paused {
        module.about = format!("Paused in this room. {}", module.about);
    }
    module
}

/// In the order of the tabs.
const CATEGORIES: [Category; 8] = [
    Category::General,
    Category::Room,
    Category::Movement,
    Category::Visual,
    Category::Advantage,
    Category::Fun,
    Category::Stealth,
    Category::Misc,
];

fn tab(category: Category) -> &'static str {
    match category {
        Category::General => "Dashboard",
        Category::Room => "Room",
        Category::Movement => "Movement",
        Category::Visual => "Visual",
        Category::Advantage => "Advantage",
        Category::Fun => "Fun",
        Category::Stealth => "Stealth",
        Category::Misc => "Misc",
    }
}

/// Every word has to be somewhere in the module's texts, in any order.
fn matches(module: &Module, search: &str) -> bool {
    let texts = [&module.name, &module.about, &module.group, &module.choices.join(" "), tab(module.category)];
    let text = texts.join(" ").to_lowercase();
    search.to_lowercase().split_whitespace().all(|word| text.contains(word))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_words_in_any_order() {
        let choices = vec!["Box".into(), "Chams".into()];
        let (name, group, about) = ("ESP".into(), "Players".into(), "See everyone through walls".into());
        let esp = Module { name, group, about, choices, category: Category::Visual, ..Default::default() };
        for found in ["", "  ", "esp", "WALLS see", "chams", "visual esp", "play"] {
            assert!(matches(&esp, found), "{found}");
        }
        assert!(!matches(&esp, "esp fly"));
    }

    #[test]
    fn every_category_is_listed_once() {
        let names: std::collections::BTreeSet<_> = CATEGORIES.map(tab).into();
        assert_eq!(names.len(), 8);
    }
}
