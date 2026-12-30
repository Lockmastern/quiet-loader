//! A blue title bar, tabs, the page, and a status bar.
use super::parts::{button_edge, focus, raised};
use super::theme::*;
use super::widgets::status_dot;
use super::{notice, page_body, sound, status_text, window, TABS};
use crate::app::{App, Tab};
use egui::{containers::scroll_area::ScrollSource, *};

/// Nothing is drawn left of the page.
pub const LEFT: f32 = 0.0;
const TAB_HEIGHT: f32 = 31.0;

pub fn show(app: &mut App, ui: &mut Ui) {
    let in_game = window::in_game(ui);
    choose(ui, app.settings.theme_for(in_game));
    let whole = ui.ctx().content_rect();
    ui.painter().rect_filled(whole, 0.0, look().face);
    window::drag_and_resize(ui);
    let bar = |margin| Frame::new().inner_margin(margin);

    let title = Rect::from_min_size(whole.min + vec2(3.0, 3.0), vec2(whole.width() - 6.0, 24.0));
    title_bar(ui, title);
    let margin = Margin { left: 7, right: 6, top: 6, bottom: 0 };
    Panel::top("title").show_separator_line(false).exact_size(34.0).frame(bar(margin)).show(ui, |ui| {
        window::buttons(ui);
        ui.allocate_ui_with_layout(vec2(300.0, 18.0), Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.add(Image::new(&super::logo_texture(ui.ctx())).fit_to_exact_size(vec2(16.0, 16.0)));
            let name = RichText::new("Quiet Loader").font(semibold(13.0)).color(look().on_accent);
            ui.add(Label::new(name).selectable(false));
        });
    });
    let margin = Margin { left: 6, right: 6, top: 4, bottom: 5 };
    Panel::bottom("status").show_separator_line(false).exact_size(30.0).frame(bar(margin)).show(ui, |ui| {
        let cell = ui.max_rect();
        let edge = |rect: Rect, a: Color32, b: Color32| {
            let line = |from, to, color| ui.painter().rect_filled(Rect::from_min_max(from, to), 0.0, color);
            line(rect.min, pos2(rect.right(), rect.top() + 1.0), a);
            line(rect.min, pos2(rect.left() + 1.0, rect.bottom()), a);
            line(pos2(rect.left(), rect.bottom() - 1.0), rect.max, b);
            line(pos2(rect.right() - 1.0, rect.top()), rect.max, b);
        };
        edge(cell, look().shadow, look().light);
        ui.horizontal_centered(|ui| {
            ui.add_space(6.0);
            let (color, text) = status_text(&app.status());
            status_dot(ui, color);
            ui.add(Label::new(text).selectable(false));
        });
    });
    CentralPanel::default().frame(bar(Margin::symmetric(8, 0))).show(ui, |ui| {
        let area = ui.max_rect();
        let pane = Rect::from_min_max(area.min + vec2(0.0, TAB_HEIGHT - 2.0), area.max);
        raised(ui.painter(), pane);
        tabs(app, ui, area.min + vec2(2.0, 0.0));
        let push = if in_game { scroll_buttons(ui, area) } else { 0.0 };
        let source = if in_game { ScrollSource::ALL } else { ScrollSource::default() };
        let mut page = ui.new_child(UiBuilder::new().max_rect(pane.shrink(3.0)));
        ScrollArea::vertical().id_salt(app.tab as u8).auto_shrink(false).scroll_source(source).show(&mut page, |ui| {
            if push != 0.0 {
                ui.scroll_with_delta_animation(vec2(0.0, push), style::ScrollAnimation::none());
            }
            Frame::new().inner_margin(Margin::same(9)).show(ui, |ui| page_body(app, ui));
        });
    });
    notice(app, ui);
    window::outline(ui);
}

/// Two buttons beside the tabs that move the page while they are held. A pointer in the game has no
/// wheel, and a worn stick may scroll by itself. Returns how far to move.
fn scroll_buttons(ui: &Ui, area: Rect) -> f32 {
    const SIZE: Vec2 = vec2(44.0, TAB_HEIGHT - 5.0);
    const SPEED: f32 = 900.0;
    let mut push = 0.0;
    for (name, slot, way) in [("Scroll up", 2.0, 1.0), ("Scroll down", 1.0, -1.0)] {
        let corner = pos2(area.right() - slot * (SIZE.x + 4.0), area.top() + 1.0);
        let response = ui.interact(Rect::from_min_size(corner, SIZE), Id::unique(name), Sense::click_and_drag());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        let fill = if response.hovered() { look().soft_light } else { look().face };
        ui.painter().rect_filled(response.rect, 0.0, fill);
        button_edge(ui, &response);
        let at = |x: f32, y: f32| response.rect.center() + vec2(x, y * way);
        ui.painter().add(Shape::convex_polygon(vec![at(-7.0, 4.0), at(7.0, 4.0), at(0.0, -5.0)], look().text, Stroke::NONE));
        if response.is_pointer_button_down_on() {
            push = way * SPEED * ui.input(|i| i.stable_dt).min(0.05);
            ui.ctx().request_repaint();
        }
    }
    push
}

/// A fade from dark to light blue.
fn title_bar(ui: &Ui, rect: Rect) {
    let mut fade = Mesh::default();
    for (corner, color) in [
        (rect.left_top(), look().accent),
        (rect.right_top(), look().bar_end),
        (rect.right_bottom(), look().bar_end),
        (rect.left_bottom(), look().accent),
    ] {
        fade.colored_vertex(corner, color);
    }
    fade.add_triangle(0, 1, 2);
    fade.add_triangle(0, 2, 3);
    ui.painter().add(fade);
}

/// Every tab is an icon. The selected one widens to show its name.
fn tabs(app: &mut App, ui: &mut Ui, at: Pos2) {
    const GAP: f32 = 2.0;
    /// Kept free for the name of the selected tab.
    const NAME: f32 = 88.0;
    let font = TextStyle::Body.resolve(ui.style());
    // The Computer tab sits on its own against the right edge, clear of the scroll buttons in-game.
    let reserved = if window::in_game(ui) { 2.0 * (44.0 + 4.0) + 6.0 } else { 2.0 };
    let right_edge = ui.max_rect().right() - reserved;
    let mut left = at.x;
    // Narrower when the window is.
    let each = (right_edge - left - NAME) / TABS.len() as f32 - GAP;
    let icon_width = each.floor().clamp(24.0, 36.0);
    for (tab, name, symbol) in TABS {
        let icon = ui.painter().layout_no_wrap(symbol.to_owned(), icon_font(16.0), look().text);
        let text = ui.painter().layout_no_wrap(name.to_owned(), font.clone(), look().text);
        let id = Id::unique(("tab", name));
        let open = ui.ctx().animate_bool_with_time(id, app.tab == tab, 0.12);
        let width = (icon_width + open * (text.size().x + 8.0)).round();
        let place = if tab == Tab::Computer {
            // Grows to the left as it opens, so it stays pinned to the right.
            Rect::from_min_size(pos2(right_edge - width, at.y + 2.0), vec2(width, TAB_HEIGHT - 4.0))
        } else {
            let p = Rect::from_min_size(pos2(left, at.y + 2.0), vec2(width, TAB_HEIGHT - 4.0));
            left += width + GAP;
            p
        };
        let selected = app.tab == tab;
        let mut response = ui.interact(place, id, Sense::click());
        response.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, name));
        if response.clicked() && !selected {
            sound::tab();
            app.tab = tab;
        }
        if !selected {
            response = response.on_hover_text(name);
        }
        // The selected tab is larger and covers the edge of the page, so the two join up.
        let grow = if selected { 2.0 } else { 0.0 };
        let r = Rect::from_min_max(place.min - vec2(grow, grow), place.max + vec2(grow, grow));
        let paint = ui.painter();
        let line = |x0: f32, y0: f32, x1: f32, y1: f32, color| {
            paint.rect_filled(Rect::from_min_max(pos2(x0, y0), pos2(x1, y1)), 0.0, color);
        };
        paint.rect_filled(Rect::from_min_max(r.min + vec2(1.0, 1.0), r.max - vec2(1.0, 0.0)), 0.0, look().face);
        line(r.left(), r.top() + 2.0, r.left() + 1.0, r.bottom(), look().light);
        line(r.left() + 2.0, r.top(), r.right() - 2.0, r.top() + 1.0, look().light);
        line(r.left() + 1.0, r.top() + 1.0, r.left() + 2.0, r.top() + 2.0, look().light);
        line(r.right() - 1.0, r.top() + 2.0, r.right(), r.bottom(), look().dark);
        line(r.right() - 2.0, r.top() + 1.0, r.right() - 1.0, r.bottom(), look().shadow);

        let inside = place.translate(vec2(0.0, -grow / 2.0));
        let square = Rect::from_min_size(inside.min, vec2(icon_width, inside.height()));
        paint.galley(Align2::CENTER_CENTER.align_size_within_rect(icon.size(), square).min, icon, look().text);
        let rest = Rect::from_min_max(pos2(square.right() - 2.0, inside.top()), inside.max);
        let spot = Align2::LEFT_CENTER.align_size_within_rect(text.size(), rest);
        if open > 0.0 {
            // Cut off at the tab's edge while it widens.
            paint.with_clip_rect(rest.intersect(paint.clip_rect())).galley(spot.min, text, look().text);
        }
        focus(paint, &response, inside.shrink(4.0));
    }
}
