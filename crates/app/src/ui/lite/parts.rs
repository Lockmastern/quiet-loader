//! Controls that look like PyQt5's classic "Windows" style.
use super::sound;
use super::theme::*;
use egui::{emath::GuiRounding as _, *};
use std::ops::RangeInclusive;

/// Draws two one-pixel frames. Each is lit from the top left.
fn frames(painter: &Painter, rect: Rect, colors: [(Color32, Color32); 2]) {
    let mut r = rect.round_to_pixels(painter.pixels_per_point());
    let count = if look().flat { 1 } else { 2 };
    for (light, dark) in colors.into_iter().take(count) {
        let line = |a, b, color| painter.rect_filled(Rect::from_min_max(a, b), 0.0, color);
        line(r.min, pos2(r.right(), r.top() + 1.0), light);
        line(r.min, pos2(r.left() + 1.0, r.bottom()), light);
        line(pos2(r.left(), r.bottom() - 1.0), r.max, dark);
        line(pos2(r.right() - 1.0, r.top()), r.max, dark);
        r = r.shrink(1.0);
    }
}

pub fn raised(painter: &Painter, rect: Rect) {
    frames(painter, rect, [(look().light, look().dark), (look().soft_light, look().shadow)]);
}

pub fn pressed(painter: &Painter, rect: Rect) {
    frames(painter, rect, [(look().dark, look().light), (look().shadow, look().soft_light)]);
}

pub fn sunken(painter: &Painter, rect: Rect) {
    frames(painter, rect, [(look().shadow, look().light), (look().dark, look().soft_light)]);
}

pub fn click_sound(response: &Response) {
    if response.clicked() {
        sound::click();
    }
}

/// A dotted frame while the control has the keyboard.
pub fn focus(painter: &Painter, response: &Response, rect: Rect) {
    if response.has_focus() {
        let r = rect.round_to_pixels(painter.pixels_per_point());
        let corners = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
        painter.extend(Shape::dotted_line(&corners, look().text, 2.0, 0.5));
    }
}

/// Also plays the click.
pub fn button_edge(ui: &Ui, response: &Response) {
    click_sound(response);
    let draw = if response.is_pointer_button_down_on() { pressed } else { raised };
    draw(ui.painter(), response.rect);
    focus(ui.painter(), response, response.rect.shrink(4.0));
}

pub fn field_edge(ui: &Ui, response: &Response) {
    sunken(ui.painter(), response.rect);
}

/// Hides the parts of a drop-down that `drop_down_edge` draws.
pub fn drop_down<'a>(ui: &mut Ui, combo: ComboBox<'a>) -> ComboBox<'a> {
    let w = &mut ui.visuals_mut().widgets;
    w.inactive.weak_bg_fill = look().field;
    w.open.weak_bg_fill = look().field;
    combo.icon(|_, _, _, _| {})
}

/// A white field with a small arrow button at its right end.
pub fn drop_down_edge(ui: &Ui, response: &Response) {
    click_sound(response);
    let rect = response.rect;
    sunken(ui.painter(), rect);
    let inside = rect.shrink(2.0);
    let arrow = Rect::from_min_max(pos2(inside.right() - 18.0, inside.top()), inside.max);
    ui.painter().rect_filled(arrow, 0.0, look().face);
    raised(ui.painter(), arrow);
    let c = arrow.center();
    let triangle = vec![c + vec2(-4.0, -2.0), c + vec2(4.0, -2.0), c + vec2(0.0, 2.5)];
    ui.painter().add(Shape::convex_polygon(triangle, look().text, Stroke::NONE));
}

/// A group box with an engraved frame.
pub fn card<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    let group = Frame::new().inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        body(ui)
    });
    frames(ui.painter(), group.response.rect, [(look().shadow, look().light), (look().light, look().shadow)]);
    group.inner
}

/// A white sunken list.
pub fn list<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    let list = Frame::new().fill(look().field).inner_margin(Margin::symmetric(10, 4)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        body(ui)
    });
    sunken(ui.painter(), list.response.rect);
    list.inner
}

/// The default button, which this style marks with a black frame.
pub fn primary_button(ui: &mut Ui, enabled: bool, text: &str) -> Response {
    let response = ui.add_enabled(enabled, Button::new(text).min_size(vec2(76.0, 24.0)));
    button_edge(ui, &response);
    if enabled {
        ui.painter().rect_stroke(response.rect, 0.0, Stroke::new(1.0, look().text), StrokeKind::Outside);
    }
    response
}

/// Returns the color for the button's symbol.
pub fn title_button(ui: &Ui, response: &Response, _close: bool) -> Color32 {
    click_sound(response);
    ui.painter().rect_filled(response.rect, 0.0, look().face);
    let draw = if response.is_pointer_button_down_on() { pressed } else { raised };
    draw(ui.painter(), response.rect);
    look().text
}

pub fn window_edge(ui: &Ui, _maximized: bool) {
    raised(ui.painter(), ui.ctx().content_rect());
}

/// A check box.
pub fn toggle(ui: &mut Ui, on: &mut bool, name: &str) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(24.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        sound::click();
        response.mark_changed();
    }
    let enabled = ui.is_enabled();
    response.widget_info(|| WidgetInfo::selected(Role::CheckBox, enabled, *on, name));
    let square = Rect::from_center_size(rect.center(), vec2(14.0, 14.0)).round_to_pixels(ui.pixels_per_point());
    ui.painter().rect_filled(square, 0.0, look().field);
    sunken(ui.painter(), square);
    if *on {
        let at = |x, y| square.min + vec2(x, y);
        let tick = vec![at(4.0, 6.5), at(6.0, 9.0), at(10.5, 4.0)];
        ui.painter().add(Shape::line(tick, Stroke::new(2.0, look().text)));
    }
    focus(ui.painter(), &response, rect.shrink(1.0));
    response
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
    let t = emath::inverse_lerp(range, *value).unwrap_or(0.0).clamp(0.0, 1.0);
    let inset = rect.height() / 2.5;
    let x = lerp(rect.left() + inset..=rect.right() - inset, t);
    let groove = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
    sunken(ui.painter(), groove);
    let handle = Rect::from_center_size(pos2(x, rect.center().y), vec2(11.0, 20.0));
    let handle = handle.round_to_pixels(ui.pixels_per_point());
    ui.painter().rect_filled(handle, 0.0, look().face);
    raised(ui.painter(), handle);
    focus(ui.painter(), &track, rect);
    track
}

/// Radio buttons. Returns a new choice.
pub fn segmented<T: Copy + PartialEq>(ui: &mut Ui, current: T, choices: &[(T, &str)]) -> Option<T> {
    let font = TextStyle::Body.resolve(ui.style());
    let texts: Vec<_> =
        choices.iter().map(|(_, name)| ui.painter().layout_no_wrap((*name).to_owned(), font.clone(), look().text)).collect();
    let widths: Vec<f32> = texts.iter().map(|t| t.size().x + 32.0).collect();
    let (outer, frame) = ui.allocate_exact_size(vec2(widths.iter().sum(), 24.0), Sense::hover());
    let mut left = outer.left();
    let mut picked = None;
    let enabled = ui.is_enabled();
    for ((width, text), (value, name)) in widths.into_iter().zip(texts).zip(choices) {
        let rect = Rect::from_min_size(pos2(left, outer.top()), vec2(width - 10.0, outer.height()));
        left += width;
        let response = ui.interact(rect, frame.id.with(*name), Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::RadioButton, enabled, *value == current, *name));
        let center = pos2(rect.left() + 8.0, rect.center().y);
        // Light from the top left: a dark arc above, a light one below.
        ui.painter().circle_filled(center + vec2(0.7, 0.7), 6.5, look().light);
        ui.painter().circle_filled(center - vec2(0.7, 0.7), 6.5, look().shadow);
        ui.painter().circle(center, 5.5, look().field, Stroke::new(1.0, look().ring));
        if *value == current {
            ui.painter().circle_filled(center, 2.5, look().text);
        }
        let place = Rect::from_min_max(pos2(rect.left() + 20.0, rect.top()), rect.max);
        ui.painter().galley(Align2::LEFT_CENTER.align_size_within_rect(text.size(), place).min, text, look().text);
        focus(ui.painter(), &response, place.expand2(vec2(2.0, -3.0)));
        if response.clicked() && *value != current {
            picked = Some(*value);
            sound::click();
        }
    }
    picked
}

/// A small label such as "Master".
pub fn chip(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), TextStyle::Small.resolve(ui.style()), look().on_accent);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(10.0, 2.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().rect_filled(rect, 0.0, look().accent);
    ui.painter().galley(rect.min + vec2(5.0, 1.0), galley, look().on_accent);
}
