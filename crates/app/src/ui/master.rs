//! The Master tab: what the room's master can change for everyone, through the game's own host
//! controls. Only in private rooms where you are the master. Everything goes back on unload.
use super::visuals::{choice, finished, number_repeats};
use super::widgets::{button, caption, card, chip, divider, empty, footnote, primary_button, row, segmented, slider, warning};
use crate::app::App;
use egui::Ui;
use protocol::{Command, Weather};

pub fn show(app: &mut App, ui: &mut Ui) {
    let blocked = app.state.master.blocked.clone();
    if let Some(reason) = &blocked {
        warning(ui, reason);
    }
    let enabled = blocked.is_none();
    tagging(app, ui, enabled);
    ui.add_space(12.0);
    rules(app, ui, enabled);
    ui.add_space(12.0);
    sky(app, ui, enabled);
    footnote(ui, "These use the game's own host controls. Tags and rounds reach everyone; time and weather need the game's subscription to reach others.");
}

fn tagging(app: &mut App, ui: &mut Ui, enabled: bool) {
    let m = app.state.master.clone();
    let mut action: Option<(&'static str, Command)> = None;

    caption(ui, "Round");
    card(ui, |ui| {
        ui.add_enabled_ui(enabled && m.tag_game, |ui| {
            row(ui, "New round", "Start a fresh round for everyone", |ui| {
                if primary_button(ui, enabled && m.tag_game, "Start").clicked() {
                    action = Some(("New round", Command::MasterRound));
                }
            });
            divider(ui);
            row(ui, "Tag everyone", "Infection only, in a private room", |ui| {
                if button(ui, enabled && m.tag_game && !m.small, "Tag all").clicked() {
                    action = Some(("Tag everyone", Command::MasterTagAll));
                }
            });
            divider(ui);
            row(ui, "Freeze everyone", "A brief freeze, like being tagged", |ui| {
                if button(ui, enabled && m.freeze_ready, "Freeze").clicked() {
                    action = Some(("Freeze everyone", Command::MasterFreeze));
                }
            });
        });
    });

    ui.add_space(12.0);
    caption(ui, "Players");
    if !app.state.in_room {
        card(ui, |ui| empty(ui, "You are not in a room."));
    } else {
        let players: Vec<(i32, String, bool)> =
            app.state.players.iter().map(|p| (p.actor, app.shown(&p.name).into_owned(), p.local)).collect();
        card(ui, |ui| {
            for (i, (actor, name, local)) in players.iter().enumerate() {
                if i > 0 {
                    divider(ui);
                }
                let actor = *actor;
                row(ui, name, "", |ui| {
                    if *local {
                        chip(ui, "You");
                    }
                    ui.add_enabled_ui(enabled && m.tag_game, |ui| {
                        if m.small {
                            let is_it = m.it == Some(actor);
                            if button(ui, enabled && m.tag_game && !is_it, "Make it").clicked() {
                                action = Some(("Make it", Command::MasterTag { actor, kind: "it".into() }));
                            }
                            if is_it {
                                chip(ui, "It");
                            }
                        } else {
                            let infected = m.infected.contains(&actor);
                            let (label, kind) = if infected { ("Cure", "cure") } else { ("Infect", "infect") };
                            if button(ui, enabled && m.tag_game, label).clicked() {
                                action = Some((label, Command::MasterTag { actor, kind: kind.into() }));
                            }
                            if infected {
                                chip(ui, "Infected");
                            }
                        }
                    });
                });
            }
        });
    }

    if let Some((label, command)) = action {
        app.send(label, command);
    }
}

fn rules(app: &mut App, ui: &mut Ui, enabled: bool) {
    let m = app.state.master.clone();
    let mut send: Option<Command> = None;
    caption(ui, "Rules");
    card(ui, |ui| {
        ui.add_enabled_ui(enabled, |ui| {
            let mut players = app.settings.master_players as f32;
            let r = row(ui, "Players for infection", "", |ui| slider(ui, &mut players, 2.0..=20.0, 1.0, ""));
            if finished(&r) {
                app.settings.master_players = players.round() as i32;
                send = Some(rule(&app.settings));
            }
            divider(ui);
            let mut cooldown = app.settings.master_cooldown;
            let r = row(ui, "Time between tags", "", |ui| slider(ui, &mut cooldown, 0.5..=30.0, 0.5, " s"));
            if finished(&r) {
                app.settings.master_cooldown = cooldown;
                send = Some(rule(&app.settings));
            }
        });
    });
    footnote(ui, format!("The room now uses {} players and {:.1} s between tags.", m.players_needed, m.cooldown));
    if let Some(command) = send {
        app.send("Rules", command);
    }
}

fn rule(settings: &crate::settings::Settings) -> Command {
    Command::MasterRules { players: settings.master_players, cooldown: settings.master_cooldown }
}

fn sky(app: &mut App, ui: &mut Ui, enabled: bool) {
    let subscribed = app.state.master.subscribed;
    let mut send: Option<Command> = None;
    caption(ui, "Time and weather");
    card(ui, |ui| {
        ui.add_enabled_ui(enabled, |ui| {
            let slots = number_repeats(&app.state.time_slots);
            if let Some(value) = choice(ui, "Time of day", app.settings.master_time, &slots) {
                app.settings.master_time = value;
                send = Some(Command::MasterTime { value });
            }
            divider(ui);
            let kinds = [(Weather::Default, "Game default"), (Weather::Clear, "Clear"), (Weather::Rain, "Rain or snow")];
            if let Some(value) = row(ui, "Weather", "", |ui| segmented(ui, app.settings.master_weather, &kinds)) {
                app.settings.master_weather = value;
                send = Some(Command::MasterWeather { value });
            }
        });
    });
    footnote(
        ui,
        if subscribed {
            "This changes the sky for everyone in the room."
        } else {
            "You don't have the game's subscription, so this changes the sky only for you; everyone else keeps their own."
        },
    );
    if let Some(command) = send {
        app.send("Sky", command);
    }
}
