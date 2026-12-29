//! Apple-style controls.
use super::theme::*;
use egui::*;
use std::ops::RangeInclusive;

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

/// A small label such as "Master".
pub fn chip(ui: &mut Ui, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(12.5), TEXT);
    let (rect, response) = ui.allocate_exact_size(galley.size() + vec2(18.0, 6.0), Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().rect_filled(rect, rect.height() / 2.0, CONTROL);
    ui.painter().galley(rect.min + vec2(9.0, 3.0), galley, TEXT);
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

/// A group that holds a list of things.
pub fn list<R>(ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
    card(ui, body)
}

/// Only the light version draws edges around buttons, fields and drop-downs.
pub fn button_edge(_: &Ui, _: &Response) {}
pub fn field_edge(_: &Ui, _: &Response) {}
pub fn drop_down_edge(_: &Ui, _: &Response) {}

pub fn drop_down<'a>(_: &mut Ui, combo: ComboBox<'a>) -> ComboBox<'a> {
    combo
}

/// Returns the color for the button's symbol.
pub fn title_button(ui: &Ui, response: &Response, close: bool) -> Color32 {
    if !response.hovered() {
        return TEXT;
    }
    let fill = if close { Color32::from_rgb(200, 50, 45) } else { CONTROL };
    ui.painter().rect_filled(response.rect, response.rect.height() / 2.0, fill);
    Color32::WHITE
}

/// A thin border, so the window stands out from dark windows behind it.
pub fn window_edge(ui: &Ui, maximized: bool) {
    // Windows rounds the corners of a window that is not maximized.
    let radius = if maximized { 0.0 } else { 8.0 };
    let stroke = Stroke::new(1.0, Color32::from_gray(62));
    ui.painter().rect_stroke(ui.ctx().content_rect(), radius, stroke, StrokeKind::Inside);
}
