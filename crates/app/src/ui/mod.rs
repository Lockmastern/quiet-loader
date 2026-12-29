//! Window layout. Each tab has its own file.
mod connect;
mod dashboard;
mod log;
mod room;
mod theme;
mod visuals;
mod widgets;
mod window;

use crate::app::{App, Status, Tab};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Frame, Label, Layout, Margin, RichText, Sense,
    Shadow, Stroke, Ui, WidgetInfo, Role,
};
use theme::*;
use widgets::{caption, card, icon, icons, primary_button, status_dot, warning};

pub use theme::apply as style;

const SIDEBAR_WIDTH: f32 = 184.0;
const TABS: [(Tab, &str, &str); 5] = [
    (Tab::Connect, "Connect", icons::LINK),
    (Tab::Dashboard, "Dashboard", icons::GAUGE),
    (Tab::Visuals, "Visuals", icons::SUN),
    (Tab::Room, "Room", icons::PEOPLE),
    (Tab::Log, "Log", icons::DOCUMENT),
];

/// The logo, also used as the window's icon.
pub fn logo() -> egui::IconData {
    eframe::icon_data::from_png_bytes(include_bytes!("../../assets/icon.png")).expect("the logo is a valid PNG")
}

pub fn show(app: &mut App, ui: &mut Ui) {
    widgets::background(ui, app.glass);
    window::drag_and_resize(ui);
    let glass = Frame::new()
        .fill(SIDEBAR)
        .stroke(Stroke::new(1.0, Color32::from_white_alpha(34)))
        .corner_radius(CornerRadius::same(16))
        .outer_margin(Margin { left: 10, right: 0, top: 10, bottom: 10 })
        .inner_margin(Margin::same(10));
    egui::Panel::left("nav")
        .resizable(false)
        .show_separator_line(false)
        .exact_size(SIDEBAR_WIDTH)
        .frame(glass)
        .show(ui, |ui| sidebar(app, ui));

    let page = Frame::new().inner_margin(Margin { left: 22, right: 12, top: 12, bottom: 0 });
    egui::CentralPanel::default().frame(page).show(ui, |ui| {
        window::buttons(ui);
        let title = TABS.iter().find(|(tab, ..)| *tab == app.tab).map_or("", |(_, name, _)| name);
        ui.add(Label::new(RichText::new(title).heading()).selectable(false));
        ui.add_space(6.0);
        egui::ScrollArea::vertical().id_salt(title).auto_shrink(false).show(ui, |ui| {
            Frame::new().inner_margin(Margin { left: 0, right: 10, top: 0, bottom: 20 }).show(ui, |ui| page_body(app, ui));
        });
    });
    notice(app, ui);
    window::outline(ui);
}

fn page_body(app: &mut App, ui: &mut Ui) {
    match app.tab {
        Tab::Connect => connect::show(app, ui),
        Tab::Log => log::show(app, ui),
        _ if app.status() != Status::Connected => {
            card(ui, |ui| {
                ui.add_space(26.0);
                ui.vertical_centered(|ui| {
                    ui.add(icon(icons::LINK, 30.0, TEXT_DIM));
                    ui.add_space(10.0);
                    ui.label(RichText::new("Not connected").font(semibold(17.0)));
                    ui.add_space(4.0);
                    ui.label(RichText::new("Start Gorilla Tag, then inject from the Connect tab.").color(TEXT_DIM));
                    ui.add_space(14.0);
                    if primary_button(ui, true, "Go to Connect").clicked() {
                        app.tab = Tab::Connect;
                    }
                });
                ui.add_space(26.0);
            });
        }
        Tab::Dashboard => dashboard::show(app, ui),
        Tab::Visuals => visuals::show(app, ui),
        Tab::Room => room::show(app, ui),
    }
}

fn sidebar(app: &mut App, ui: &mut Ui) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.add_space(4.0);
        ui.add(egui::Image::new(&app.logo).fit_to_exact_size(vec2(26.0, 26.0)));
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
    ui.painter().rect_filled(rect, 9.0, Color32::from_white_alpha(egui::lerp(hover..=26.0, on) as u8));
    if response.has_focus() {
        ui.painter().rect_stroke(rect, 9.0, Stroke::new(2.0, ACCENT), egui::StrokeKind::Inside);
    }
    let y = rect.center().y;
    let tint = if selected { Color32::from_rgb(90, 172, 255) } else { TEXT };
    ui.painter().text(pos2(rect.left() + 20.0, y + 1.5), Align2::CENTER_CENTER, symbol, icon_font(16.0), tint);
    let font = if selected { semibold(14.0) } else { FontId::proportional(14.0) };
    ui.painter().text(pos2(rect.left() + 38.0, y), Align2::LEFT_CENTER, name, font, TEXT);
    response.clicked()
}

/// A message that floats over the bottom of the page for a few seconds.
fn notice(app: &App, ui: &Ui) {
    let Some((_, error, text)) = &app.notice else { return };
    let (symbol, color) = if *error { (icons::WARNING, ERROR) } else { (icons::CHECK, GOOD) };
    let max = (ui.ctx().content_rect().width() - SIDEBAR_WIDTH - 110.0).min(460.0);
    egui::Area::new(egui::Id::unique("notice"))
        .anchor(Align2::CENTER_BOTTOM, vec2(SIDEBAR_WIDTH / 2.0, -18.0))
        .interactable(false)
        .show(ui.ctx(), |ui| {
            Frame::new()
                .fill(Color32::from_rgb(52, 52, 59))
                .stroke(Stroke::new(1.0, Color32::from_white_alpha(28)))
                .corner_radius(CornerRadius::same(18))
                .shadow(Shadow { offset: [0, 6], blur: 22, spread: 0, color: Color32::from_black_alpha(130) })
                .inner_margin(Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(icon(symbol, 15.0, color));
                        let galley = ui.painter().layout(text.clone(), FontId::proportional(14.0), TEXT, max);
                        ui.add(Label::new(galley).selectable(false));
                    });
                });
        });
}

pub fn status_text(status: &Status) -> (Color32, &'static str) {
    match status {
        Status::NoGame => (Color32::GRAY, "Game not running"),
        Status::Looking => (WARN, "Checking the game"),
        Status::Ready => (WARN, "Ready to inject"),
        Status::Injecting => (WARN, "Injecting"),
        Status::WaitingForAgent => (WARN, "Waiting for the agent"),
        Status::Connected => (GOOD, "Connected"),
    }
}

/// Draws a card of controls, greyed out with the reason if its feature is unavailable.
pub fn section(app: &mut App, ui: &mut Ui, feature: &str, title: &str, body: impl FnOnce(&mut App, &mut Ui)) {
    caption(ui, title);
    let reason = app.unavailable(feature).map(str::to_owned);
    if let Some(reason) = &reason {
        warning(ui, format!("Not available with this game version: {reason}"));
    }
    ui.add_enabled_ui(reason.is_none(), |ui| card(ui, |ui| body(app, ui)));
}
