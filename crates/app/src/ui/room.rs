//! Joining and leaving at the top, then the leaderboard.
use super::{friends, modules, player, section};
use super::theme::*;
use super::widgets::{button, button_edge, caption, card, chip, delete_button, field_edge, list, divider, empty, footnote, primary_button, row, stats, warning};
use crate::app::{App, REPORT};
use crate::players;
use egui::{self, text::LayoutJob, vec2, Align, Button, FontId, Label, Layout, Margin, RichText, TextEdit, TextFormat, Ui};
use protocol::{normalize_room_code, Category, Command, Player, ReportReason};

/// The Report button and the gap beside it.
const REPORT_WIDTH: f32 = 70.0;

const REASONS: [(ReportReason, &str); 3] = [
    (ReportReason::HateSpeech, "Hate speech"),
    (ReportReason::Cheating, "Cheating"),
    (ReportReason::Toxicity, "Toxicity"),
];

pub fn show(app: &mut App, ui: &mut Ui) {
    join_or_leave(app, ui);
    ui.add_space(12.0);
    leaderboard(app, ui);
    ui.add_space(12.0);
    modules::groups(app, ui, Category::Room);
    ui.add_space(12.0);
    last_rooms(app, ui);
}

fn last_rooms(app: &mut App, ui: &mut Ui) {
    caption(ui, "Last rooms");
    if app.settings.streamer {
        return card(ui, |ui| empty(ui, "Hidden in streamer mode."));
    }
    let now = players::now();
    let (mut join, mut clear) = (None, false);
    card(ui, |ui| {
        if app.players.rooms.is_empty() {
            return empty(ui, "None yet.");
        }
        for room in &app.players.rooms {
            let here = app.state.in_room && app.state.room == room.code;
            let kind = if room.private { "private" } else { "public" };
            let mode = if room.mode.is_empty() { String::new() } else { format!("{}, ", room.mode) };
            let title = format!("{} ({mode}{kind})", room.code);
            let when = if here { "now".into() } else { players::ago(room.at, now) };
            let detail = if room.names.is_empty() { when } else { format!("{when}, with {}", room.names.join(", ")) };
            row(ui, &title, &detail, |ui| {
                if button(ui, !here && app.state.room != room.code, "Rejoin").clicked() {
                    join = Some(room.code.clone());
                }
            });
            divider(ui);
        }
        row(ui, "Forget these rooms", "", |ui| clear = delete_button(ui, "rooms"));
    });
    footnote(ui, "The last 20, kept on your computer only.");
    if let Some(code) = join {
        app.join_room(code);
    }
    if clear {
        app.players.rooms.clear();
    }
}

fn join_or_leave(app: &mut App, ui: &mut Ui) {
    let code = normalize_room_code(&app.room_input);
    section(app, ui, "room", "Join or leave", |app, ui| {
        row(ui, "Room code", "", |ui| {
            if app.state.in_room && button(ui, true, "Leave").clicked() {
                app.send("Leave room", Command::LeaveRoom);
            }
            let join = primary_button(ui, code.is_ok(), "Join").clicked();
            let new = code.as_ref().is_ok_and(|c| !app.settings.rooms.contains(c));
            if button(ui, new, "Save").clicked() {
                app.settings.rooms.extend(code.clone().ok());
            }
            let edit = ui.add(
                TextEdit::singleline(&mut app.room_input)
                    .hint_text(RichText::new("Code").color(look().text_dim))
                    .password(app.settings.streamer)
                    .margin(Margin::symmetric(10, 6))
                    .min_size(vec2(0.0, 30.0))
                    .desired_width(130.0),
            );
            field_edge(ui, &edit);
            let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if let (true, Ok(code)) = (join || enter, &code) {
                app.join_room(code.clone());
            }
        });
        if !app.settings.rooms.is_empty() {
            divider(ui);
            saved_rooms(app, ui);
        }
    });
    if let (Err(e), false) = (&code, app.room_input.is_empty()) {
        warning(ui, *e);
    }
    if let Some(code) = app.joining() {
        ui.label(format!("Joining {}...", app.shown(code)));
    }
}

fn saved_rooms(app: &mut App, ui: &mut Ui) {
    let (mut join, mut remove) = (None, None);
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(2.0, 6.0);
        for (i, code) in app.settings.rooms.iter().enumerate() {
            let name = if app.settings.streamer { format!("Room {}", i + 1) } else { code.clone() };
            if button(ui, true, &name).on_hover_text("Join this room").clicked() {
                join = Some(code.clone());
            }
            if button(ui, true, "×").on_hover_text(format!("Remove {name}")).clicked() {
                remove = Some(i);
            }
            ui.add_space(8.0);
        }
    });
    ui.add_space(8.0);
    if let Some(code) = join {
        app.join_room(code);
    }
    if let Some(i) = remove {
        app.settings.rooms.remove(i);
    }
}

fn leaderboard(app: &mut App, ui: &mut Ui) {
    caption(ui, "Leaderboard");
    if !app.state.in_room {
        card(ui, |ui| empty(ui, "You are not in a room."));
        return;
    }
    let s = &app.state;
    let code = if s.private { "Code (private)" } else { "Code (public)" };
    let figures = [
        ("Your ping", s.ping.map_or("-".into(), |p| format!("{p} ms"))),
        ("Players", s.players.len().to_string()),
        (code, app.shown(&s.room).into_owned()),
        ("Game mode", s.mode.clone()),
    ];
    stats(ui, &figures);
    ui.add_space(4.0);

    for (feature, name) in [("comfort", "Mute and volume are"), ("voices", "Voice level, color and platform are"), ("report", "Reporting is")] {
        if let Some(reason) = app.unavailable(feature) {
            warning(ui, format!("{name} not available with this game version: {reason}"));
        }
    }
    let can_mute = app.unavailable("comfort").is_none();
    let can_report = app.unavailable("report").is_none();
    let (mut action, mut star) = (None, None);
    list(ui, |ui| {
        for (i, player) in app.state.players.iter().enumerate() {
            if i > 0 {
                divider(ui);
            }
            let shown = &Player { name: app.name_of(player), ..player.clone() };
            let level = app.voices.get(&player.actor).copied().unwrap_or(0.0);
            ui.push_id(player.actor, |ui| {
                ui.horizontal(|ui| {
                    if friends::star(app, ui, player) {
                        star = Some(player.actor);
                    }
                    action = player_row(ui, shown, level, can_mute, can_report).or(action.take());
                });
            });
        }
    });
    footnote(ui, "The star makes someone a friend. The dark bar is how loud someone is. Click the speaker to mute, drag the bar to set the volume. Both change only what you hear, until you leave the room. Reports go to the game's moderators and cannot be taken back.");

    if let Some(actor) = star {
        app.star(actor);
    }
    let Some((label, command)) = action else { return };
    // Show the change at once instead of waiting for the next report from the game.
    for player in &mut app.state.players {
        match command {
            Command::SetMute { actor, value } if actor == player.actor => player.muted = value,
            Command::SetVolume { actor, value } if actor == player.actor => player.volume = Some(value),
            Command::ReportPlayer { actor, reason } if actor == player.actor => player.reported.push(reason),
            _ => {}
        }
    }
    app.send(label, command);
}

/// One player. Returns what the user asked for. Your own row has no controls.
fn player_row(ui: &mut Ui, player: &Player, level: f32, can_mute: bool, can_report: bool) -> Option<(&'static str, Command)> {
    let actor = player.actor;
    let mut action = None;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), ROW_HEIGHT), Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(ROW_HEIGHT);
        if !player.local {
            ui.add_enabled_ui(can_report, |ui| {
                let menu = ui.menu_button("Report", |ui| report_menu(ui, player));
                button_edge(ui, &menu.response);
                if let Some(Some(reason)) = menu.inner {
                    action = Some((REPORT, Command::ReportPlayer { actor, reason }));
                }
            });
        } else {
            // Lines your own bar up with the others.
            ui.add_space(REPORT_WIDTH);
        }
        let voice = ui.scope(|ui| player::voice(ui, player, level, can_mute)).inner;
        action = action.take().or(voice);
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            player::monke(ui, player.color);
            player::platform(ui, player.platform, player.platform_guess);
            let labels = [(player.host, "Master", 72.0), (player.local, "You", 50.0)];
            let reserved: f32 = labels.iter().filter(|(on, ..)| *on).map(|(.., width)| width).sum();
            let mut name = LayoutJob::default();
            name.append(&player.name, 0.0, TextFormat::simple(FontId::proportional(14.0), look().text));
            name.wrap = egui::text::TextWrapping::truncate_at_width((ui.available_width() - reserved).max(30.0));
            let galley = ui.painter().layout_job(name);
            let cut = galley.elided;
            let label = ui.add(Label::new(galley));
            if cut {
                label.on_hover_text(&player.name);
            }
            for (_, text, _) in labels.into_iter().filter(|(on, ..)| *on) {
                chip(ui, text);
            }
        });
    });
    action
}

/// The reasons, with those already sent greyed out.
fn report_menu(ui: &mut Ui, player: &Player) -> Option<ReportReason> {
    ui.set_min_width(170.0);
    ui.label(RichText::new(format!("Report {} for", player.name)).small().color(look().text_dim));
    let mut picked = None;
    for (reason, name) in REASONS {
        let sent = player.reported.contains(&reason);
        let text = if sent { format!("{name} (sent)") } else { name.to_owned() };
        if ui.add_enabled(!sent, Button::new(text).min_size(vec2(160.0, 28.0))).clicked() {
            picked = Some(reason);
        }
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::super::widgets::tests::{frame, press};
    use super::*;
    use egui::{pos2, Context, Event};

    const MENU: [f32; 10] = [20.0, 32.0, 44.0, 56.0, 68.0, 80.0, 92.0, 104.0, 116.0, 128.0];

    /// Clicks once at each of these heights, all along the control, and collects what it returned.
    fn click_along<T>(heights: &[f32], mut show: impl FnMut(&mut Ui) -> Option<T>) -> Vec<T> {
        let mut results = Vec::new();
        for y in heights {
            for x in (4..600).step_by(16) {
                // A new context each time, so an open menu does not carry over.
                let (ctx, at) = (Context::default(), pos2(x as f32, *y));
                for events in [vec![], vec![Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)]] {
                    results.extend(frame(&ctx, events, &mut show));
                }
            }
        }
        results
    }

    #[test]
    fn only_other_players_have_controls() {
        let mut player = Player { actor: 4, name: "A".into(), volume: Some(0.5), ..Default::default() };
        let actions = click_along(&[ROW_HEIGHT / 2.0], |ui| player_row(ui, &player, 0.5, true, true));
        assert!(actions.contains(&("Mute", Command::SetMute { actor: 4, value: true })));
        assert!(actions.iter().any(|(label, _)| *label == "Volume"));
        // A single click must never send a report.
        assert!(!actions.iter().any(|(label, _)| *label == REPORT));
        assert!(click_along(&[ROW_HEIGHT / 2.0], |ui| player_row(ui, &player, 0.5, false, false)).is_empty());
        player.mic = Some(false);
        assert!(click_along(&[ROW_HEIGHT / 2.0], |ui| player_row(ui, &player, 0.5, true, true)).is_empty());
        player.muted = true; // Can still be undone.
        let actions = click_along(&[ROW_HEIGHT / 2.0], |ui| player_row(ui, &player, 0.5, true, true));
        assert!(actions.iter().all(|a| *a == ("Mute", Command::SetMute { actor: 4, value: false })) && !actions.is_empty());
        player.mic = Some(true);
        player.local = true;
        assert!(click_along(&[ROW_HEIGHT / 2.0], |ui| player_row(ui, &player, 0.5, true, true)).is_empty());
    }

    #[test]
    fn a_sent_reason_cannot_be_picked_again() {
        let mut player = Player { actor: 4, name: "A".into(), ..Default::default() };
        let picked = click_along(&MENU, |ui| report_menu(ui, &player));
        assert!(REASONS.iter().all(|(reason, _)| picked.contains(reason)));
        player.reported = vec![ReportReason::Cheating];
        let picked = click_along(&MENU, |ui| report_menu(ui, &player));
        assert!(!picked.contains(&ReportReason::Cheating) && picked.contains(&ReportReason::Toxicity));
    }

    #[test]
    fn report_takes_a_menu_and_a_choice() {
        let player = Player { actor: 4, name: "A".into(), ..Default::default() };
        let mut reasons = Vec::new();
        for y in (30..190).step_by(10) {
            let ctx = Context::default();
            let click = |at| {
                let events =
                    [vec![], vec![Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)], vec![]];
                events.map(|e| frame(&ctx, e, |ui| player_row(ui, &player, 0.5, true, true))).into_iter().flatten()
            };
            assert_eq!(click(pos2(580.0, ROW_HEIGHT / 2.0)).count(), 0);
            let sent: Vec<_> = click(pos2(540.0, y as f32)).collect();
            assert!(sent.len() <= 1);
            for (label, command) in sent {
                let Command::ReportPlayer { actor: 4, reason } = command else { panic!("{label}") };
                reasons.push(reason);
            }
        }
        reasons.dedup();
        assert_eq!(reasons, REASONS.map(|(reason, _)| reason));
    }
}
