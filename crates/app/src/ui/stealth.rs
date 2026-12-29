//! Removes what Quiet Loader leaves on this computer.
use super::modules;
use super::widgets::{button, caption, card, divider, footnote, row, toggle};
use crate::app::{App, Removal, Status};
use egui::Ui;
use protocol::Category;

pub fn show(app: &mut App, ui: &mut Ui) {
    let busy = matches!(app.status(), Status::Injecting | Status::WaitingForAgent) || app.leaving();
    caption(ui, "Privacy");
    card(ui, |ui| {
        row(ui, "Panic key", "F8 switches every module off and minimizes this window", |ui| {
            toggle(ui, &mut app.settings.panic_key, "Panic key")
        });
        divider(ui);
        row(ui, "Streamer mode", "Hides player names and room codes in this window", |ui| {
            toggle(ui, &mut app.settings.streamer, "Streamer mode")
        });
    });
    ui.add_space(12.0);
    caption(ui, "Clean up");
    let mut chosen = None;
    card(ui, |ui| {
        let about = "Unloads the menu and deletes all settings, saved rooms and the log";
        if ask(ui, !busy, &mut app.confirm, Removal::Clean, "Clean Traces", about, "Yes, clean") {
            chosen = Some(Removal::Clean);
        }
        divider(ui);
        let about = "Clean Traces, then closes and deletes Quiet Loader itself";
        if ask(ui, !busy, &mut app.confirm, Removal::Destroy, "Self Destruct", about, "Yes, delete everything") {
            chosen = Some(Removal::Destroy);
        }
    });
    match chosen {
        Some(Removal::Clean) => app.clean_traces(),
        Some(Removal::Destroy) => app.self_destruct(),
        None => {}
    }
    footnote(ui, "Only Quiet Loader's own files. Records kept by Windows or the game stay, and so does the source code.");
    ui.add_space(12.0);
    modules::groups(app, ui, Category::Stealth);
}

/// A button that asks before it does anything. Returns true once confirmed.
fn ask(
    ui: &mut Ui,
    enabled: bool,
    confirm: &mut Option<Removal>,
    this: Removal,
    name: &str,
    about: &str,
    yes: &str,
) -> bool {
    row(ui, name, about, |ui| {
        if *confirm != Some(this) {
            if button(ui, enabled, name).clicked() {
                *confirm = Some(this);
            }
            return false;
        }
        // Cancel takes the place of the first button, so a double click is harmless.
        let cancel = button(ui, true, "Cancel").clicked();
        let sure = button(ui, enabled, yes).clicked();
        if cancel || sure {
            *confirm = None;
        }
        sure
    })
}

#[cfg(test)]
mod tests {
    use super::super::widgets::tests::{frame, press};
    use super::*;
    use egui::{pos2, Context, Event};

    #[test]
    fn needs_a_second_click_somewhere_else() {
        let (mut confirmed, mut opened) = (0, 0);
        for first in (4..600).step_by(6) {
            let ctx = Context::default();
            let mut confirm = None;
            let click = |x: i32, confirm: &mut Option<Removal>| {
                let at = pos2(x as f32, 18.0);
                let mut sure = false;
                for events in [vec![], vec![Event::PointerMoved(at)], vec![press(at, true)], vec![press(at, false)]] {
                    sure |= frame(&ctx, events, |ui| ask(ui, true, confirm, Removal::Destroy, "Go", "", "Yes, go"));
                }
                sure
            };
            assert!(!click(first, &mut confirm), "one click is not enough");
            if confirm.is_none() {
                continue;
            }
            opened += 1;
            assert!(!click(first, &mut confirm), "a double click is not enough");
            for second in (4..600).step_by(6) {
                confirm = Some(Removal::Destroy);
                confirmed += click(second, &mut confirm) as i32;
            }
        }
        assert!(opened > 0 && confirmed > 0);
    }
}
