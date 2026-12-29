//! Building blocks shared by the pages. `parts` holds the ones that look different per version.
pub use super::parts::*;
use super::theme::*;
use egui::{
    text::LayoutJob, vec2, Align, Button, Color32, DragValue, FontId, Label, Layout, Response, RichText, Role, Sense,
    TextFormat, Ui, WidgetInfo,
};
use std::ops::RangeInclusive;

/// Characters in Windows' icon font.
pub mod icons {
    pub const LINK: &str = "\u{E71B}";
    pub const GAUGE: &str = "\u{EC4A}";
    pub const SUN: &str = "\u{E706}";
    pub const WALK: &str = "\u{E805}";
    pub const BOLT: &str = "\u{E945}";
    pub const PUZZLE: &str = "\u{EA86}";
    pub const HIDDEN: &str = "\u{ED1A}";
    pub const PEOPLE: &str = "\u{E716}";
    pub const SPEAKER: &str = "\u{E767}";
    pub const MUTED: &str = "\u{E74F}";
    pub const DOCUMENT: &str = "\u{E8A5}";
    pub const GAME: &str = "\u{E7FC}";
    pub const CHECK: &str = "\u{E73E}";
    pub const WARNING: &str = "\u{E7BA}";
}

pub fn icon(text: &str, size: f32, color: Color32) -> Label {
    Label::new(RichText::new(text).font(icon_font(size)).color(color)).selectable(false)
}

/// The small title above a card.
pub fn caption(ui: &mut Ui, text: &str) {
    ui.add(Label::new(RichText::new(text).font(semibold(13.0)).color(TEXT_ON_GLASS)).selectable(false));
}

/// The explanation below a card.
pub fn footnote(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).small().color(TEXT_ON_GLASS));
}

/// A line between two rows of a card.
pub fn divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().rect_filled(rect, 0.0, HAIRLINE);
}

/// A title, an optional second line, and controls on the right. Controls are added right to left.
pub fn row<R>(ui: &mut Ui, title: &str, detail: &str, controls: impl FnOnce(&mut Ui) -> R) -> R {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::right_to_left(Align::Center), |ui| {
        ui.set_min_height(ROW_HEIGHT);
        let result = controls(ui);
        let mut job = LayoutJob::default();
        job.append(title, 0.0, TextFormat::simple(FontId::proportional(14.0), TEXT));
        if !detail.is_empty() {
            job.append(&format!("\n{detail}"), 0.0, TextFormat::simple(FontId::proportional(12.5), TEXT_DIM));
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| ui.add(Label::new(job).wrap()));
        result
    })
    .inner
}

/// A slider with an editable number. Call inside [`row`], which adds right to left.
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>, step: f32, suffix: &str) -> Response {
    let number = ui
        .scope(|ui| {
            ui.visuals_mut().widgets.inactive.weak_bg_fill = FIELD;
            let number = DragValue::new(value).range(range.clone()).speed(step).fixed_decimals(0).suffix(suffix);
            ui.add_sized(vec2(78.0, ui.spacing().interact_size.y - 2.0), number)
        })
        .inner;
    field_edge(ui, &number);
    let width = (ui.available_width() - 120.0).clamp(70.0, 200.0);
    track(ui, value, range, step, width) | number
}

/// An ordinary button.
pub fn button(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    let response = ui.add_enabled(enabled, Button::new(text));
    button_edge(ui, &response);
    response
}

/// A button that silences one player.
pub fn mute_button(ui: &mut Ui, muted: bool, name: &str) -> Response {
    let (symbol, color) = if muted { (icons::MUTED, ERROR) } else { (icons::SPEAKER, TEXT) };
    let text = RichText::new(symbol).font(icon_font(15.0)).color(color);
    let response = ui.add(Button::new(text).min_size(vec2(36.0, ui.spacing().interact_size.y - 2.0)));
    button_edge(ui, &response);
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, muted, format!("Mute {name}")));
    response.on_hover_text(if muted { "Unmute" } else { "Mute" })
}

/// Figures side by side in one card. Each has a title and a value, and the values shrink together to fit.
pub fn stats(ui: &mut Ui, items: &[(&str, String)]) {
    card(ui, |ui| {
        ui.add_space(10.0);
        ui.columns(items.len(), |columns| {
            let room = columns[0].available_width();
            let widest = |size| {
                let width = |(_, value): &(&str, String)| {
                    columns[0].painter().layout_no_wrap(value.clone(), semibold(size), TEXT).size().x
                };
                items.iter().map(width).fold(0.0, f32::max)
            };
            let size = [20.0, 18.0, 16.0, 14.0].into_iter().find(|s| widest(*s) <= room).unwrap_or(13.0);
            for (ui, (name, value)) in columns.iter_mut().zip(items) {
                ui.add(Label::new(RichText::new(*name).small().color(TEXT_DIM)).truncate());
                ui.add_space(2.0);
                let text = RichText::new(value).font(semibold(size));
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 26.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_min_height(26.0);
                    ui.add(Label::new(text).truncate());
                });
            }
        });
        ui.add_space(10.0);
    });
}

pub fn status_dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(8.0, 18.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

/// A warning with its symbol, so color is not the only sign.
pub fn warning(ui: &mut Ui, text: impl Into<String>) {
    ui.horizontal(|ui| {
        ui.add(icon(icons::WARNING, 14.0, WARN));
        ui.add(Label::new(RichText::new(text).color(WARN)).wrap());
    });
}

/// A quiet message for a card with nothing in it.
pub fn empty(ui: &mut Ui, text: &str) {
    let size = vec2(ui.available_width(), ROW_HEIGHT);
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_height(ROW_HEIGHT);
        ui.add(Label::new(RichText::new(text).color(TEXT_DIM)).wrap());
    });
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use egui::{pos2, Rect, Context, Event, Modifiers, PointerButton, Pos2, RawInput};

    /// Runs one frame of a control at the top left of an empty window.
    pub fn frame<R>(ctx: &Context, events: Vec<Event>, mut add: impl FnMut(&mut Ui) -> R) -> R {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 200.0));
        let mut result = None;
        let input = RawInput { screen_rect: Some(screen), events, ..Default::default() };
        ctx.run_ui(input, |ui| result = Some(add(ui))).drop_without_applying_deltas();
        result.unwrap()
    }

    pub fn press(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn toggle_flips_once_per_click() {
        let ctx = Context::default();
        let mut on = false;
        let at = frame(&ctx, vec![], |ui| toggle(ui, &mut on, "t").rect).center();
        for expected in [true, false] {
            frame(&ctx, vec![Event::PointerMoved(at)], |ui| toggle(ui, &mut on, "t"));
            let r = frame(&ctx, vec![press(at, true), press(at, false)], |ui| toggle(ui, &mut on, "t"));
            assert!(r.changed());
            assert_eq!(on, expected);
        }
        assert!(!frame(&ctx, vec![], |ui| toggle(ui, &mut on, "t")).changed());
    }

    #[test]
    fn segmented_reports_only_a_new_choice() {
        let ctx = Context::default();
        let show = |ui: &mut Ui| {
            let left = ui.cursor().left_top();
            (left, segmented(ui, 1, &[(1, "First"), (2, "Second")]))
        };
        let (left, _) = frame(&ctx, vec![], show);
        for (x, expected) in [(15.0, None), (75.0, Some(2))] {
            let at = left + vec2(x, 15.0);
            frame(&ctx, vec![Event::PointerMoved(at)], show);
            assert_eq!(frame(&ctx, vec![press(at, true), press(at, false)], show).1, expected);
        }
    }

    #[test]
    fn slider_follows_a_drag_and_reports_its_end() {
        let ctx = Context::default();
        let mut value = 30.0;
        let mut show = |events| {
            frame(&ctx, events, |ui| {
                row(ui, "Cap", "", |ui| {
                    let r = slider(ui, &mut value, 30.0..=500.0, 1.0, " fps");
                    (r.rect, r.drag_stopped(), value)
                })
            })
        };
        let (both, ..) = show(vec![]);
        // The track is left of the 78 point number field.
        let (left, right) = (both.left(), both.right() - 78.0 - 10.0);
        let y = both.center().y;
        let (start, middle, end) = (pos2(left + 12.0, y), pos2((left + right) / 2.0, y), pos2(right + 60.0, y));
        show(vec![Event::PointerMoved(start)]);
        show(vec![press(start, true)]);
        let (_, stopped, value) = show(vec![Event::PointerMoved(middle)]);
        assert!(!stopped && (value - 265.0).abs() < 6.0, "middle gave {value}");
        assert_eq!(show(vec![Event::PointerMoved(end)]).2, 500.0);
        let (_, stopped, value) = show(vec![press(end, false)]);
        assert!(stopped);
        assert_eq!(value, 500.0);
    }
}
