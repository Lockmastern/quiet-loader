//! Sidebar on the left, page on the right.
use super::theme::*;
use super::widgets::{self, status_dot};
use super::{notice, page_body, status_text, window, TABS};
use crate::app::App;
use egui::*;

/// Width of the sidebar.
pub const LEFT: f32 = 184.0;

pub fn show(app: &mut App, ui: &mut Ui) {
    widgets::background(ui, app.glass);
    window::drag_and_resize(ui);
    let glass = Frame::new()
        .fill(SIDEBAR)
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(34)))
        .corner_radius(CornerRadius::same(16))
        .outer_margin(Margin { left: 10, right: 0, top: 10, bottom: 10 })
        .inner_margin(Margin::same(10));
    Panel::left("nav")
        .resizable(false)
        .show_separator_line(false)
        .exact_size(LEFT)
        .frame(glass)
        .show(ui, |ui| sidebar(app, ui));

    let page = Frame::new().inner_margin(Margin { left: 22, right: 12, top: 12, bottom: 0 });
    CentralPanel::default().frame(page).show(ui, |ui| {
        window::buttons(ui);
        let title = TABS.iter().find(|(tab, ..)| *tab == app.tab).map_or("", |(_, name, _)| name);
        ui.add(Label::new(RichText::new(title).heading()).selectable(false));
        ui.add_space(6.0);
        ScrollArea::vertical().id_salt(title).auto_shrink(false).show(ui, |ui| {
            Frame::new().inner_margin(Margin { left: 0, right: 10, top: 0, bottom: 20 }).show(ui, |ui| page_body(app, ui));
        });
    });
    notice(app, ui);
    window::outline(ui);
}

fn sidebar(app: &mut App, ui: &mut Ui) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.add(Image::new(&super::logo_texture(ui.ctx())).fit_to_exact_size(vec2(26.0, 26.0)));
        // Not selectable, so the window can be dragged by its name.
        ui.add(Label::new(RichText::new("Quiet Loader").font(semibold(16.0))).selectable(false));
    });
    ui.add_space(12.0);
    ui.spacing_mut().item_spacing.y = 3.0;
    for (tab, name, symbol) in TABS {
        if nav_item(ui, app.tab == tab, name, symbol) {
            app.tab = tab;
        }
    }
    ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            let (color, text) = status_text(&app.status());
            status_dot(ui, color);
            ui.add(Label::new(RichText::new(text).small()).selectable(false));
        });
    });
}

fn nav_item(ui: &mut Ui, selected: bool, name: &str, symbol: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, true, selected, name));
    let on = ui.ctx().animate_bool_responsive(response.id, selected);
    let hover = if response.hovered() { 10.0 } else { 0.0 };
    ui.painter().rect_filled(rect, 9.0, Color32::from_white_alpha(lerp(hover..=26.0, on) as u8));
    if response.has_focus() {
        ui.painter().rect_stroke(rect, 9.0, Stroke::new(2.0, ACCENT), StrokeKind::Inside);
    }
    let y = rect.center().y;
    let tint = if selected { Color32::from_rgb(90, 172, 255) } else { TEXT };
    ui.painter().text(pos2(rect.left() + 20.0, y + 1.5), Align2::CENTER_CENTER, symbol, icon_font(16.0), tint);
    let font = if selected { semibold(14.0) } else { FontId::proportional(14.0) };
    ui.painter().text(pos2(rect.left() + 38.0, y), Align2::LEFT_CENTER, name, font, TEXT);
    response.clicked()
}
