//! The small keyboard under the menu in the game. It sits outside egui's own input, because a
//! click on an ordinary button would take the focus away from the text field.
use super::parts::raised;
use super::theme::*;
use egui::{pos2, vec2, Align2, Context, Event, FontId, Id, Key, LayerId, Modifiers, Order, Pos2, Rect};

pub const HEIGHT: f32 = 132.0;
const ROWS: [&str; 4] = ["1234567890<", "QWERTYUIOP", "ASDFGHJKL>", "ZXCVBNM_"];
const GAP: f32 = 3.0;

/// Every key with its place on a keyboard that starts at `top`.
fn keys(top: f32, width: f32) -> impl Iterator<Item = (char, Rect)> {
    let height = (HEIGHT - 8.0) / ROWS.len() as f32;
    let side = (width - 160.0) / 11.0;
    ROWS.iter().enumerate().flat_map(move |(y, row)| {
        let left = (width - side * row.len() as f32) / 2.0;
        row.chars().enumerate().map(move |(x, key)| {
            let corner = pos2(left + x as f32 * side, top + 4.0 + y as f32 * height);
            (key, Rect::from_min_size(corner, vec2(side - GAP, height - GAP)))
        })
    })
}

pub fn key_at(top: f32, width: f32, at: Pos2) -> Option<char> {
    keys(top, width).find(|(_, place)| place.contains(at)).map(|(key, _)| key)
}

/// What a real keyboard would send.
pub fn events(key: char) -> Vec<Event> {
    let special = match key {
        '<' => Key::Backspace,
        '>' => Key::Enter,
        '_' => return vec![Event::Text(" ".into())],
        _ => return vec![Event::Text(key.into())],
    };
    let event = |pressed| Event::Key { key: special, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    vec![event(true), event(false)]
}

/// `under` is the key the user points at.
pub fn paint(ctx: &Context, top: f32, width: f32, under: Option<char>) {
    let whole = Rect::from_min_size(pos2(0.0, top), vec2(width, HEIGHT));
    let mut painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("keyboard")));
    // The keyboard is outside the part that egui gives to the window.
    painter.set_clip_rect(whole);
    painter.rect_filled(whole, 0.0, look().face);
    raised(&painter, whole);
    for (key, place) in keys(top, width) {
        raised(&painter, place);
        let hovered = under == Some(key);
        if hovered {
            painter.rect_filled(place.shrink(2.0), 0.0, look().accent);
        }
        let name = match key {
            '<' => "Del".into(),
            '>' => "Enter".into(),
            '_' => "Space".into(),
            _ => key.to_string(),
        };
        let color = if hovered { look().on_accent } else { look().text };
        painter.text(place.center(), Align2::CENTER_CENTER, name, FontId::proportional(14.0), color);
    }
}
