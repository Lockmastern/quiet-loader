//! The Friends page of the Info tab: people the user added, and what was seen while in a room with them.
use super::session::played;
use super::theme::*;
use super::widgets::{self, button, caption, card, delete_button, divider, empty, field_edge, footnote, primary_button, row, toggle, warning};
use crate::app::{App, Status};
use crate::friends::{self, Found};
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
    add(app, ui);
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

/// Codes and invites to send and to enter, and the file with IDs.
fn add(app: &mut App, ui: &mut Ui) {
    caption(ui, "Add and invite");
    let (code, invite) = (app.friend_code(false), app.friend_code(true));
    let (mut copy, mut read, mut join, mut new) = (None, false, None, None);
    card(ui, |ui| {
        let about = if code.is_some() { "Send it to a friend. An invite also has the room you are in" } else { "Go into a room once, so the menu learns your ID" };
        row(ui, "Your friend code", about, |ui| {
            if button(ui, invite.is_some(), "Copy invite").clicked() {
                copy = invite.clone().map(|c| (c, "Invite copied"));
            }
            if button(ui, code.is_some(), "Copy code").clicked() {
                copy = code.clone().map(|c| (c, "Friend code copied"));
            }
        });
        divider(ui);
        row(ui, "Code from a friend", "A friend code or an invite", |ui| field(ui, &mut app.code_input, "Paste it here", 230.0, 300));
        if !app.code_input.trim().is_empty() {
            match friends::read(&app.code_input) {
                Err(e) => warning(ui, e),
                Ok(found) if app.is_me(&found.id) => warning(ui, "This is your own code"),
                Ok(found) => (join, new) = entered(app, ui, found),
            }
        }
        divider(ui);
        row(ui, "From your ID file", "Pick friends from player-ids.txt in Documents", |ui| read = button(ui, true, "Choose").clicked());
        import(app, ui);
    });
    footnote(ui, "Whoever has your code can recognize you in a room, also under another name. Only join rooms from people you know.");
    if let Some((text, done)) = copy {
        ui.ctx().copy_text(text);
        app.notify(false, done);
    }
    if read {
        app.read_ids();
    }
    if let Some(found) = new {
        app.players.befriend(&found.id, &found.name);
        app.notify(false, format!("{} is a friend now", shown(&found)));
        if found.room.is_none() {
            app.code_input.clear();
        }
    }
    if let Some(room) = join {
        app.code_input.clear();
        app.join_room(room);
    }
}

/// Who a code is from, before anything happens. Returns the room to join and the friend to add.
fn entered(app: &App, ui: &mut Ui, found: Found) -> (Option<String>, Option<Found>) {
    let (mut join, mut new) = (false, false);
    let friend = app.players.notes.get(&found.id).is_some_and(|n| n.friend);
    let about = found.room.as_ref().map(|room| format!(", invites you to {room}")).unwrap_or_default();
    row(ui, shown(&found), &format!("ID {}{about}", found.id), |ui| {
        if found.room.is_some() {
            join = primary_button(ui, app.status() == Status::Connected && app.joining().is_none(), "Join").clicked();
        }
        new = button(ui, !friend, if friend { "Friend" } else { "Add friend" }).clicked();
    });
    (found.room.clone().filter(|_| join), new.then_some(found))
}

fn shown(found: &Found) -> &str {
    if found.name.is_empty() { "No name" } else { &found.name }
}

/// The players from the file, once it was read.
fn import(app: &mut App, ui: &mut Ui) {
    if app.import.is_empty() {
        return;
    }
    for (found, on) in &mut app.import {
        divider(ui);
        ui.push_id(&found.id, |ui| row(ui, shown(found), &format!("ID {}", found.id), |ui| toggle(ui, on, shown(found))));
    }
    divider(ui);
    let picked = app.import.iter().filter(|(_, on)| *on).count();
    let (mut add, mut cancel) = (false, false);
    row(ui, &format!("{picked} picked"), "", |ui| {
        cancel = button(ui, true, "Cancel").clicked();
        add = primary_button(ui, picked > 0, "Add friends").clicked();
    });
    if add {
        for (found, _) in app.import.iter().filter(|(_, on)| *on) {
            app.players.befriend(&found.id, &found.name);
        }
    }
    if add || cancel {
        app.import.clear();
    }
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
