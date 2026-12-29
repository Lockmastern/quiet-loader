use super::theme::*;
use super::widgets::{caption, card, divider, empty, footnote, icon, icons, primary_button, row, warning};
use super::{status_text, TEXT_DIM};
use crate::app::{App, Status};
use eframe::egui::{vec2, Align, Color32, Label, Layout, RichText, Sense, Ui};
use injector::Access;

pub fn show(app: &mut App, ui: &mut Ui) {
    let status = app.status();
    let (color, title) = status_text(&status);
    let detail = match status {
        Status::NoGame => "Start Gorilla Tag and it will show up here.",
        Status::Looking => "Looking for a menu that is already loaded.",
        Status::Ready => "Gorilla Tag is running.",
        Status::Injecting => "This takes a moment.",
        Status::WaitingForAgent => "Loaded. Waiting for the game to answer.",
        Status::Connected => "The menu is loaded in Gorilla Tag.",
    };
    let mut inject = false;
    card(ui, |ui| {
        ui.add_space(12.0);
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 48.0), Layout::right_to_left(Align::Center), |ui| {
            if status != Status::Connected {
                inject = primary_button(ui, status == Status::Ready, "Inject").clicked();
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let (rect, _) = ui.allocate_exact_size(vec2(46.0, 46.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 23.0, color.gamma_multiply(0.18));
                let symbol = if status == Status::Connected { icons::CHECK } else { icons::GAME };
                ui.put(rect, icon(symbol, 21.0, if status == Status::NoGame { Color32::LIGHT_GRAY } else { color }));
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add_space(3.0);
                    ui.label(RichText::new(title).font(semibold(17.0)));
                    ui.add(Label::new(RichText::new(detail).color(TEXT_DIM)).wrap());
                });
            });
        });
        ui.add_space(12.0);
    });
    ui.add_space(12.0);

    caption(ui, "Mono processes");
    match &app.scan {
        Err(e) => warning(ui, format!("Could not list processes: {e}")),
        Ok(scan) => {
            card(ui, |ui| {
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
                        (WARN, "Access denied")
                    } else if app.game_pid() == Some(p.pid) {
                        status_text(&status)
                    } else if p.is_game() {
                        (TEXT_DIM, "Another copy is in use")
                    } else {
                        (TEXT_DIM, "Not supported")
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
    if inject {
        app.start_injection();
    }
    footnote(ui, "Only your own game is changed. Mods can still be against the game's rules and may put your account at risk.");
}
