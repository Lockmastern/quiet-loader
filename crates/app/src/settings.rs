//! Settings kept in %APPDATA%\QuietLoader\settings.json.
use crate::themes::Theme;
use protocol::{ToggleBind, Weather};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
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
    /// The master tab's own time and weather, kept apart from the local sky above.
    pub master_time: Option<i32>,
    pub master_weather: Weather,
    /// The master tab's tag rules: players needed for infection, and seconds between tags.
    pub master_players: i32,
    pub master_cooldown: f32,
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
    /// 0 is silent. The same goes for the other volumes.
    pub notice_volume: f32,
    pub startup_volume: f32,
    pub tab_volume: f32,
    pub click_volume: f32,
    /// A chosen file in the `sounds` folder for each slot: startup, tabs, clicks, notifications.
    /// `None` keeps the built-in sound. The notification one is also sent to the game.
    pub sound_files: [Option<String>; 4],
    /// The stick scrolls the menu in the game.
    pub stick_scroll: bool,
    /// How far the stick has to move first, up to 1.
    pub dead_zone: f32,
    /// 1 is the normal size of the menu in the game.
    pub menu_size: f32,
    pub theme: Theme,
    /// For the menu in the game. `None` uses the same one.
    pub game_theme: Option<Theme>,
    /// The user's own.
    pub themes: Vec<Theme>,
    pub configs: Vec<Config>,
    /// Only read, from 0.2.0.
    #[serde(skip_serializing)]
    pub presets: Vec<Option<Config>>,
    #[serde(skip_serializing)]
    pub notice_sound: bool,
    /// The output device for the soundboard and music player. `None` is the system default.
    pub audio_device: Option<String>,
    pub music_folder: Option<String>,
    pub soundboard_volume: f32,
    pub music_volume: f32,
    /// Values of the modules that are on.
    pub modules: BTreeMap<String, f32>,
    /// The value each module had when it was last switched off, for the next time.
    pub last_values: BTreeMap<String, f32>,
    /// Buttons other than the usual ones, by the id of what they do: keyboard and mouse, then controllers.
    pub keys: BTreeMap<String, String>,
    pub hands: BTreeMap<String, String>,
    /// Buttons that switch a module on and off.
    pub toggles: BTreeMap<String, ToggleBind>,
    /// What the color cycle fades through, up to `MAX_CYCLE`.
    pub cycle: Vec<[f32; 3]>,
    /// Ask GitHub for a newer version once a day.
    pub check_updates: bool,
    /// When it last answered, in seconds since 1970, and with what.
    pub update_asked: u64,
    pub newest: String,
    /// Friends in the overlays.
    pub friend_color: [u8; 3],
    /// Say when a friend leaves the room.
    pub tell_left: bool,
    /// Run the mod checks on everyone who joins.
    pub auto_check: bool,
    /// Lets other mod checkers see that you have one.
    pub advertise: bool,
    /// Modules with a star.
    pub favorites: BTreeSet<String>,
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
            master_time: None,
            master_weather: Weather::Default,
            master_players: 4,
            master_cooldown: 5.0,
            rooms: Vec::new(),
            game_menu: true,
            panic_key: false,
            streamer: false,
            on_top: false,
            start_minimized: false,
            notices: true,
            notice_corner: 0,
            notice_seconds: 5.0,
            notice_volume: 0.0,
            startup_volume: 1.0,
            tab_volume: 1.0,
            click_volume: 0.7,
            sound_files: [None, None, None, None],
            stick_scroll: true,
            dead_zone: 0.35,
            menu_size: 1.0,
            theme: Theme::default(),
            game_theme: None,
            themes: Vec::new(),
            configs: Vec::new(),
            presets: Vec::new(),
            notice_sound: false,
            audio_device: None,
            music_folder: None,
            soundboard_volume: 1.0,
            music_volume: 0.7,
            modules: BTreeMap::new(),
            last_values: BTreeMap::new(),
            keys: BTreeMap::new(),
            hands: BTreeMap::new(),
            toggles: BTreeMap::new(),
            cycle: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            check_updates: true,
            update_asked: 0,
            newest: String::new(),
            friend_color: [255, 90, 200],
            tell_left: false,
            auto_check: false,
            advertise: false,
            favorites: BTreeSet::new(),
        }
    }
}

/// Everything that changes the game and the looks, saved to be used again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub name: String,
    pub fps_cap: Option<i32>,
    pub render_scale: Option<f32>,
    pub quality: Option<i32>,
    pub time: Option<i32>,
    pub weather: Weather,
    pub modules: BTreeMap<String, f32>,
    /// `None` leaves the looks alone. Configs from 0.2.0 have none.
    pub theme: Option<Theme>,
    pub game_theme: Option<Theme>,
}

impl Settings {
    /// How everything is now.
    pub fn config(&self, name: String) -> Config {
        Config {
            name,
            fps_cap: self.fps_cap,
            render_scale: self.render_scale,
            quality: self.quality,
            time: self.time,
            weather: self.weather,
            modules: self.modules.clone(),
            theme: Some(self.theme.clone()),
            game_theme: self.game_theme.clone(),
        }
    }

    pub fn use_config(&mut self, config: Config) {
        self.fps_cap = config.fps_cap;
        self.render_scale = config.render_scale;
        self.quality = config.quality;
        self.time = config.time;
        self.weather = config.weather;
        self.modules = config.modules;
        if let Some(theme) = config.theme {
            self.theme = self.newest(theme);
            self.game_theme = config.game_theme.map(|theme| self.newest(theme));
        }
    }

    pub fn free_config_name(&self) -> String {
        let taken = |name: &String| self.configs.iter().any(|c| c.name == *name);
        (1..).map(|i| format!("Config {i}")).find(|name| !taken(name)).expect("numbers do not run out")
    }

    /// The user may have changed a theme since a config was saved, or deleted it, which brings it back.
    fn newest(&mut self, theme: Theme) -> Theme {
        if let Some(known) = self.themes.iter().find(|t| t.is(&theme)) {
            return known.clone();
        }
        if theme.id != 0 {
            self.themes.push(theme.clone());
        }
        theme
    }

    pub fn theme_for(&self, in_game: bool) -> &Theme {
        self.game_theme.as_ref().filter(|_| in_game).unwrap_or(&self.theme)
    }

    /// Makes a copy of the theme in use that can be changed, and uses it.
    pub fn new_theme(&mut self) {
        let saved = self.configs.iter().flat_map(|c| c.theme.iter().chain(&c.game_theme));
        let last = self.themes.iter().chain(saved).chain([&self.theme]).map(|t| t.id).max().unwrap_or(0);
        self.theme = self.theme.copy(last + 1);
        self.themes.push(self.theme.clone());
    }

    /// Changes one of the user's own themes everywhere it is used.
    pub fn edit_theme(&mut self, theme: Theme) {
        let used = [&mut self.theme].into_iter().chain(&mut self.game_theme).chain(&mut self.themes);
        used.filter(|t| t.is(&theme)).for_each(|t| t.clone_from(&theme));
    }

    pub fn delete_theme(&mut self, theme: &Theme) {
        self.themes.retain(|t| !t.is(theme));
        self.game_theme.take_if(|t| t.is(theme));
        if self.theme.is(theme) {
            self.theme = Theme::default();
        }
    }
}

pub const MAX_CYCLE: usize = 4;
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
    // Up to 0.5.2, the griddy stood alone. It is the first dance now.
    let configs = settings.configs.iter_mut().map(|c| &mut c.modules);
    for values in configs.chain([&mut settings.modules, &mut settings.last_values]) {
        if values.remove("griddy").is_some() {
            values.entry("dance".into()).or_insert(0.0);
        }
    }
    if settings.favorites.remove("griddy") {
        settings.favorites.insert("dance".into());
    }
    if let Some(toggle) = settings.toggles.remove("griddy") {
        settings.toggles.entry("dance".into()).or_insert(toggle);
    }
    // 0.2.0 had three presets without names, and one volume for notifications.
    for (i, preset) in std::mem::take(&mut settings.presets).into_iter().enumerate() {
        settings.configs.extend(preset.map(|p| Config { name: format!("Preset {}", i + 1), ..p }));
    }
    if std::mem::take(&mut settings.notice_sound) {
        settings.notice_volume = 0.7;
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
        assert_eq!(load(&path).sound_files, [None, None, None, None], "no custom sounds in old files");
        assert!(load(&path).favorites.is_empty(), "files from before 0.6.0");
        let old = load(&path);
        assert!(old.notices && !old.start_minimized && old.configs.is_empty(), "files from before 0.2.0");
        let presets = r#"{"notice_sound":true,"presets":[null,{"fps_cap":90,"modules":{"fly":10.0}},null]}"#;
        std::fs::write(&path, presets).unwrap();
        let old = load(&path);
        assert_eq!((old.configs.len(), old.configs[0].name.as_str(), old.configs[0].fps_cap), (1, "Preset 2", Some(90)));
        assert!(old.configs[0].theme.is_none() && old.notice_volume > 0.0);
        save(&path, &old).unwrap();
        assert_eq!(load(&path), old, "converted once");
        std::fs::write(&path, r#"{"modules":{"player_boxes":1.0}}"#).unwrap();
        assert_eq!(load(&path).modules, [("esp".to_string(), 0.0)].into());
        let griddy = r#"{"modules":{"griddy":1.0},"favorites":["griddy"],"toggles":{"griddy":{"key":"H"}},"configs":[{"name":"A","modules":{"griddy":1.0}}]}"#;
        std::fs::write(&path, griddy).unwrap();
        let old = load(&path);
        assert_eq!((old.modules.get("dance"), old.configs[0].modules.get("dance")), (Some(&0.0), Some(&0.0)));
        assert!(old.favorites.contains("dance") && old.toggles["dance"].key == "H" && !old.modules.contains_key("griddy"));
        std::fs::write(&path, "{broken").unwrap();
        assert_eq!(load(&path), Settings::default());
        assert!(dir.join("settings.json.bad").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn own_themes() {
        let mut s = Settings::default();
        s.new_theme();
        s.new_theme();
        assert_eq!((s.theme.id, s.themes.len()), (2, 2));
        s.game_theme = Some(s.themes[0].clone());
        s.modules.insert("fly".into(), 10.0);
        let config = s.config("A".into());
        s.configs.push(config.clone());
        s.edit_theme(Theme { accent: [1, 2, 3], ..s.themes[0].clone() });
        assert_eq!((s.theme_for(true).accent, s.theme_for(false).accent), ([1, 2, 3], Theme::default().accent));
        s.use_config(config.clone());
        assert_eq!(s.theme_for(true).accent, [1, 2, 3], "the newest colors");
        for theme in s.themes.clone() {
            s.delete_theme(&theme);
        }
        assert_eq!((&s.theme, s.game_theme.is_none(), s.themes.len()), (&Theme::default(), true, 0));
        s.new_theme();
        assert_eq!(s.theme.id, 3, "numbers in saved configs are taken");
        s.use_config(config);
        assert_eq!((s.theme.id, s.themes.len()), (2, 3), "the config brings its themes back");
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
