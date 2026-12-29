//! A 1998-style monitor that mirrors the in-game computer, with a keyboard that types into it.
//! The keys go through the game's own computer, so they do exactly what the real keys would.
use super::widgets::{button_edge, caption, card, empty, footnote};
use crate::app::App;
use egui::{pos2, vec2, Align2, Button, Color32, FontId, Rect, Sense, Stroke, StrokeKind, TextWrapMode, Ui};

/// The green of an old phosphor screen.
const PHOSPHOR: Color32 = Color32::from_rgb(130, 255, 160);
const SCREEN: Color32 = Color32::from_rgb(10, 20, 12);

pub fn show(app: &mut App, ui: &mut Ui) {
    caption(ui, "Virtual computer");
    if !app.state.computer.present {
        card(ui, |ui| empty(ui, "The game computer is not here yet."));
        return;
    }
    crt(ui, &app.state.computer.function, &app.state.computer.lines);
    ui.add_space(12.0);
    let pressed = keyboard(ui);
    footnote(ui, "These press the keys of the computer in the game. It has no comma, period, left or right key, so those four do nothing.");
    if let Some(key) = pressed {
        super::sound::click();
        app.computer_key(key);
    }
}

/// A beige monitor with a dark, slightly glowing screen: the functions on the left, as in the game.
fn crt(ui: &mut Ui, functions: &str, lines: &[String]) {
    const BEIGE: Color32 = Color32::from_rgb(214, 205, 180);
    const EDGE: Color32 = Color32::from_rgb(150, 141, 116);
    let width = ui.available_width().min(620.0);
    let (whole, _) = ui.allocate_exact_size(vec2(ui.available_width(), 240.0), Sense::hover());
    let case = Rect::from_center_size(whole.center(), vec2(width, whole.height()));
    let paint = ui.painter();
    paint.rect(case, 12.0, BEIGE, Stroke::new(2.0, EDGE), StrokeKind::Inside);
    let screen = Rect::from_min_max(case.min + vec2(20.0, 18.0), case.max - vec2(20.0, 36.0));
    paint.rect(screen, 14.0, SCREEN, Stroke::new(4.0, EDGE), StrokeKind::Outside);
    paint.text(pos2(case.center().x, case.bottom() - 16.0), Align2::CENTER_CENTER, "QUIET 98", FontId::proportional(11.0), EDGE);
    paint.circle_filled(pos2(case.right() - 30.0, case.bottom() - 16.0), 4.0, PHOSPHOR);

    let glass = screen.shrink(12.0);
    let left = Rect::from_min_size(glass.min, vec2(glass.width() * 0.26, glass.height()));
    let right = Rect::from_min_max(pos2(left.right() + 14.0, glass.top()), glass.max);
    for (place, text) in [(left, strip(functions)), (right, strip(&lines.join("\n")))] {
        // Smaller until everything fits, as some screens are long.
        let fit = |size: f32| paint.layout(text.clone(), FontId::monospace(size), PHOSPHOR, place.width());
        let galley = [13.0, 11.0, 9.5].into_iter().map(fit).find(|g| g.size().y <= place.height());
        let galley = galley.unwrap_or_else(|| fit(8.0));
        paint.with_clip_rect(place).galley(place.min, galley, PHOSPHOR);
    }
    paint.vline(left.right() + 7.0, glass.y_range(), Stroke::new(1.0, PHOSPHOR.gamma_multiply(0.35)));
    let mut y = screen.top() + 2.0;
    while y < screen.bottom() {
        paint.hline(screen.x_range(), y, Stroke::new(1.0, Color32::from_black_alpha(50)));
        y += 3.0;
    }
}

/// Without the color tags in the game's text. A "<" that opens no tag stays.
fn strip(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('<') {
        let tag = rest[at + 1..].starts_with(|c: char| c == '/' || c.is_ascii_alphabetic());
        let end = rest[at..].find('>').filter(|_| tag);
        out.push_str(&rest[..end.map_or(at + 1, |_| at)]);
        rest = &rest[end.map_or(at + 1, |e| at + e + 1)..];
    }
    out + rest
}

/// Every row of the keyboard: what a key shows, what it sends, and its width in keys.
fn rows() -> Vec<Vec<(String, String, f32)>> {
    let letters = |row: &str| row.chars().map(|c| (c.to_string(), c.to_string(), 1.0)).collect::<Vec<_>>();
    let key = |name: &str, sends: &str, width| (name.to_owned(), sends.to_owned(), width);
    let mut rows = ["1234567890", "QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM,."].map(letters).to_vec();
    rows[0].push(key("Del", "delete", 1.6));
    rows[2].push(key("Enter", "enter", 1.8));
    let mut last: Vec<_> = (1..=4).map(|n| key(&format!("Option {n}"), &format!("option{n}"), 1.8)).collect();
    last.extend([key("Left", "left", 1.3), key("Up", "up", 1.3), key("Down", "down", 1.3), key("Right", "right", 1.3)]);
    rows.push(last);
    rows
}

/// Returns what the clicked key sends.
fn keyboard(ui: &mut Ui) -> Option<String> {
    const GAP: f32 = 4.0;
    let mut pressed = None;
    card(ui, |ui| {
        ui.add_space(8.0);
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        let side = ((ui.available_width() - 14.0 * GAP) / 14.0).min(46.0);
        for row in rows() {
            let width: f32 = row.iter().map(|(.., w)| w * side + GAP).sum::<f32>() - GAP;
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                for (name, sends, w) in row {
                    let response = ui.add_sized(vec2(w * side, 30.0), Button::new(&name).wrap_mode(TextWrapMode::Extend));
                    button_edge(ui, &response);
                    if response.clicked() {
                        pressed = Some(sends);
                    }
                }
            });
        }
        ui.add_space(8.0);
    });
    pressed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_keyboard_has_every_key_once() {
        let mut keys: Vec<String> = rows().into_iter().flatten().map(|(_, sends, _)| sends).collect();
        assert_eq!(keys.len(), 26 + 10 + 2 + 2 + 4 + 4);
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 48);
    }

    #[test]
    fn tags_are_not_shown() {
        assert_eq!(strip("<color=#FF0000>ROOM</color> A"), "ROOM A");
        assert_eq!(strip("PRESS 1 < 2"), "PRESS 1 < 2");
    }
}
