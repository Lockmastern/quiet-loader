//! Loading and unloading at the top, then the Mono processes and what happened so far.
use super::status_text;
use super::theme::*;
use super::widgets::{button, caption, card, divider, empty, footnote, icon, icons, list, primary_button, row, toggle, warning};
use crate::app::{App, Status};
use egui::{vec2, Align, Label, Layout, RichText, Sense, Ui};
use injector::Access;

pub fn show(app: &mut App, ui: &mut Ui) {
    game(app, ui);
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        caption(ui, "Activity");
        if button(ui, true, "Copy").clicked() {
            let text: String = app.log.iter().map(|l| format!("{:8.1}  {}\n", l.at.as_secs_f32(), app.shown(&l.text))).collect();
            ui.ctx().copy_text(text);
        }
    });
    list(ui, |ui| {
        if app.log.is_empty() {
            empty(ui, "Nothing yet.");
            return;
        }
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing.y = 5.0;
        for line in app.log.iter().rev() {
            ui.horizontal_top(|ui| {
                ui.label(RichText::new(format!("{:7.1}", line.at.as_secs_f32())).monospace().color(look().text_dim));
                let text = RichText::new(app.shown(&line.text)).color(if line.error { look().error } else { look().text });
                ui.add(Label::new(text).wrap());
            });
        }
        ui.add_space(8.0);
    });
}

fn game(app: &mut App, ui: &mut Ui) {
    let status = app.status();
    let (color, title) = status_text(&status);
    let version = app.hello.as_ref().map(|h| format!("Game {}, Unity {}", h.game_version, h.unity_version));
    let detail = match status {
        Status::NoGame => "Start Gorilla Tag and it will show up here.",
        Status::Looking => "Looking for a menu that is already loaded.",
        Status::Ready => "Gorilla Tag is running.",
        Status::Injecting => "This takes a moment.",
        Status::WaitingForAgent => "Loaded. Waiting for the game to answer.",
        Status::Connected => version.as_deref().unwrap_or("The menu is loaded in Gorilla Tag."),
    };
    let (mut load, mut unload) = (false, false);
    card(ui, |ui| {
        ui.add_space(12.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 48.0), Layout::right_to_left(Align::Center), |ui| {
            if status == Status::Connected {
                unload = button(ui, true, "Unload").on_hover_text("Puts back every setting this menu changed").clicked();
            } else {
                load = primary_button(ui, status == Status::Ready, "Load").clicked();
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 23.0, color.gamma_multiply(0.18));
                let symbol = if status == Status::Connected { icons::CHECK } else { icons::GAME };
                ui.put(rect, icon(symbol, 21.0, if status == Status::NoGame { look().text_dim } else { color }));
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(3.0);
                    ui.label(RichText::new(title).font(semibold(17.0)));
                    ui.add(Label::new(RichText::new(detail).color(look().text_dim)).wrap());
                });
            });
        });
        ui.add_space(12.0);
        divider(ui);
        row(ui, "Load automatically", "As soon as Gorilla Tag is found", |ui| {
            toggle(ui, &mut app.settings.auto_load, "Load automatically")
        });
    });
    ui.add_space(12.0);

    caption(ui, "Mono processes");
    match &app.scan {
        Err(e) => warning(ui, format!("Could not list processes: {e}")),
        Ok(scan) => {
            list(ui, |ui| {
                if scan.mono.is_empty() {
                    empty(ui, "None running.");
                }
                for (i, p) in scan.mono.iter().enumerate() {
                    if i > 0 {
                        divider(ui);
                    }
                    let denied = p.access == Access::Denied;
                    let kind = if denied {
                        "Type unknown"
                    } else if p.is_64bit {
                        "64-bit"
                    } else {
                        "32-bit"
                    };
                    let (color, text) = if denied {
                        (look().warn, "Access denied")
                    } else if app.game_pid() == Some(p.pid) {
                        status_text(&status)
                    } else if p.is_game() {
                        (look().text_dim, "Another copy is in use")
                    } else {
                        (look().text_dim, "Not supported")
                    };
                    row(ui, &p.name, &format!("PID {}, {kind}", p.pid), |ui| ui.colored_label(color, text));
                }
            });
            if scan.mono.iter().any(|p| p.is_game() && p.access == Access::Denied) {
                warning(ui, "The game is running as administrator. Run Quiet Loader the same way, or start the game normally.");
            }
            if scan.denied > 0 {
                footnote(ui, format!("{} protected processes could not be checked.", scan.denied));
            }
        }
    }
    if load {
        app.start_injection();
    }
    if unload {
        app.unload();
    }
    footnote(ui, "Only your own game is changed. Mods can still be against the game's rules and may put your account at risk.");
}
