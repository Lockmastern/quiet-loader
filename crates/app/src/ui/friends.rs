//! The Friends page of the Info tab: people the user added, and what was seen while in a room with them.
use super::session::played;
use super::theme::*;
use super::widgets::{self, caption, card, delete_button, divider, empty, field_edge, footnote, row, toggle};
use crate::app::App;
use crate::players::{ago, now, Note};
use egui::{vec2, Margin, RichText, TextEdit, Ui};
use protocol::Player;

/// The star beside a player in a room. Returns whether it was clicked.
pub fn star(app: &App, ui: &mut Ui, player: &Player) -> bool {
    if player.local || player.user_id.as_deref().is_none_or(str::is_empty) {
        ui.add_space(18.0 + ui.spacing().item_spacing.x);
        return false;
    }
    widgets::star(ui, app.players.note(player).is_some_and(|n| n.friend), "friends")
}

pub fn show(app: &mut App, ui: &mut Ui) {
    if app.settings.streamer {
        return card(ui, |ui| empty(ui, "Hidden in streamer mode."));
    }
    let (friends, saved): (Vec<_>, Vec<_>) = app.players.notes.iter().partition(|(_, n)| n.friend);
    let (here, mut away): (Vec<_>, Vec<_>) = friends.into_iter().partition(|(_, n)| n.here);
    away.sort_by_key(|(_, n)| std::cmp::Reverse(n.last_seen));
    let ids = |list: Vec<(&String, &Note)>| list.into_iter().map(|(id, _)| id.clone()).collect::<Vec<_>>();
    let (here, away, saved) = (ids(here), ids(away), ids(saved));

    people(app, ui, "Here now", &here, "No friends in this room.");
    ui.add_space(12.0);
    people(app, ui, "Not here", &away, if here.is_empty() { "No friends yet. Click the star beside a player." } else { "Nobody else." });
    if !saved.is_empty() {
        ui.add_space(12.0);
        people(app, ui, "Saved, not friends", &saved, "");
    }
    footnote(ui, "Only what you saw while you were in the same room. The menu cannot see where friends are otherwise. This stays on your computer.");
    ui.add_space(12.0);
    caption(ui, "Options");
    card(ui, |ui| {
        let about = "For ESP, distance, lines, trails, the radar and names. Taggers stay orange. Only you see it";
        row(ui, "Color in the game", about, |ui| {
            ui.spacing_mut().interact_size.x = 78.0;
            let response = ui.color_edit_button_srgb(&mut app.settings.friend_color);
            field_edge(ui, &response);
            widgets::click_sound(&response);
        });
        divider(ui);
        let about = "The switch beside a friend is for coming in";
        row(ui, "Tell me when friends leave the room", about, |ui| toggle(ui, &mut app.settings.tell_left, "Tell me when friends leave the room"));
    });
}

fn people(app: &mut App, ui: &mut Ui, title: &str, ids: &[String], nobody: &str) {
    caption(ui, title);
    let (now, mut star, mut remove) = (now(), None, None);
    card(ui, |ui| {
        if ids.is_empty() {
            empty(ui, nobody);
        }
        for (i, id) in ids.iter().enumerate() {
            if i > 0 {
                divider(ui);
            }
            let Some(note) = app.players.notes.get_mut(id) else { continue };
            ui.push_id(id, |ui| {
                ui.horizontal(|ui| {
                    if widgets::star(ui, note.friend, "friends") {
                        star = Some(id);
                    }
                    ui.vertical(|ui| {
                        let name = if note.name.is_empty() { "No name yet".to_owned() } else { note.name.clone() };
                        row(ui, &name, &seen(note, now), |ui| {
                            if delete_button(ui, "friend") {
                                remove = Some(id);
                            }
                            if note.friend {
                                toggle(ui, &mut note.alert, "Tell me when they come in").on_hover_text("Tell me when they come in");
                            }
                            field(ui, &mut note.text, "Note", 120.0, 200);
                            field(ui, &mut note.nickname, "Nickname", 90.0, 30);
                        });
                    });
                });
            });
        }
    });
    if let Some(id) = star {
        app.players.star(id, "");
    }
    if let Some(id) = remove {
        app.players.notes.remove(id);
    }
}

fn seen(note: &Note, now: u64) -> String {
    let when = match note.last_seen {
        _ if note.here => String::new(),
        0 => return "Not met yet".into(),
        at => ago(at, now),
    };
    let together = if note.together < 60 { String::new() } else { format!("{} together", played(note.together as f32)) };
    [when, together].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join(", ")
}

fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32, limit: usize) {
    let edit = TextEdit::singleline(text).hint_text(RichText::new(hint).color(look().text_dim)).char_limit(limit);
    let edit = ui.add(edit.margin(Margin::symmetric(8, 5)).min_size(vec2(0.0, 26.0)).desired_width(width));
    field_edge(ui, &edit);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn when_and_how_long() {
        let note = |last_seen, together, here| seen(&Note { last_seen, together, here, ..Default::default() }, 10_000);
        assert_eq!(note(0, 0, false), "Not met yet");
        assert_eq!(note(10_000 - 7200, 3900, false), "2 hours ago, 1 h 5 min together");
        assert_eq!(note(10_000, 120, true), "2 min together");
        assert_eq!(note(10_000, 0, true), "");
    }
}
