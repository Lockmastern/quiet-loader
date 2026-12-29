//! A blue title bar, tabs, the page, and a status bar.
use super::parts::{focus, raised};
use super::theme::*;
use super::widgets::status_dot;
use super::{notice, page_body, sound, status_text, window, TABS};
use crate::app::App;
use egui::*;

/// Nothing is drawn left of the page.
pub const LEFT: f32 = 0.0;
const TAB_HEIGHT: f32 = 31.0;

pub fn show(app: &mut App, ui: &mut Ui) {
    let whole = ui.ctx().content_rect();
    ui.painter().rect_filled(whole, 0.0, FACE);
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
            let name = RichText::new("Quiet Loader").font(semibold(13.0)).color(Color32::WHITE);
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
        edge(cell, SHADOW, LIGHT);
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
        let mut page = ui.new_child(UiBuilder::new().max_rect(pane.shrink(3.0)));
        ScrollArea::vertical().id_salt(app.tab as u8).auto_shrink(false).show(&mut page, |ui| {
            Frame::new().inner_margin(Margin::same(9)).show(ui, |ui| page_body(app, ui));
        });
    });
    notice(app, ui);
    window::outline(ui);
}

/// A fade from dark to light blue.
fn title_bar(ui: &Ui, rect: Rect) {
    let mut fade = Mesh::default();
    for (corner, color) in [
        (rect.left_top(), NAVY),
        (rect.right_top(), TITLE_END),
        (rect.right_bottom(), TITLE_END),
        (rect.left_bottom(), NAVY),
    ] {
        fade.colored_vertex(corner, color);
    }
    fade.add_triangle(0, 1, 2);
    fade.add_triangle(0, 2, 3);
    ui.painter().add(fade);
}

/// Every tab is an icon. The selected one widens to show its name.
fn tabs(app: &mut App, ui: &mut Ui, at: Pos2) {
    const ICON_WIDTH: f32 = 36.0;
    const GAP: f32 = 6.0;
    let font = TextStyle::Body.resolve(ui.style());
    let mut left = at.x;
    for (tab, name, symbol) in TABS {
        let icon = ui.painter().layout_no_wrap(symbol.to_owned(), icon_font(16.0), TEXT);
        let text = ui.painter().layout_no_wrap(name.to_owned(), font.clone(), TEXT);
        let id = Id::unique(("tab", name));
        let open = ui.ctx().animate_bool_with_time(id, app.tab == tab, 0.12);
        let width = (ICON_WIDTH + open * (text.size().x + 8.0)).round();
        let place = Rect::from_min_size(pos2(left, at.y + 2.0), vec2(width, TAB_HEIGHT - 4.0));
        left += width + GAP;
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
        paint.rect_filled(Rect::from_min_max(r.min + vec2(1.0, 1.0), r.max - vec2(1.0, 0.0)), 0.0, FACE);
        line(r.left(), r.top() + 2.0, r.left() + 1.0, r.bottom(), LIGHT);
        line(r.left() + 2.0, r.top(), r.right() - 2.0, r.top() + 1.0, LIGHT);
        line(r.left() + 1.0, r.top() + 1.0, r.left() + 2.0, r.top() + 2.0, LIGHT);
        line(r.right() - 1.0, r.top() + 2.0, r.right(), r.bottom(), DARK);
        line(r.right() - 2.0, r.top() + 1.0, r.right() - 1.0, r.bottom(), SHADOW);

        let inside = place.translate(vec2(0.0, -grow / 2.0));
        let square = Rect::from_min_size(inside.min, vec2(ICON_WIDTH, inside.height()));
        paint.galley(Align2::CENTER_CENTER.align_size_within_rect(icon.size(), square).min, icon, TEXT);
        let rest = Rect::from_min_max(pos2(square.right() - 2.0, inside.top()), inside.max);
        let spot = Align2::LEFT_CENTER.align_size_within_rect(text.size(), rest);
        if open > 0.0 {
            // Cut off at the tab's edge while it widens.
            paint.with_clip_rect(rest.intersect(paint.clip_rect())).galley(spot.min, text, TEXT);
        }
        focus(paint, &response, inside.shrink(4.0));
    }
}
