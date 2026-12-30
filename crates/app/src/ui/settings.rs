//! The Settings tab: how Quiet Loader itself behaves. Works without the game.
use super::visuals::{self, pick};
use super::widgets::{button, caption, card, divider, footnote, pages, row, slider, toggle};
use super::{configs, looks, sound};
use crate::app::App;
use egui::{Response, Ui};
use protocol::NoticeKind;

type Page = (&'static str, fn(&mut App, &mut Ui));
const PAGES: [Page; 6] = [
    ("General", general),
    ("Configs", configs::show),
    ("Theme", looks::show),
    ("Sounds", sounds),
    ("Menu", menu),
    ("Notifications", notices),
];

pub fn show(app: &mut App, ui: &mut Ui) {
    pages(ui, &PAGES.map(|(name, _)| name), &mut app.settings_page);
    PAGES[app.settings_page].1(app, ui);
}

fn general(app: &mut App, ui: &mut Ui) {
    update(app, ui);
    let s = &mut app.settings;
    caption(ui, "Starting");
    card(ui, |ui| {
        let about = "As soon as Gorilla Tag is found";
        row(ui, "Load automatically", about, |ui| toggle(ui, &mut s.auto_load, "Load automatically"));
        divider(ui);
        let about = "Every tab. Applied again whenever I connect";
        row(ui, "Remember these settings", about, |ui| toggle(ui, &mut s.reapply, "Remember these settings"));
        divider(ui);
        let about = "Asks GitHub once a day. Sends nothing about you and downloads nothing";
        row(ui, "Tell me about new versions", about, |ui| toggle(ui, &mut s.check_updates, "Tell me about new versions"));
    });
    ui.add_space(12.0);
    caption(ui, "Privacy");
    card(ui, |ui| {
        let about = "F8 switches every module off and minimizes this window";
        row(ui, "Panic key", about, |ui| toggle(ui, &mut s.panic_key, "Panic key"));
        divider(ui);
        let about = "Hides player names and room codes in this window, the in-game menu and notifications";
        row(ui, "Streamer mode", about, |ui| toggle(ui, &mut s.streamer, "Streamer mode"));
    });
}

/// Says that there is a newer version. Draws nothing otherwise.
pub fn update(app: &mut App, ui: &mut Ui) {
    let Some(version) = app.newer() else { return };
    let title = format!("Quiet Loader {version} is out");
    let about = format!("You have {}. Get it on GitHub", env!("CARGO_PKG_VERSION"));
    let open = card(ui, |ui| row(ui, &title, &about, |ui| button(ui, true, "Open page").clicked()));
    ui.add_space(12.0);
    if open {
        app.open_update_page();
    }
}

fn menu(app: &mut App, ui: &mut Ui) {
    let s = &mut app.settings;
    caption(ui, "Menu in the game");
    card(ui, |ui| {
        let about = "Press Y for this window inside the game. Point with your right hand, click with the trigger";
        row(ui, "In-game menu", about, |ui| toggle(ui, &mut s.game_menu, "In-game menu"));
        divider(ui);
        percent(ui, "Size", "", &mut s.menu_size, 60.0..=140.0);
        divider(ui);
        let about = "You can also hold the trigger and drag the page, or use the arrows at the top right";
        row(ui, "Scroll with the stick", about, |ui| toggle(ui, &mut s.stick_scroll, "Scroll with the stick"));
        if s.stick_scroll {
            divider(ui);
            percent(ui, "Dead zone", "How far the stick has to move first. Raise it if the page moves by itself", &mut s.dead_zone, 10.0..=90.0);
        }
    });
    ui.add_space(12.0);
    caption(ui, "This window");
    card(ui, |ui| {
        row(ui, "Always on top", "Keeps this window above the game", |ui| toggle(ui, &mut s.on_top, "Always on top"));
        divider(ui);
        row(ui, "Start minimized", "Opens in the taskbar", |ui| toggle(ui, &mut s.start_minimized, "Start minimized"));
    });
}

fn percent(ui: &mut Ui, name: &str, about: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) -> Response {
    row(ui, name, about, |ui| {
        let mut shown = (*value * 100.0).round();
        let edit = slider(ui, &mut shown, range, 1.0, "%");
        if edit.changed() {
            *value = shown / 100.0;
        }
        edit
    })
}

fn sounds(app: &mut App, ui: &mut Ui) {
    caption(ui, "Sounds");
    let mut hear: Option<fn()> = None;
    let mut toast = false;
    card(ui, |ui| {
        let s = &mut app.settings;
        for (i, (name, value, sound)) in [
            ("Startup", &mut s.startup_volume, sound::startup as fn()),
            ("Tabs", &mut s.tab_volume, sound::tab),
            ("Clicks", &mut s.click_volume, sound::click),
        ]
        .into_iter()
        .enumerate()
        {
            if i > 0 {
                divider(ui);
            }
            if visuals::finished(&percent(ui, name, "", value, 0.0..=100.0)) {
                hear = Some(sound);
            }
        }
        divider(ui);
        let about = "Played by the game, with each one";
        toast = visuals::finished(&percent(ui, "Notifications", about, &mut s.notice_volume, 0.0..=100.0));
    });
    ui.add_space(12.0);
    caption(ui, "Your own sounds");
    let files = sound::list_files();
    card(ui, |ui| {
        for (slot, name) in ["Startup", "Tabs", "Clicks", "Notifications"].into_iter().enumerate() {
            let chosen = &mut app.settings.sound_files[slot];
            let mut entries = vec![(None, "Default".to_owned())];
            entries.extend(files.iter().enumerate().map(|(i, file)| (Some(i), file.clone())));
            // A file that is gone keeps its name, so it works again once it is back.
            let current = chosen.as_ref().map(|c| files.iter().position(|f| f == c).unwrap_or(usize::MAX));
            if let (Some(usize::MAX), Some(gone)) = (current, &chosen) {
                entries.push((Some(usize::MAX), format!("{gone} (missing)")));
            }
            if let Some(new) = row(ui, name, "", |ui| pick(ui, name, current, entries)) {
                if new != Some(usize::MAX) {
                    *chosen = new.map(|i| files[i].clone());
                }
            }
            divider(ui);
        }
        row(ui, "Sounds folder", "Put any audio files here, then pick them above", |ui| {
            if button(ui, true, "Open").clicked() {
                let folder = sound::sounds_dir();
                let opened = std::fs::create_dir_all(&folder)
                    .and_then(|()| std::process::Command::new("explorer").arg(&folder).spawn());
                if let Err(e) = opened {
                    app.notify(true, format!("Could not open the sounds folder: {e}"));
                }
            }
        });
    });
    footnote(ui, "Notifications use the first 3 seconds, and only you hear them. The others use the first 10.");
    if let Some(sound) = hear {
        sound::set_volumes(&app.settings);
        sound();
    }
    if toast {
        app.toast(NoticeKind::Info, TRY);
    }
}

const TRY: &str = "Notifications look like this";

fn notices(app: &mut App, ui: &mut Ui) {
    caption(ui, "In-game notifications");
    let before = app.settings.clone();
    let mut finished = false;
    card(ui, |ui| {
        let about = "Joins, tags, modules and errors, without opening the menu. Only you see them";
        row(ui, "Show notifications", about, |ui| toggle(ui, &mut app.settings.notices, "Show notifications"));
        if !app.settings.notices {
            return;
        }
        divider(ui);
        row(ui, "Corner", "", |ui| {
            let corners = ["Top right", "Top left", "Bottom right", "Bottom left"];
            let entries = corners.iter().enumerate().map(|(i, name)| (i as u8, name.to_string())).collect();
            if let Some(corner) = pick(ui, "notice corner", app.settings.notice_corner, entries) {
                app.settings.notice_corner = corner;
            }
        });
        divider(ui);
        row(ui, "How long they stay", "", |ui| {
            let edit = slider(ui, &mut app.settings.notice_seconds, 2.0..=15.0, 1.0, " s");
            finished = visuals::finished(&edit);
        });
    });
    let now = &app.settings;
    let changed = now.notices != before.notices
        || now.notice_corner != before.notice_corner;
    // Shows what the change looks like.
    if changed || finished {
        app.toast(NoticeKind::Info, TRY);
    }
}
