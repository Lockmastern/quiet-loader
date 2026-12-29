//! Settings kept in %APPDATA%\QuietLoader\settings.json.
use protocol::Weather;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Send the saved visual settings and modules when the agent connects.
    pub reapply: bool,
    /// Load the menu as soon as the game is found.
    pub auto_load: bool,
    pub fps_cap: Option<i32>,
    pub render_scale: Option<f32>,
    pub quality: Option<i32>,
    pub time: Option<i32>,
    pub weather: Weather,
    pub rooms: Vec<String>,
    /// Y opens the menu in the game.
    pub game_menu: bool,
    /// F8 switches every module off.
    pub panic_key: bool,
    /// Hide names and room codes.
    pub streamer: bool,
    pub on_top: bool,
    pub start_minimized: bool,
    /// Cards in the game, with the menu closed.
    pub notices: bool,
    /// Top right, top left, bottom right, bottom left.
    pub notice_corner: u8,
    pub notice_seconds: f32,
    pub notice_sound: bool,
    pub presets: [Option<Preset>; 3],
    /// Values of the modules that are on.
    pub modules: BTreeMap<String, f32>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            reapply: true,
            auto_load: true,
            fps_cap: None,
            render_scale: None,
            quality: None,
            time: None,
            weather: Weather::Default,
            rooms: Vec::new(),
            game_menu: true,
            panic_key: false,
            streamer: false,
            on_top: false,
            start_minimized: false,
            notices: true,
            notice_corner: 0,
            notice_seconds: 5.0,
            notice_sound: false,
            presets: Default::default(),
            modules: BTreeMap::new(),
        }
    }
}

/// Everything that changes the game, saved to be used again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub fps_cap: Option<i32>,
    pub render_scale: Option<f32>,
    pub quality: Option<i32>,
    pub time: Option<i32>,
    pub weather: Weather,
    pub modules: BTreeMap<String, f32>,
}

impl Settings {
    pub fn preset(&self) -> Preset {
        Preset {
            fps_cap: self.fps_cap,
            render_scale: self.render_scale,
            quality: self.quality,
            time: self.time,
            weather: self.weather,
            modules: self.modules.clone(),
        }
    }

    pub fn use_preset(&mut self, preset: Preset) {
        self.fps_cap = preset.fps_cap;
        self.render_scale = preset.render_scale;
        self.quality = preset.quality;
        self.time = preset.time;
        self.weather = preset.weather;
        self.modules = preset.modules;
    }
}

const FOLDER: &str = "QuietLoader";

pub fn default_path() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join(FOLDER).join("settings.json"))
}

/// A damaged file is kept as `settings.json.bad` and defaults are used.
pub fn load(path: &Path) -> Settings {
    let Ok(text) = std::fs::read_to_string(path) else { return Settings::default() };
    let mut settings: Settings = serde_json::from_str(&text).unwrap_or_else(|_| {
        let _ = std::fs::rename(path, path.with_extension("json.bad"));
        Settings::default()
    });
    // Up to 0.1.5, ESP was only boxes. They are the first type now.
    if settings.modules.remove("player_boxes").is_some() {
        settings.modules.entry("esp".into()).or_insert(0.0);
    }
    settings
}

pub fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let temp = path.with_extension("json.tmp");
    std::fs::write(&temp, serde_json::to_string_pretty(settings)?)?;
    std::fs::rename(temp, path)
}

/// Deletes the settings folder with everything in it.
pub fn clean(path: &Path) -> std::io::Result<()> {
    let folder = path.parent().filter(|dir| dir.file_name().is_some_and(|name| name == FOLDER));
    let folder = folder.ok_or_else(|| std::io::Error::other("not Quiet Loader's folder"))?;
    match std::fs::remove_dir_all(folder) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_damaged_file() {
        let dir = std::env::temp_dir().join(format!("quiet-loader-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        let settings = Settings { fps_cap: Some(120), rooms: vec!["ABC".into()], ..Default::default() };
        save(&path, &settings).unwrap();
        assert_eq!(load(&path), settings);
        std::fs::write(&path, r#"{"fps_cap":60}"#).unwrap();
        assert_eq!(load(&path), Settings { fps_cap: Some(60), ..Default::default() });
        assert!(load(&path).game_menu && !load(&path).panic_key, "files from before 0.1.9");
        let old = load(&path);
        assert!(old.notices && !old.start_minimized && old.presets == [None, None, None], "files from before 0.2.0");
        std::fs::write(&path, r#"{"modules":{"player_boxes":1.0}}"#).unwrap();
        assert_eq!(load(&path).modules, [("esp".to_string(), 0.0)].into());
        std::fs::write(&path, "{broken").unwrap();
        assert_eq!(load(&path), Settings::default());
        assert!(dir.join("settings.json.bad").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn clean_deletes_only_its_own_folder() {
        let dir = std::env::temp_dir().join(format!("quiet-loader-clean-{}", std::process::id()));
        let own = dir.join(FOLDER).join("settings.json");
        let other = dir.join("Other").join("settings.json");
        save(&own, &Settings::default()).unwrap();
        std::fs::write(own.with_extension("json.bad"), "").unwrap();
        save(&other, &Settings::default()).unwrap();
        clean(&own).unwrap();
        assert!(!dir.join(FOLDER).exists());
        clean(&own).unwrap();
        assert!(clean(&other).is_err() && other.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
