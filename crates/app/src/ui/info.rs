//! A passive look at the room: usernames, colours, each player's ID and a mod check. Everything
//! here is read from what the game already shares with every player.
use super::{friends, player};
use super::theme::*;
use super::widgets::{button, caption, card, divider, empty, footnote, list, pages, primary_button, row, stats, toggle};
use crate::app::App;
use egui::{vec2, Align, Layout, RichText, Ui};
use protocol::Player;

pub fn show(app: &mut App, ui: &mut Ui) {
    pages(ui, &["Players", "Friends"], &mut app.info_page);
    if app.info_page == 1 {
        return friends::show(app, ui);
    }
    room(app, ui);
    ui.add_space(12.0);
    checks(app, ui);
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
            let revealed = app.revealed.contains(&player.actor) && !app.settings.streamer;
            let findings = app.checks.get(&player.actor);
            ui.push_id(player.actor, |ui| {
                ui.horizontal(|ui| {
                    if friends::star(app, ui, player) {
                        action = Some(Action::Star(player.actor));
                    }
                    action = player_row(ui, &shown, revealed, findings).or(action.take());
                });
            });
        }
    });
    footnote(ui, "Get ID shows a player's account ID. The star adds a player to your friends.");

    match action {
        Some(Action::WriteIds) => app.write_ids(),
        Some(Action::CheckAll) => app.check_all(),
        Some(Action::Check(actor)) => app.check(actor),
        Some(Action::Star(actor)) => app.star(actor),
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
    Star(i32),
}

/// One player: face, name, then its ID and check on the right.
fn player_row(ui: &mut Ui, player: &Player, revealed: bool, findings: Option<&Vec<protocol::Finding>>) -> Option<Action> {
    let actor = player.actor;
    let mut action = None;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), ROW_HEIGHT), Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(ROW_HEIGHT);
        if button(ui, true, "Check").clicked() {
            action = Some(Action::Check(actor));
        }
        let has_id = player.user_id.as_deref().is_some_and(|id| !id.is_empty());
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
