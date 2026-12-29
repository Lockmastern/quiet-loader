//! The Audio page in Misc: pick an output device, a soundboard folder, and a music player. The
//! sound is played by `crate::audio`. Point the device at a virtual audio cable set as the game's
//! microphone and your friends hear it; leave it on the default and only you do.
use super::visuals::{finished, pick};
use super::widgets::{button, caption, card, divider, empty, footnote, primary_button, row, slider};
use crate::app::App;
use crate::audio;
use egui::{vec2, Margin, RichText, TextEdit, Ui};
use std::path::{Path, PathBuf};

pub fn show(app: &mut App, ui: &mut Ui) {
    device(app, ui);
    ui.add_space(12.0);
    soundboard(app, ui);
    ui.add_space(12.0);
    music(app, ui);
    footnote(ui, "To send sound into the game, install a virtual audio cable, set it as Gorilla Tag's microphone, and pick it as the device above. Otherwise only you hear it.");
}

fn device(app: &mut App, ui: &mut Ui) {
    caption(ui, "Output device");
    card(ui, |ui| {
        let devices = audio::output_devices();
        let current = app
            .settings
            .audio_device
            .as_ref()
            .and_then(|name| devices.iter().position(|d| d == name))
            .unwrap_or(0);
        let entries: Vec<(usize, String)> = devices.iter().cloned().enumerate().collect();
        row(ui, "Play through", "", |ui| {
            if let Some(i) = pick(ui, "audio_device", current, entries) {
                app.settings.audio_device = (i != 0).then(|| devices[i].clone());
                audio::set_device(app.settings.audio_device.clone());
            }
        });
    });
}

fn soundboard(app: &mut App, ui: &mut Ui) {
    caption(ui, "Soundboard");
    let folder = board_folder();
    let clips = tracks(&folder);
    card(ui, |ui| {
        if clips.is_empty() {
            empty(ui, "No clips yet. Drop .wav or .mp3 files in the folder below.");
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for clip in &clips {
                    let name = clip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                    if button(ui, true, &name).clicked() {
                        audio::play_clip(clip.clone(), app.settings.soundboard_volume);
                    }
                }
            });
        }
        divider(ui);
        if finished(&percent(ui, "Volume", &mut app.settings.soundboard_volume)) {}
    });
    footnote(ui, format!("Folder: {}", folder.display()));
}

fn music(app: &mut App, ui: &mut Ui) {
    caption(ui, "Music player");
    let status = audio::status();
    card(ui, |ui| {
        let mut text = app.settings.music_folder.clone().unwrap_or_default();
        row(ui, "Folder", "", |ui| {
            let edit = ui.add(
                TextEdit::singleline(&mut text)
                    .hint_text(RichText::new("Path to a folder of songs").color(super::theme::look().text_dim))
                    .margin(Margin::symmetric(10, 6))
                    .min_size(vec2(0.0, 30.0))
                    .desired_width(220.0),
            );
            super::widgets::field_edge(ui, &edit);
        });
        app.settings.music_folder = (!text.trim().is_empty()).then(|| text.trim().to_owned());

        divider(ui);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let songs = app.settings.music_folder.as_ref().map(|f| tracks(Path::new(f))).unwrap_or_default();
            if primary_button(ui, !songs.is_empty(), "Play").clicked() {
                audio::play_folder(songs, app.settings.music_volume);
            }
            if button(ui, status.track.is_some(), if status.paused { "Resume" } else { "Pause" }).clicked() {
                audio::pause();
            }
            if button(ui, status.track.is_some(), "Next").clicked() {
                audio::next();
            }
            if button(ui, status.track.is_some(), "Stop").clicked() {
                audio::stop();
            }
        });
        divider(ui);
        if finished(&percent(ui, "Volume", &mut app.settings.music_volume)) {
            audio::set_volume(app.settings.music_volume);
        }
    });
    match &status.track {
        Some(track) => ui.label(format!("{} {}", if status.paused { "Paused:" } else { "Now playing:" }, track)),
        None => ui.label(RichText::new("Nothing playing").color(super::theme::look().text_dim)),
    };
}

/// A 0..1 volume slider shown as a percentage.
fn percent(ui: &mut Ui, name: &str, value: &mut f32) -> egui::Response {
    let mut shown = *value * 100.0;
    let response = row(ui, name, "", |ui| slider(ui, &mut shown, 0.0..=100.0, 1.0, "%"));
    *value = shown / 100.0;
    response
}

fn board_folder() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("sounds").join("board")
}

/// The playable files in a folder, sorted by name. Missing folders give nothing.
fn tracks(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            matches!(
                path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
                Some("wav" | "mp3" | "m4a" | "ogg" | "flac" | "wma")
            )
        })
        .collect();
    files.sort();
    files
}
