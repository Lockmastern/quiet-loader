//! Replaces the Windows title bar: buttons, moving and resizing.
use super::parts::{title_button, window_edge};
use super::theme::{TITLE_BUTTON, TITLE_BUTTON_GAP};
use egui::{
    pos2, vec2, CursorIcon, Id, Rect, ResizeDirection, Response, Sense, Stroke, StrokeKind, Ui,
    ViewportCommand,
};

/// Height of the strip at the top that moves the window.
const DRAG_HEIGHT: f32 = 40.0;
/// Width of the invisible border that resizes the window.
const EDGE: f32 = 5.0;
/// How far a corner reaches along each edge.
const CORNER: f32 = 18.0;

fn in_game_id() -> Id {
    Id::unique("in the game")
}

/// Marks a context that draws the menu for the game. It has no window to move or resize.
pub fn draw_for_game(ctx: &egui::Context) {
    ctx.data_mut(|d| d.insert_temp(in_game_id(), true));
    ctx.all_styles_mut(|s| {
        // Wide enough for an unsteady hand. Dragging moves the page and does not select text.
        s.spacing.scroll.bar_width = 20.0;
        s.interaction.selectable_labels = false;
    });
}

pub fn in_game(ui: &Ui) -> bool {
    ui.data(|d| d.get_temp(in_game_id())).unwrap_or(false)
}

fn maximized(ui: &Ui) -> bool {
    ui.input(|i| i.viewport().maximized.unwrap_or(false))
}

fn toggle_maximized(ui: &Ui) {
    ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui)));
}

/// Call before drawing anything else, so controls in the strip still get their clicks.
pub fn drag_and_resize(ui: &mut Ui) {
    if in_game(ui) {
        return;
    }
    let window = ui.ctx().content_rect();
    let strip = Rect::from_min_size(window.min, vec2(window.width(), DRAG_HEIGHT));
    let drag = ui.interact(strip, Id::unique("move window"), Sense::click_and_drag());
    let edge = if maximized(ui) { None } else { edge_under_pointer(ui, window) };
    if let Some((direction, cursor)) = edge {
        ui.ctx().set_cursor_icon(cursor);
        if ui.input(|i| i.pointer.primary_pressed()) {
            ui.ctx().send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    } else if drag.double_clicked() {
        toggle_maximized(ui);
    } else if drag.drag_started() {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

fn edge_under_pointer(ui: &Ui, window: Rect) -> Option<(ResizeDirection, CursorIcon)> {
    let p = ui.input(|i| i.pointer.hover_pos())?;
    let near = |reach: f32| {
        (
            p.x < window.left() + reach,
            p.x > window.right() - reach,
            p.y < window.top() + reach,
            p.y > window.bottom() - reach,
        )
    };
    let (mut left, mut right, mut top, mut bottom) = near(EDGE);
    // Near a corner, touching either edge is enough to grab both.
    let corner = near(CORNER);
    if left || right {
        (top, bottom) = (corner.2, corner.3);
    } else if top || bottom {
        (left, right) = (corner.0, corner.1);
    }
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (true, ..) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, true, ..) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (.., true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        _ => return None,
    })
}

/// Minimize, maximize and close, in the top right corner of the page.
pub fn buttons(ui: &mut Ui) {
    let area = ui.max_rect();
    let slot = |n: f32| {
        let left = area.right() - n * (TITLE_BUTTON.x + TITLE_BUTTON_GAP) + TITLE_BUTTON_GAP;
        Rect::from_min_size(pos2(left, area.top()), TITLE_BUTTON)
    };

    if !in_game(ui) {
        minimize_and_maximize(ui, slot);
    }
    close(ui, slot(1.0));
}

fn minimize_and_maximize(ui: &mut Ui, slot: impl Fn(f32) -> Rect) {
    let (minimize, icon, stroke) = button(ui, slot(3.0), "Minimize");
    ui.painter().line_segment([icon.left_center(), icon.right_center()], stroke);
    if minimize.clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Minimized(true));
    }

    let name = if maximized(ui) { "Restore" } else { "Maximize" };
    let (maximize, icon, stroke) = button(ui, slot(2.0), name);
    ui.painter().rect_stroke(icon, 1.0, stroke, StrokeKind::Middle);
    if maximize.clicked() {
        toggle_maximized(ui);
    }
}

fn close(ui: &mut Ui, place: Rect) {
    let (close, icon, stroke) = button(ui, place, "Close");
    ui.painter().line_segment([icon.left_top(), icon.right_bottom()], stroke);
    ui.painter().line_segment([icon.right_top(), icon.left_bottom()], stroke);
    if close.clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Close);
    }
}

pub fn outline(ui: &Ui) {
    window_edge(ui, maximized(ui));
}

/// Returns the response, the square to draw the icon in, and the icon's stroke.
fn button(ui: &mut Ui, rect: Rect, name: &'static str) -> (Response, Rect, Stroke) {
    let response = ui.interact(rect, Id::unique(name), Sense::click()).on_hover_text(name);
    let color = title_button(ui, &response, name == "Close");
    let side = if TITLE_BUTTON.y > 20.0 { 10.0 } else { 8.0 };
    (response, Rect::from_center_size(rect.center(), vec2(side, side)), Stroke::new(1.5, color))
}
