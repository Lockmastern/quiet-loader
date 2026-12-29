//! Apple-style building blocks shared by the pages.
use super::theme::*;
use eframe::egui::{
    self, pos2, text::LayoutJob, vec2, Align, Align2, Button, Color32, CornerRadius, DragValue, FontId, Frame, Label,
    Layout, Margin, Rect, Response, RichText, Sense, Shape, Slider, Stroke, StrokeKind, TextFormat, Ui, WidgetInfo,
    Role,
};
use std::ops::RangeInclusive;

const ROW_HEIGHT: f32 = 44.0;

/// Characters in Windows' icon font.
pub mod icons {
    pub const LINK: &str = "\u{E71B}";
    pub const GAUGE: &str = "\u{EC4A}";
    pub const SUN: &str = "\u{E706}";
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

/// A rounded group of rows.
pub fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(10)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(16, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            body(ui)
        })
        .inner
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

/// The one highlighted button on a page.
pub fn primary_button(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    ui.scope(|ui| {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.weak_bg_fill = ACCENT_FILL;
        w.hovered.weak_bg_fill = Color32::from_rgb(0, 120, 240);
        w.active.weak_bg_fill = Color32::from_rgb(0, 98, 200);
        let label = RichText::new(text).font(semibold(14.0)).color(Color32::WHITE);
        ui.add_enabled(enabled, Button::new(label).corner_radius(17.0).min_size(vec2(96.0, 34.0)))
    })
    .inner
}

pub fn toggle(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(42.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::Switch, enabled, *on, name));
    let t = ui.ctx().animate_bool_responsive(response.id, *on);
    let off = if response.hovered() { CONTROL_HOVER } else { CONTROL };
    ui.painter().rect_filled(rect, 12.0, off.lerp_to_gamma(ACCENT, t));
    let x = egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t);
    ui.painter().circle_filled(pos2(x, rect.center().y), 10.0, Color32::WHITE);
    focus_ring(ui, &response, rect, 12.0);
    response
}

fn focus_ring(ui: &Ui, response: &Response, rect: Rect, radius: f32) {
    if response.has_focus() {
        ui.painter().rect_stroke(rect.expand(2.0), radius + 2.0, Stroke::new(2.0, ACCENT), StrokeKind::Outside);
    }
}

/// A slider with an editable number. Call inside [`row`], which adds right to left.
pub fn slider(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>, step: f32, suffix: &str) -> Response {
    let number = ui.add_sized(
        vec2(78.0, 28.0),
        DragValue::new(value).range(range.clone()).speed(step).fixed_decimals(0).suffix(suffix),
    );
    let width = (ui.available_width() - 120.0).clamp(70.0, 200.0);
    track(ui, value, range, step, width) | number
}

/// The slider on its own, without a number.
pub fn track(ui: &mut Ui, value: &mut f32, range: RangeInclusive<f32>, step: f32, width: f32) -> Response {
    ui.spacing_mut().slider_width = width;
    // egui handles the mouse and keyboard. Its own drawing is hidden and replaced below.
    let track = ui
        .scope(|ui| {
            let v = ui.visuals_mut();
            v.selection.bg_fill = Color32::TRANSPARENT;
            for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
                w.bg_fill = Color32::TRANSPARENT;
                w.fg_stroke = Stroke::NONE;
            }
            ui.add(Slider::new(value, range.clone()).step_by(step.into()).show_value(false))
        })
        .inner;
    let rect = track.rect;
    let t = egui::emath::inverse_lerp(range, *value).unwrap_or(0.0).clamp(0.0, 1.0);
    let inset = rect.height() / 2.5;
    let knob = pos2(egui::lerp(rect.left() + inset..=rect.right() - inset, t), rect.center().y);
    let bar = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
    let filled = Rect::from_min_max(bar.min, pos2(knob.x, bar.bottom()));
    let color = if ui.is_enabled() { ACCENT } else { CONTROL_HOVER };
    ui.painter().rect_filled(bar, 2.0, CONTROL);
    ui.painter().rect_filled(filled, 2.0, color);
    let radius = if track.hovered() || track.dragged() { 9.5 } else { 8.5 };
    ui.painter().circle_filled(knob + vec2(0.0, 1.0), radius + 0.5, Color32::from_black_alpha(70));
    ui.painter().circle_filled(knob, radius, Color32::WHITE);
    focus_ring(ui, &track, rect, 6.0);
    track
}

/// Side-by-side choices with a sliding highlight. Returns a new choice.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, current: T, choices: &[(T, &str)]) -> Option<T> {
    let font = FontId::proportional(13.0);
    let texts: Vec<_> =
        choices.iter().map(|(_, name)| ui.painter().layout_no_wrap((*name).to_owned(), font.clone(), TEXT)).collect();
    let widths: Vec<f32> = texts.iter().map(|t| t.size().x + 24.0).collect();
    let (outer, frame) = ui.allocate_exact_size(vec2(widths.iter().sum::<f32>() + 4.0, 30.0), Sense::hover());
    ui.painter().rect_filled(outer, 9.0, WELL);

    let mut left = outer.left() + 2.0;
    let rects: Vec<Rect> = widths
        .iter()
        .map(|w| {
            let rect = Rect::from_min_size(pos2(left, outer.top() + 2.0), vec2(*w, 26.0));
            left += w;
            rect
        })
        .collect();
    if let Some(i) = choices.iter().position(|(value, _)| *value == current) {
        let animate = |part: &str, to: f32| ui.ctx().animate_value_with_time(frame.id.with(part), to, 0.12);
        // Relative to the control, so moving or resizing the window does not animate it.
        let x = outer.left() + animate("x", rects[i].left() - outer.left());
        let thumb = Rect::from_min_size(pos2(x, rects[i].top()), vec2(animate("width", widths[i]), 26.0));
        ui.painter().rect_filled(thumb, 7.0, CONTROL_HOVER);
    }
    let mut picked = None;
    let enabled = ui.is_enabled();
    for ((rect, text), (value, name)) in rects.into_iter().zip(texts).zip(choices) {
        let response = ui.interact(rect, frame.id.with(*name), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, *value == current, *name));
        let at = Align2::CENTER_CENTER.anchor_size(rect.center(), text.size()).min;
        ui.painter().galley(at, text, TEXT);
        focus_ring(ui, &response, rect, 7.0);
        if response.clicked() && *value != current {
            picked = Some(*value);
        }
    }
    picked
}

/// A button that silences one player.
pub fn mute_button(ui: &mut Ui, muted: bool, name: &str) -> Response {
    let (symbol, color) = if muted { (icons::MUTED, ERROR) } else { (icons::SPEAKER, TEXT) };
    let text = RichText::new(symbol).font(icon_font(15.0)).color(color);
    let response = ui.add(Button::new(text).min_size(vec2(36.0, 28.0)));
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

/// A small label such as "Master".
pub fn chip(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(12.5), TEXT);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(18.0, 6.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().rect_filled(rect, rect.height() / 2.0, CONTROL);
    ui.painter().galley(rect.min + vec2(9.0, 3.0), galley, TEXT);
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

/// The window background: a soft fade from top to bottom, see-through on glass.
pub fn background(ui: &Ui, glass: bool) {
    let opacity = if glass { WINDOW_OPACITY } else { 1.0 };
    let r = ui.ctx().content_rect();
    let mut mesh = egui::Mesh::default();
    for (pos, color) in [
        (r.left_top(), WINDOW_TOP),
        (r.right_top(), WINDOW_TOP),
        (r.right_bottom(), WINDOW_BOTTOM),
        (r.left_bottom(), WINDOW_BOTTOM),
    ] {
        mesh.colored_vertex(pos, color.gamma_multiply(opacity));
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(Shape::mesh(mesh));
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Modifiers, PointerButton, Pos2, RawInput};

    /// Runs one frame of a control at the top left of an empty window.
    pub fn frame<R>(ctx: &Context, events: Vec<Event>, mut add: impl FnMut(&mut Ui) -> R) -> R {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 200.0));
        let mut result = None;
        let input = RawInput { screen_rect: Some(screen), events, ..Default::default() };
        ctx.run_ui(input, |ui| result = Some(add(ui))).drop_without_applying_deltas();
        result.unwrap()
    }

    pub fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn toggle_flips_once_per_click() {
        let ctx = Context::default();
        let mut on = false;
        let at = frame(&ctx, vec![], |ui| toggle(ui, &mut on, "t").rect).center();
        for expected in [true, false] {
            frame(&ctx, vec![Event::PointerMoved(at)], |ui| toggle(ui, &mut on, "t"));
            let r = frame(&ctx, vec![button(at, true), button(at, false)], |ui| toggle(ui, &mut on, "t"));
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
            assert_eq!(frame(&ctx, vec![button(at, true), button(at, false)], show).1, expected);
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
        show(vec![button(start, true)]);
        let (_, stopped, value) = show(vec![Event::PointerMoved(middle)]);
        assert!(!stopped && (value - 265.0).abs() < 6.0, "middle gave {value}");
        assert_eq!(show(vec![Event::PointerMoved(end)]).2, 500.0);
        let (_, stopped, value) = show(vec![button(end, false)]);
        assert!(stopped);
        assert_eq!(value, 500.0);
    }
}
