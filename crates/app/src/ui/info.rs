//! A passive look at the room: usernames, colours, each player's ID and a mod check. Everything
//! here is read from what the game already shares with every player.
use super::player;
use super::theme::*;
use super::widgets::{button, caption, card, delete_button, divider, empty, field_edge, footnote, list, primary_button, row, stats, toggle};
use crate::app::App;
use egui::{vec2, Align, Layout, Margin, RichText, TextEdit, Ui};
use protocol::Player;

pub fn show(app: &mut App, ui: &mut Ui) {
    room(app, ui);
    ui.add_space(12.0);
    saved(app, ui);
    ui.add_space(12.0);
    checks(app, ui);
}

/// Players with a nickname or a note.
fn saved(app: &mut App, ui: &mut Ui) {
    caption(ui, "Saved players");
    if app.settings.streamer {
        return card(ui, |ui| empty(ui, "Hidden in streamer mode."));
    }
    let here: Vec<_> = app.state.players.iter().filter_map(|p| p.user_id.clone()).collect();
    let mut remove = None;
    card(ui, |ui| {
        if app.players.notes.is_empty() {
            empty(ui, "Nobody yet. Press Save beside a player.");
        }
        for (i, (id, note)) in app.players.notes.iter_mut().enumerate() {
            if i > 0 {
                divider(ui);
            }
            let detail = if here.contains(id) { "In this room" } else { "" };
            row(ui, &note.name, detail, |ui| {
                if delete_button(ui, ("player", id)) {
                    remove = Some(id.clone());
                }
                field(ui, &mut note.text, "Note", 190.0, 200);
                field(ui, &mut note.nickname, "Nickname", 110.0, 30);
            });
        }
    });
    footnote(ui, "You get a notification when one of them is in your room, also under a new name. This stays on your computer.");
    if let Some(id) = remove {
        app.players.notes.remove(&id);
    }
}

fn field(ui: &mut Ui, text: &mut String, hint: &str, width: f32, limit: usize) {
    let edit = TextEdit::singleline(text).hint_text(RichText::new(hint).color(look().text_dim)).char_limit(limit);
    let edit = ui.add(edit.margin(Margin::symmetric(8, 5)).min_size(vec2(0.0, 26.0)).desired_width(width));
    field_edge(ui, &edit);
}

fn checks(app: &mut App, ui: &mut Ui) {
    caption(ui, "Mod check");
    let (mut started, mut edit) = (false, false);
    card(ui, |ui| {
        let s = &mut app.settings;
        let about = "Looks at everyone who joins, and tells you only if it finds a cheat menu";
        let auto = row(ui, "Check on its own", about, |ui| toggle(ui, &mut s.auto_check, "Check on its own"));
        started = auto.changed() && s.auto_check;
        divider(ui);
        let about = "Puts a label on you that anyone in the room can read, such as other checkers";
        row(ui, "Show others that I have a checker", about, |ui| toggle(ui, &mut s.advertise, "Show others that I have a checker"));
        divider(ui);
        let about = match app.own_checks() {
            0 => "Add labels to look for, or ignore some of the built-in ones".to_owned(),
            1 => "1 label of yours".to_owned(),
            n => format!("{n} labels of yours"),
        };
        row(ui, "Your own list", &about, |ui| edit = button(ui, true, "Edit").clicked());
    });
    footnote(ui, "The check reads what the game already shares with everyone. It can miss things and is not proof. Green is a known mod, red a cheat menu.");
    if started {
        app.check_soon(app.state.players.iter().filter(|p| !p.local).map(|p| p.actor).collect());
    }
    if edit {
        app.edit_check_list();
    }
}

fn room(app: &mut App, ui: &mut Ui) {
    caption(ui, "Player info");
    if !app.state.in_room {
        card(ui, |ui| empty(ui, "You are not in a room."));
        return;
    }

    let mut action: Option<Action> = None;
    card(ui, |ui| {
        ui.horizontal(|ui| {
            if primary_button(ui, true, "Get all IDs").on_hover_text("Write every player's ID to Documents").clicked() {
                action = Some(Action::WriteIds);
            }
            if button(ui, true, "Check all").on_hover_text("Run the mod checks on everyone").clicked() {
                action = Some(Action::CheckAll);
            }
            let known = app.state.players.iter().filter(|p| p.user_id.as_deref().is_some_and(|id| !id.is_empty())).count();
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("{known} IDs known")).color(look().text_dim));
            });
        });
    });
    ui.add_space(10.0);

    let figures = [("Players", app.state.players.len().to_string()), ("Mode", app.state.mode.clone())];
    stats(ui, &figures);
    ui.add_space(4.0);

    caption(ui, "Leaderboard");
    list(ui, |ui| {
        for (i, player) in app.state.players.iter().enumerate() {
            if i > 0 {
                divider(ui);
            }
            let shown = Player { name: app.name_of(player), ..player.clone() };
            let saved = app.players.note(player).is_some();
            let revealed = app.revealed.contains(&player.actor) && !app.settings.streamer;
            let findings = app.checks.get(&player.actor);
            if let Some(act) = ui.push_id(player.actor, |ui| player_row(ui, &shown, revealed, saved, findings)).inner {
                action = Some(act);
            }
        }
    });
    footnote(ui, "Get ID shows a player's account ID. Save keeps a player in the list below, with a nickname and a note.");

    match action {
        Some(Action::WriteIds) => app.write_ids(),
        Some(Action::CheckAll) => app.check_all(),
        Some(Action::Check(actor)) => app.check(actor),
        Some(Action::Save(actor)) => {
            if let Some(player) = app.state.players.iter().find(|p| p.actor == actor) {
                app.players.add(player);
            }
        }
        Some(Action::Reveal(actor)) => {
            let id = app.state.players.iter().find(|p| p.actor == actor).and_then(|p| p.user_id.clone());
            ui.ctx().copy_text(id.unwrap_or_default());
            app.revealed.insert(actor);
            app.notify(false, "Player ID copied");
        }
        None => {}
    }
}

enum Action {
    WriteIds,
    CheckAll,
    Check(i32),
    Reveal(i32),
    Save(i32),
}

/// One player: face, name, then its ID and check on the right.
fn player_row(ui: &mut Ui, player: &Player, revealed: bool, saved: bool, findings: Option<&Vec<protocol::Finding>>) -> Option<Action> {
    let actor = player.actor;
    let mut action = None;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), ROW_HEIGHT), Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(ROW_HEIGHT);
        if button(ui, true, "Check").clicked() {
            action = Some(Action::Check(actor));
        }
        let has_id = player.user_id.as_deref().is_some_and(|id| !id.is_empty());
        if !player.local && button(ui, has_id && !saved, if saved { "Saved" } else { "Save" }).clicked() {
            action = Some(Action::Save(actor));
        }
        if revealed {
            let id = player.user_id.as_deref().unwrap_or("unknown");
            let label = ui.add(egui::Label::new(RichText::new(id).monospace().small().color(look().text)).truncate());
            label.on_hover_text(id);
        } else if button(ui, has_id, "Get ID").clicked() {
            action = Some(Action::Reveal(actor));
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            player::monke(ui, player.color);
            player::platform(ui, player.platform, player.platform_guess);
            ui.label(RichText::new(&player.name).color(look().text));
            if player.host {
                super::widgets::chip(ui, "Master");
            }
            if player.local {
                super::widgets::chip(ui, "You");
            }
            if let Some(findings) = findings {
                findings_label(ui, findings);
            }
        });
    });
    action
}

/// The check result: coloured names, or a quiet "nothing found" when there was nothing.
fn findings_label(ui: &mut Ui, findings: &[protocol::Finding]) {
    ui.add_space(6.0);
    if findings.is_empty() {
        ui.label(RichText::new("nothing found").small().color(look().good));
        return;
    }
    for (i, finding) in findings.iter().enumerate() {
        if i > 0 {
            ui.label(RichText::new("·").small().color(look().text_dim));
        }
        let color = if finding.legal { look().good } else { look().error };
        ui.label(RichText::new(&finding.name).small().color(color));
    }
}
