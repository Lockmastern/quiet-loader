//! Application state: scanning, injecting, and the link to the agent.
use crate::audio::{self, Decoded};
use crate::checks;
use crate::hotkey::Hotkey;
use crate::ipc::{Event, Session};
use crate::players::{self, Players};
use crate::remove;
use crate::settings::{self, Config, Settings};
use crate::friends::{self, Found};
use crate::{ui, update};
use injector::process::Scan;
use protocol::{Friend, Command, Envelope, Finding, Hello, Message, NoticeKind, Player, Signature, State, Weather, PROTOCOL_VERSION};
use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Duration, Instant, SystemTime};

const JOIN: &str = "Join room";
pub const REPORT: &str = "Report";
const EMBEDDED_AGENT: &[u8] = include_bytes!(env!("QUIET_AGENT_DLL"));

/// The agent to inject. For quick testing, a loose `QuietAgent.dll` next to the exe, or the path
/// in the `QUIET_AGENT_DLL` environment variable, is used instead of the embedded copy, so the
/// agent can be rebuilt on its own. The normal build ships only the embedded one.
fn agent_dll() -> (Cow<'static, [u8]>, Option<PathBuf>) {
    let from_env = std::env::var_os("QUIET_AGENT_DLL").map(PathBuf::from);
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("QuietAgent.dll")));
    for path in from_env.into_iter().chain(beside) {
        if path.is_file() {
            if let Ok(bytes) = std::fs::read(&path) {
                return (Cow::Owned(bytes), Some(path));
            }
        }
    }
    (Cow::Borrowed(EMBEDDED_AGENT), None)
}
const SCAN_EVERY: Duration = Duration::from_secs(2);
/// How long to look for an agent from an earlier run before offering Load.
const LOOK_FOR: Duration = Duration::from_secs(2);
/// The name check and connecting take a few seconds.
const JOIN_TIMEOUT: Duration = Duration::from_secs(15);
/// The agent cannot answer while the game is still loading.
const ANSWER_TIMEOUT: Duration = Duration::from_secs(90);
/// Loading into a game that has only just started could crash it.
const GAME_START: Duration = Duration::from_secs(15);
/// A little longer than the agent waits.
const LISTEN_FOR: Duration = Duration::from_secs(16);
const PLAYERS: &str = "players.json";
/// A player who just joined has not shared everything yet.
const CHECK_AFTER: Duration = Duration::from_secs(3);
const LOOK_EVERY: Duration = Duration::from_secs(2);
const MENU_EVERY: Duration = Duration::from_millis(150);
const AUTO_TRIES: u32 = 3;
const AUTO_RETRY: Duration = Duration::from_secs(10);
/// How long the game gets to put its settings back before Quiet Loader deletes itself.
const UNLOAD_WAIT: Duration = Duration::from_secs(2);
/// How long settings have to stay the same to be saved while a mouse button is down.
const SAVE_AFTER: Duration = Duration::from_secs(1);
const MAX_LOG: usize = 500;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Dashboard,
    Mods,
    Movement,
    Visuals,
    Room,
    Info,
    Advantage,
    Master,
    Fun,
    Stealth,
    Misc,
    Keybinds,
    Settings,
    Log,
    Computer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    NoGame,
    Looking,
    Ready,
    Injecting,
    WaitingForAgent,
    Connected,
}

/// What a button is chosen for, by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// Something a module does while the button is down.
    Use(String),
    /// Switching a module on and off.
    Toggle(String),
}

/// The user's own list for the mod check.
#[derive(Default)]
struct CheckList {
    list: Vec<Signature>,
    /// When the file was last changed, and when we last looked.
    changed: Option<SystemTime>,
    looked: Option<Instant>,
    sent: Option<Command>,
}

/// What the Stealth tab can delete.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Removal {
    Clean,
    Destroy,
}

/// One point of the graphs.
pub struct Sample {
    pub at: Instant,
    pub fps: f32,
    pub ping: Option<f32>,
}

/// How far back the graphs go.
pub const HISTORY: Duration = Duration::from_secs(300);
const SAMPLE_EVERY: Duration = Duration::from_secs(1);
const UPDATE_EVERY: u64 = 24 * 60 * 60;

pub struct LogLine {
    pub at: Duration,
    pub error: bool,
    pub text: String,
}

enum InjectEvent {
    Progress(String),
    Done(Result<(), String>),
}

/// One report of where the user points at the menu in the game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointer {
    /// In pixels of the picture.
    pub at: Option<(f32, f32)>,
    pub down: bool,
    pub scroll: f32,
}

/// The menu inside the game. The window that draws it takes the input.
#[derive(Default)]
pub struct GameMenu {
    pub open: bool,
    pub input: Vec<Pointer>,
}

pub struct App {
    pub tab: Tab,
    pub settings: Settings,
    pub scan: Result<Scan, String>,
    pub hello: Option<Hello>,
    pub state: State,
    /// How loud each player is right now. Silent players are left out.
    pub voices: HashMap<i32, f32>,
    /// Mod-check results per player, kept until the room changes.
    pub checks: HashMap<i32, Vec<Finding>>,
    /// Players whose user ID is shown in the Info tab.
    pub revealed: HashSet<i32>,
    /// Notes and the last rooms, and how they are in the file.
    /// FPS and ping of the last minutes, the newest last.
    pub history: VecDeque<Sample>,
    /// Waits for GitHub. Asked only once per start.
    update: Option<Receiver<Option<String>>>,
    update_asked: bool,
    pub players: Players,
    players_saved: Players,
    /// Players to check on their own, once their game had time to share everything.
    check_later: Vec<(i32, Instant)>,
    /// Checks the user did not ask for. They speak up only if they find something.
    checking: HashSet<i32>,
    check_list: CheckList,
    /// The color just picked, until the game reports it back.
    pub color_edit: Option<[f32; 3]>,
    /// Sound files being decoded, with the slot each is for.
    sound_decode: Vec<(usize, Receiver<Option<Decoded>>)>,
    /// The chosen sound per slot as last loaded, so a change is noticed.
    sounds_synced: [Option<String>; 4],
    pub log: VecDeque<LogLine>,
    pub notice: Option<(Instant, bool, String)>,
    pub room_input: String,
    /// The button in the Stealth tab that is asking whether you are sure.
    pub confirm: Option<Removal>,
    pub game_menu: GameMenu,
    menu_sent: Option<(Command, Instant)>,
    /// The open page of these tabs.
    pub misc: usize,
    pub mods_page: usize,
    pub settings_page: usize,
    pub info_page: usize,
    /// A friend code or an invite being entered.
    pub code_input: String,
    /// Players from the file, and which of them to add.
    pub import: Vec<(Found, bool)>,
    /// The button being chosen on the Keybinds tab, whether it is on a controller, and since when.
    pub listening: Option<(Binding, bool, Instant)>,
    binds_sent: Option<Command>,
    cycle_sent: Option<Command>,
    friends_sent: Option<Command>,
    /// Typed on the Mods tab.
    pub search: String,
    /// Typed for the next config.
    pub config_name: String,
    /// Everyone met so far, for streamer mode.
    names: Vec<String>,
    codes: Vec<String>,
    hotkey: Option<Hotkey>,
    on_top: bool,
    /// The window is see-through. Otherwise it is drawn solid.
    pub glass: bool,
    session: Option<Session>,
    session_since: Instant,
    connected: bool,
    waiting_since: Option<Instant>,
    injecting: Option<Receiver<InjectEvent>>,
    /// Automatic loads into this game process, and when the last one ended.
    tries: u32,
    tried: Option<Instant>,
    /// Set once Quiet Loader is about to delete itself.
    leaving: Option<Instant>,
    scans: Receiver<Result<Scan, String>>,
    pending: HashMap<u64, String>,
    joining: Option<(String, Instant)>,
    next_id: u64,
    started: Instant,
    settings_path: Option<PathBuf>,
    saved: Settings,
    /// The settings as last seen, and since when they have been like that.
    seen: (Settings, Instant),
    ctx: egui::Context,
}

impl App {
    /// `glass` is whether the window is see-through.
    pub fn new(ctx: &egui::Context, glass: bool) -> Self {
        ui::style(ctx);
        let (tx, scans) = channel();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let mut scanner = injector::process::Scanner::default();
            while tx.send(scanner.scan().map_err(|e| e.to_string())).is_ok() {
                wake.request_repaint();
                std::thread::sleep(SCAN_EVERY);
            }
        });
        let settings_path = settings::default_path();
        let settings = settings_path.as_deref().map(settings::load).unwrap_or_default();
        let players = settings_path.as_deref().map(|p| Players::load(&p.with_file_name(PLAYERS))).unwrap_or_default();
        Self {
            tab: Tab::Log,
            saved: settings.clone(),
            seen: (settings.clone(), Instant::now()),
            settings,
            scan: Ok(Scan { mono: Vec::new(), denied: 0 }),
            hello: None,
            state: State::default(),
            voices: HashMap::new(),
            checks: HashMap::new(),
            revealed: HashSet::new(),
            history: VecDeque::new(),
            update: None,
            update_asked: false,
            players_saved: players.clone(),
            players,
            check_later: Vec::new(),
            checking: HashSet::new(),
            check_list: CheckList::default(),
            color_edit: None,
            sound_decode: Vec::new(),
            sounds_synced: [None, None, None, None],
            log: VecDeque::new(),
            notice: None,
            room_input: String::new(),
            confirm: None,
            game_menu: GameMenu::default(),
            menu_sent: None,
            misc: 0,
            mods_page: 0,
            settings_page: 0,
            info_page: 0,
            code_input: String::new(),
            import: Vec::new(),
            listening: None,
            binds_sent: None,
            cycle_sent: None,
            friends_sent: None,
            search: String::new(),
            config_name: String::new(),
            names: Vec::new(),
            codes: Vec::new(),
            hotkey: None,
            on_top: false,
            glass,
            session: None,
            session_since: Instant::now(),
            connected: false,
            waiting_since: None,
            injecting: None,
            tries: 0,
            tried: None,
            leaving: None,
            scans,
            pending: HashMap::new(),
            joining: None,
            next_id: 1,
            started: Instant::now(),
            settings_path,
            ctx: ctx.clone(),
        }
    }

    pub fn status(&self) -> Status {
        if self.injecting.is_some() {
            Status::Injecting
        } else if self.connected {
            Status::Connected
        } else if self.session.is_none() {
            Status::NoGame
        } else if self.waiting_since.is_some() {
            Status::WaitingForAgent
        } else if self.session_since.elapsed() < LOOK_FOR {
            Status::Looking
        } else {
            Status::Ready
        }
    }

    pub fn game_pid(&self) -> Option<u32> {
        self.session.as_ref().map(|s| s.pid)
    }

    /// Why a feature cannot be used, if it cannot.
    pub fn unavailable(&self, id: &str) -> Option<&str> {
        let feature = self.state.features.iter().find(|f| f.id == id)?;
        (!feature.available).then(|| feature.reason.as_deref().unwrap_or("unknown reason"))
    }

    pub fn add_log(&mut self, error: bool, text: impl Into<String>) {
        if self.log.len() == MAX_LOG {
            self.log.pop_front();
        }
        self.log.push_back(LogLine { at: self.started.elapsed(), error, text: text.into() });
    }

    pub fn notify(&mut self, error: bool, text: impl Into<String>) {
        let text = text.into();
        self.toast(if error { NoticeKind::Error } else { NoticeKind::Info }, &text);
        self.notify_here(error, text);
    }

    /// Only in this window.
    fn notify_here(&mut self, error: bool, text: String) {
        self.add_log(error, text.clone());
        self.notice = Some((Instant::now(), error, text));
    }

    /// Only in the game.
    pub fn toast(&mut self, kind: NoticeKind, text: &str) {
        if let Some(command) = self.toast_command(kind, text) {
            self.send_quietly(command);
        }
    }

    fn toast_command(&self, kind: NoticeKind, text: &str) -> Option<Command> {
        let s = &self.settings;
        (self.connected && s.notices).then(|| Command::Notify {
            kind,
            text: self.shown(text).replace('\u{2022}', "*"), // The game's font has no bullets.
            corner: s.notice_corner,
            seconds: s.notice_seconds,
            volume: s.notice_volume.powi(2),
        })
    }

    /// Adds a config, or replaces the one at `slot`.
    pub fn save_config(&mut self, slot: Option<usize>) {
        let name = match slot {
            Some(slot) => self.settings.configs[slot].name.clone(),
            None => std::mem::take(&mut self.config_name).trim().to_owned(),
        };
        let name = if name.is_empty() { self.settings.free_config_name() } else { name };
        let config = self.settings.config(name.clone());
        match slot {
            Some(slot) => self.settings.configs[slot] = config,
            None => self.settings.configs.push(config),
        }
        self.notify(false, format!("Config \"{name}\" saved"));
    }

    /// Everything that is not in the config goes back to normal.
    pub fn use_config(&mut self, slot: usize) {
        let Some(config) = self.settings.configs.get(slot).cloned() else { return };
        let before = self.settings.config(String::new());
        self.settings.use_config(config.clone());
        if self.connected {
            for command in changes(&before, &config) {
                self.send("Config", command);
            }
        }
        self.notify(false, format!("Config \"{}\" is on", config.name));
    }

    pub fn send(&mut self, label: impl Into<String>, command: Command) {
        let label = label.into();
        let id = self.next_id;
        self.next_id += 1;
        if self.session.as_ref().is_some_and(|s| s.send(&Envelope { id, command })) {
            self.pending.insert(id, label);
        } else if !label.is_empty() {
            self.notify(true, format!("{label}: not connected to the game"));
        }
    }

    /// For commands the user did not give, which need no line in the log.
    fn send_quietly(&mut self, command: Command) {
        self.send("", command);
    }

    /// Tells the game about changes to the menu.
    fn allow_menu(&mut self) {
        let s = &self.settings;
        let command = Command::SetMenu {
            enabled: s.game_menu,
            stick: s.stick_scroll,
            dead_zone: s.dead_zone,
            size: s.menu_size,
            accent: s.theme_for(true).pointer(),
        };
        // A slider changes many times a second.
        let news = self.menu_sent.as_ref().is_none_or(|(sent, at)| *sent != command && at.elapsed() > MENU_EVERY);
        if self.connected && news {
            self.menu_sent = Some((command.clone(), Instant::now()));
            self.send_quietly(command);
        }
    }

    /// Tells the game where to find the menu's picture.
    pub fn show_menu(&mut self, name: String) {
        self.send_quietly(Command::MenuPicture { name });
    }

    pub fn close_menu(&mut self) {
        self.game_menu = GameMenu::default();
        self.send_quietly(Command::CloseMenu);
    }

    /// Switches every module off, now and for the next time.
    pub fn modules_off(&mut self) {
        let off = std::mem::take(&mut self.settings.modules);
        self.settings.last_values.extend(off);
        let on: Vec<String> = self.state.modules.iter().filter(|m| m.value.is_some()).map(|m| m.id.clone()).collect();
        if self.connected {
            for module in on {
                self.send_quietly(Command::SetModule { module, value: None });
            }
        }
        self.toast(NoticeKind::Off, "Every module is off");
        self.add_log(false, "Every module is off");
    }

    fn panic(&mut self) {
        self.modules_off();
        if self.connected {
            self.close_menu();
        }
    }

    /// Switches a module, or changes its value, and says so in the game.
    pub fn set_module(&mut self, module: &protocol::Module, value: Option<f32>, finished: bool) {
        let old = self.settings.modules.get(&module.id).copied();
        if value.is_some() != old.is_some() {
            let (kind, state) = if value.is_some() { (NoticeKind::On, "on") } else { (NoticeKind::Off, "off") };
            self.toast(kind, &format!("{}: {state}", module.name));
        }
        match value {
            Some(value) => {
                self.settings.modules.insert(module.id.clone(), value);
            }
            None => {
                self.settings.modules.remove(&module.id);
                self.settings.last_values.extend(old.map(|old| (module.id.clone(), old)));
            }
        }
        if finished {
            self.send(module.name.clone(), Command::SetModule { module: module.id.clone(), value });
        }
    }

    /// The user pressed the button that switches this module. It comes back as it was.
    fn toggle_module(&mut self, id: &str) {
        let Some(module) = self.state.modules.iter().find(|m| m.id == id).cloned() else { return };
        if module.unavailable.is_some() {
            return self.notify(true, format!("{} is not available in this game version", module.name));
        }
        let value = match self.settings.modules.contains_key(id) {
            true => None,
            false => Some(self.settings.last_values.get(id).copied().unwrap_or(module.default)),
        };
        self.set_module(&module, value, true);
    }

    /// Waits for the next key, or for the next button on a controller.
    pub fn listen(&mut self, binding: Binding, vr: bool) {
        self.listening = Some((binding, vr, Instant::now()));
        self.send_quietly(Command::BindListen { on: true, vr });
    }

    pub fn stop_listening(&mut self) {
        if self.listening.take().is_some() && self.connected {
            self.send_quietly(Command::BindListen { on: false, vr: false });
        }
    }

    /// An empty name is no button.
    pub fn bind(&mut self, binding: &Binding, vr: bool, input: &str) {
        let s = &mut self.settings;
        match binding {
            Binding::Use(id) => {
                (if vr { &mut s.hands } else { &mut s.keys }).insert(id.clone(), input.to_owned());
            }
            Binding::Toggle(module) => {
                let toggle = s.toggles.entry(module.clone()).or_default();
                *(if vr { &mut toggle.hand } else { &mut toggle.key }) = input.to_owned();
            }
        }
    }

    /// Tells the game about changes to the buttons.
    fn send_binds(&mut self) {
        let s = &self.settings;
        let (keys, hands, toggles) = (s.keys.clone(), s.hands.clone(), s.toggles.clone());
        let command = Command::SetBinds { keys, hands, toggles };
        if self.connected && self.binds_sent.as_ref().is_some_and(|sent| *sent != command) {
            self.binds_sent = Some(command.clone());
            self.send_quietly(command);
        }
    }

    fn send_cycle(&mut self) {
        let command = Command::SetCycle { colors: self.settings.cycle.clone() };
        if self.connected && self.hello.is_some() && self.cycle_sent.as_ref() != Some(&command) {
            self.cycle_sent = Some(command.clone());
            self.send_quietly(command);
        }
    }

    /// Text that may name a player or a room, as it may be shown.
    pub fn shown<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if !self.settings.streamer {
            return text.into();
        }
        let mut hidden = text.to_owned();
        for room in self.settings.rooms.iter().chain(&self.codes) {
            hidden = replace_word(&hidden, room, HIDDEN);
        }
        // The longest first, so a name that contains another is replaced as a whole.
        let mut names: Vec<_> = self.names.iter().enumerate().collect();
        names.sort_by_key(|(_, name)| std::cmp::Reverse(name.len()));
        for (i, name) in names {
            hidden = replace_word(&hidden, name, &format!("Player {}", i + 1));
        }
        hidden.into()
    }

    fn met_room(&mut self, code: String) {
        if !code.is_empty() && !self.codes.contains(&code) {
            self.codes.push(code);
        }
    }

    pub fn join_room(&mut self, code: String) {
        self.met_room(code.clone());
        self.joining = Some((code.clone(), Instant::now()));
        self.send(JOIN, Command::JoinRoom { code });
    }

    /// Run the mod checks on one player.
    pub fn check(&mut self, actor: i32) {
        self.send("Check", Command::Check { actor });
    }

    /// Run the mod checks on everyone.
    pub fn check_all(&mut self) {
        self.send("Check all", Command::CheckAll);
    }

    fn sample(&mut self, now: Instant) {
        if self.history.back().is_some_and(|last| now.duration_since(last.at) < SAMPLE_EVERY) {
            return;
        }
        while self.history.front().is_some_and(|first| now.duration_since(first.at) > HISTORY) {
            self.history.pop_front();
        }
        self.history.push_back(Sample { at: now, fps: self.state.fps, ping: self.state.ping.map(|p| p as f32) });
    }

    /// The version to get, if there is a newer one.
    pub fn newer(&self) -> Option<&str> {
        let s = &self.settings;
        (s.check_updates && update::is_newer(&s.newest, env!("CARGO_PKG_VERSION"))).then_some(s.newest.as_str())
    }

    fn poll_update(&mut self) {
        let now = players::now();
        let due = now.saturating_sub(self.settings.update_asked) >= UPDATE_EVERY;
        if self.settings.check_updates && due && !self.update_asked && self.settings_path.is_some() && !cfg!(test) {
            self.update_asked = true;
            let wake = self.ctx.clone();
            self.update = Some(update::ask(move || wake.request_repaint()));
        }
        let Some(answer) = self.update.as_ref().and_then(|rx| rx.try_recv().ok()) else { return };
        self.update = None;
        // Without a connection there is nothing to say.
        if let Some(version) = answer {
            (self.settings.update_asked, self.settings.newest) = (now, version);
            if let Some(version) = self.newer() {
                self.notify_here(false, format!("Quiet Loader {version} is out"));
            }
        }
    }

    pub fn open_update_page(&mut self) {
        if let Err(e) = std::process::Command::new("explorer").arg(update::PAGE).spawn() {
            self.notify(true, format!("Could not open {}: {e}", update::PAGE));
        }
    }

    /// Says which friends are new here, and checks the others if the user wants that. `before` is who was here.
    fn meet(&mut self, before: &[Player]) {
        let new_id = |p: &&Player| p.user_id.is_some() && !before.iter().any(|b| b.user_id == p.user_id);
        let others = || self.state.players.iter().filter(|p| !p.local);
        let friend = |p: &&Player| self.players.note(p).is_some_and(|n| n.friend && n.alert);
        let came: Vec<_> = others().filter(new_id).filter(friend).map(|p| self.name_of(p)).collect();
        let gone = |p: &&Player| !p.local && !self.state.players.iter().any(|now| now.actor == p.actor);
        let left = before.iter().filter(gone).filter(friend).filter(|_| self.settings.tell_left && self.state.in_room);
        let left: Vec<_> = left.map(|p| self.name_of(p)).collect();
        let actors: Vec<_> = others().map(|p| p.actor).filter(|a| !before.iter().any(|b| b.actor == *a)).collect();
        for (names, what) in [(came, "here"), (left, "gone")] {
            if let Some(text) = sentence(&names, what) {
                self.notify(false, text);
            }
        }
        if self.settings.auto_check {
            self.check_soon(actors);
        }
    }

    pub fn check_soon(&mut self, actors: Vec<i32>) {
        let at = Instant::now() + CHECK_AFTER;
        self.check_later.extend(actors.into_iter().map(|actor| (actor, at)));
    }

    fn send_friends(&mut self) {
        let friends = self.players.notes.iter().filter(|(_, n)| n.friend).map(|(id, n)| Friend {
            id: id.clone(),
            name: if self.settings.streamer { String::new() } else { n.nickname.trim().to_owned() },
        });
        let command = Command::SetFriends { friends: friends.collect(), color: self.settings.friend_color };
        if self.connected && self.hello.is_some() && self.friends_sent.as_ref() != Some(&command) {
            self.friends_sent = Some(command.clone());
            self.send_quietly(command);
        }
    }

    /// Adds someone in this room to the friends, or removes them.
    pub fn star(&mut self, actor: i32) {
        if let Some(player) = self.state.players.iter().find(|p| p.actor == actor && !p.local) {
            self.players.star(player.user_id.as_deref().unwrap_or_default(), &player.name);
        }
    }

    /// The nickname the user gave a player, with the name.
    pub fn name_of(&self, player: &Player) -> String {
        match self.players.note(player) {
            Some(note) if !note.nickname.trim().is_empty() && !self.settings.streamer => {
                format!("{} ({})", note.nickname.trim(), player.name)
            }
            _ => self.shown(&player.name).into_owned(),
        }
    }

    fn poll_checks(&mut self) {
        let now = Instant::now();
        let (due, later) = std::mem::take(&mut self.check_later).into_iter().partition(|(_, at)| *at <= now);
        self.check_later = later;
        for (actor, _) in due {
            if self.settings.auto_check && self.state.players.iter().any(|p| p.actor == actor) {
                self.checking.insert(actor);
                self.send_quietly(Command::Check { actor });
            }
        }
        if self.check_list.looked.is_none_or(|at| at.elapsed() > LOOK_EVERY) {
            self.check_list.looked = Some(now);
            self.read_check_list();
        }
        let command = Command::SetChecks { list: self.check_list.list.clone(), advertise: self.settings.advertise };
        if self.connected && self.hello.is_some() && self.check_list.sent.as_ref() != Some(&command) {
            self.check_list.sent = Some(command.clone());
            self.send_quietly(command);
        }
    }

    fn check_file(&self) -> Option<PathBuf> {
        self.settings_path.as_ref().map(|path| path.with_file_name(checks::FILE))
    }

    /// Only if the file changed.
    fn read_check_list(&mut self) {
        let Some(path) = self.check_file() else { return };
        let changed = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
        if changed == self.check_list.changed {
            return;
        }
        let text = if changed.is_some() { std::fs::read(&path) } else { Ok(Vec::new()) };
        // An editor may be busy with it. Then the next look gets it.
        let Ok(text) = text else { return };
        let (list, bad) = checks::parse(&String::from_utf8_lossy(&text));
        (self.check_list.list, self.check_list.changed) = (list, changed);
        if !bad.is_empty() {
            self.notify(true, checks::complain(&bad));
        }
    }

    pub fn own_checks(&self) -> usize {
        self.check_list.list.len()
    }

    /// Opens the user's list in Notepad, and starts it if there is none.
    pub fn edit_check_list(&mut self) {
        let Some(path) = self.check_file() else { return };
        let write = || -> std::io::Result<()> {
            if !path.exists() {
                std::fs::create_dir_all(path.parent().unwrap_or(&path))?;
                std::fs::write(&path, checks::TEMPLATE.replace('\n', "\r\n"))?;
            }
            std::process::Command::new("notepad").arg(&path).spawn().map(drop)
        };
        if let Err(e) = write() {
            self.notify(true, format!("Could not open {}: {e}", path.display()));
        }
    }

    /// Press a key on the virtual computer. Quiet, because it happens for every key.
    pub fn computer_key(&mut self, key: impl Into<String>) {
        self.send_quietly(Command::ComputerKey { key: key.into() });
    }

    /// Change the player's gorilla color. Each channel is 0..1.
    pub fn set_color(&mut self, rgb: [f32; 3]) {
        self.color_edit = Some(rgb);
        let [r, g, b] = rgb;
        self.send("Color", Command::SetColor { r, g, b });
    }

    /// Writes everyone's name and user ID to a file in Documents and reports where it went.
    pub fn write_ids(&mut self) {
        let Some(documents) = documents() else {
            self.notify(true, "Could not find your Documents folder");
            return;
        };
        let dir = documents.join(IDS.0);
        let path = dir.join(IDS.1);
        let text = id_list(&self.state.players);
        match std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, text)) {
            Ok(()) => {
                let count = self.state.players.len();
                self.add_log(false, format!("Wrote {count} player IDs to {}", path.display()));
                self.notify(false, format!("Saved {count} IDs to Documents\\Quiet Loader\\player-ids.txt"));
            }
            Err(e) => self.notify(true, format!("Could not write the IDs: {e}")),
        }
    }

    /// Reads that file again, to pick friends from it.
    pub fn read_ids(&mut self) {
        let Some(path) = documents().map(|d| d.join(IDS.0).join(IDS.1)) else {
            self.notify(true, "Could not find your Documents folder");
            return;
        };
        match std::fs::read(&path) {
            Ok(text) => self.offer(friends::read_list(&String::from_utf8_lossy(&text))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                self.notify(true, "There is no player-ids.txt yet. Info > Players > Get all IDs makes one.");
            }
            Err(e) => self.notify(true, format!("Could not read {}: {e}", path.display())),
        }
    }

    /// Nobody is picked at first, and neither you nor your friends are in the list.
    fn offer(&mut self, mut found: Vec<Found>) {
        found.retain(|f| !self.is_me(&f.id) && !self.players.notes.get(&f.id).is_some_and(|n| n.friend));
        if found.is_empty() {
            self.notify(false, "There is nobody new in player-ids.txt");
        }
        self.import = found.into_iter().map(|f| (f, false)).collect();
    }

    pub fn is_me(&self, id: &str) -> bool {
        self.players.me.as_ref().is_some_and(|(me, _)| me == id)
    }

    /// Your friend code, or an invite to this room. `None` while your ID or the room is not known.
    pub fn friend_code(&self, invite: bool) -> Option<String> {
        let (id, name) = self.players.me.as_ref()?;
        let room = protocol::normalize_room_code(&self.state.room).ok().filter(|_| self.state.in_room);
        if invite && room.is_none() {
            return None;
        }
        Some(friends::write(id, name, room.as_deref().filter(|_| invite)))
    }

    pub fn joining(&self) -> Option<&str> {
        self.joining.as_ref().map(|(code, _)| code.as_str())
    }

    /// The game accepts a join request before it knows whether it will succeed, so the
    /// outcome is read from the room it ends up in.
    fn poll_join(&mut self) {
        let Some((code, since)) = &self.joining else { return };
        if self.state.in_room && self.state.room == *code {
            let text = format!("Joined {code}");
            self.joining = None;
            self.notify(false, text);
        } else if since.elapsed() > JOIN_TIMEOUT {
            let text = format!("The game did not join {code}. The room may be full, or this account may not be allowed online. The in-game computer shows the reason.");
            self.joining = None;
            self.notify(true, text);
        }
    }

    pub fn start_injection(&mut self) {
        let (Some(pid), None) = (self.game_pid(), &self.injecting) else { return };
        let (tx, rx) = channel();
        self.injecting = Some(rx);
        self.add_log(false, format!("Loading into PID {pid}"));
        let (dll, source) = agent_dll();
        if let Some(path) = &source {
            self.add_log(false, format!("Using a separate agent DLL: {}", path.display()));
        }
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let request = injector::Request {
                pid,
                dll: &dll,
                image_name: "QuietAgent",
                namespace: "QuietAgent",
                class: "Loader",
                method: "Load",
            };
            let result = injector::inject(&request, |line| {
                let _ = tx.send(InjectEvent::Progress(line));
            });
            let _ = tx.send(InjectEvent::Done(result.map_err(|e| e.to_string())));
            ctx.request_repaint();
        });
    }

    fn auto_load(&mut self) {
        if self.status() != Status::Ready || self.leaving() {
            return;
        }
        let Some(pid) = self.game_pid() else { return };
        let age = injector::process::age(pid);
        if should_load(self.settings.auto_load, age, self.tries, self.tried.map(|t| t.elapsed())) {
            self.tries += 1;
            self.start_injection();
        }
    }

    pub fn unload(&mut self) {
        self.send("Unload", Command::Unload);
    }

    /// Unloads the menu and forgets everything that was saved.
    pub fn clean_traces(&mut self) {
        self.tries = AUTO_TRIES; // Do not load it again right away.
        if self.connected {
            self.unload();
        }
        self.settings = Settings::default();
        self.saved = self.settings.clone();
        self.players = Players::default();
        self.players_saved = Players::default();
        self.check_list = CheckList::default();
        self.room_input.clear();
        self.code_input.clear();
        self.import.clear();
        self.log.clear();
        match self.settings_path.as_deref().map(|path| (path, settings::clean(path))) {
            Some((path, Err(e))) => {
                let text = format!("Could not delete {}: {e}", path.parent().unwrap_or(path).display());
                self.notify(true, text);
            }
            _ => self.notify(false, "Settings, saved rooms and log deleted"),
        }
    }

    /// Cleans up, then deletes the program once the game has let go of it.
    pub fn self_destruct(&mut self) {
        self.clean_traces();
        self.settings_path = None; // Nothing may be saved from here on.
        self.leaving = Some(Instant::now());
    }

    pub fn leaving(&self) -> bool {
        self.leaving.is_some()
    }

    fn poll_leaving(&mut self, ctx: &egui::Context) {
        if !self.leaving.is_some_and(|since| !self.connected || since.elapsed() > UNLOAD_WAIT) {
            return;
        }
        let removed = std::env::current_exe().and_then(|exe| {
            remove::sounds(&exe)?;
            remove::after_exit(&exe)
        });
        match removed {
            Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => {
                self.leaving = None;
                self.notify(true, format!("Could not delete Quiet Loader: {e}"));
            }
        }
    }

    fn poll_scans(&mut self) {
        let Some(scan) = self.scans.try_iter().last() else { return };
        self.scan = scan;
        let Ok(scan) = &self.scan else { return };
        let games: Vec<u32> = scan.mono.iter().filter(|p| p.can_inject()).map(|p| p.pid).collect();
        if let Some(pid) = self.game_pid() {
            if games.contains(&pid) {
                return;
            }
            self.session = None;
            self.history.clear();
            self.lost_agent();
            self.add_log(false, "Gorilla Tag closed");
        }
        if let Some(&pid) = games.first() {
            let ctx = self.ctx.clone();
            self.session = Some(Session::start(pid, move || ctx.request_repaint()));
            self.session_since = Instant::now();
            (self.tries, self.tried) = (0, None);
            self.add_log(false, format!("Found Gorilla Tag (PID {pid})"));
        }
    }

    fn lost_agent(&mut self) {
        self.connected = false;
        self.hello = None;
        self.waiting_since = None;
        self.state = State::default();
        self.players.see(&self.state, true, players::now());
        self.voices.clear();
        self.pending.clear();
        self.joining = None;
        self.listening = None;
        self.binds_sent = None;
        self.cycle_sent = None;
        self.friends_sent = None;
        self.check_later.clear();
        self.checking.clear();
        self.check_list.sent = None;
        self.game_menu = GameMenu::default();
    }

    fn poll_injection(&mut self) {
        let Some(rx) = &self.injecting else { return };
        for event in rx.try_iter().collect::<Vec<_>>() {
            match event {
                InjectEvent::Progress(line) => self.add_log(false, line),
                InjectEvent::Done(result) => {
                    self.injecting = None;
                    self.tried = Some(Instant::now());
                    match result {
                        Ok(()) if !self.connected => self.waiting_since = Some(Instant::now()),
                        Ok(()) => {}
                        Err(e) => self.notify(true, format!("Loading failed. {e}")),
                    }
                }
            }
        }
    }

    fn poll_session(&mut self) {
        let Some(session) = &self.session else { return };
        for event in session.events.try_iter().collect::<Vec<_>>() {
            match event {
                Event::Connected => {
                    self.connected = true;
                    self.tries = AUTO_TRIES; // After Unload, it stays unloaded.
                    self.waiting_since = None;
                }
                Event::Disconnected => {
                    self.lost_agent();
                    self.add_log(false, "Agent disconnected");
                }
                Event::Problem(text) => self.notify(true, text),
                Event::Message(message) => self.receive(message),
            }
        }
        if self.waiting_since.is_some_and(|t| t.elapsed() > ANSWER_TIMEOUT) {
            self.waiting_since = None;
            self.notify(true, "The agent loaded but did not answer. Make sure the game is not paused, then try again.");
        }
    }

    fn receive(&mut self, message: Message) {
        match message {
            Message::Hello(hello) => {
                self.add_log(false, format!("Connected: game {}, Unity {}", hello.game_version, hello.unity_version));
                if hello.protocol != PROTOCOL_VERSION || hello.agent_version != env!("CARGO_PKG_VERSION") {
                    self.notify(true, "The game is running an older agent. Restart Gorilla Tag, then load again.");
                } else if self.settings.reapply {
                    self.reapply();
                } else {
                    self.settings.modules.clear(); // They are all off now.
                }
                self.hello = Some(hello);
                self.sounds_synced[NOTICE_SOUND] = None; // A new agent has only its own sound.
                self.menu_sent = None;
                self.allow_menu();
                // The agent starts with the usual buttons.
                let (keys, hands, toggles) = Default::default();
                self.binds_sent = Some(Command::SetBinds { keys, hands, toggles });
                self.send_binds();
                if self.tab == Tab::Log {
                    self.tab = Tab::Dashboard;
                }
            }
            Message::State(state) => {
                // Mod checks and revealed IDs belong to one room, so drop them when it changes.
                let moved = state.room != self.state.room || !state.in_room;
                if moved {
                    self.checks.clear();
                    self.revealed.clear();
                    self.check_later.clear();
                    self.checking.clear();
                }
                let before = std::mem::replace(&mut self.state, state);
                self.sample(Instant::now());
                if !self.state.in_room {
                    self.voices.clear();
                }
                // The game has caught up with the sliders, so follow the game again.
                if self.color_edit.is_some_and(|c| self.state.computer.color.is_some_and(|now| same_color(c, now))) {
                    self.color_edit = None;
                }
                self.met_room(self.state.room.clone());
                for player in &self.state.players {
                    if !player.name.is_empty() && !self.names.contains(&player.name) {
                        self.names.push(player.name.clone());
                    }
                }
                self.meet(if moved { &[] } else { &before.players });
                self.players.see(&self.state, moved, players::now());
            }
            Message::Voices { levels } => self.voices = levels.into_iter().collect(),
            Message::Checked { actor, findings } => {
                let bad: Vec<_> = findings.iter().filter(|f| !f.legal).map(|f| f.name.as_str()).collect();
                let player = self.state.players.iter().find(|p| p.actor == actor);
                if let (true, false, Some(player)) = (self.checking.remove(&actor), bad.is_empty(), player) {
                    let text = format!("{} may be cheating: {}", self.name_of(player), bad.join(", "));
                    self.toast(NoticeKind::Warning, &text);
                    self.notify_here(false, text);
                }
                self.checks.insert(actor, findings);
            }
            Message::Bound { input } => {
                if let (Some((binding, vr, _)), Some(input)) = (self.listening.take(), input) {
                    self.bind(&binding, vr, &input);
                }
            }
            Message::Toggle { module } => self.toggle_module(&module),
            Message::Menu { open } => self.game_menu = GameMenu { open, input: Vec::new() },
            Message::Pointer { at, down, scroll } => self.game_menu.input.push(Pointer { at, down, scroll }),
            Message::Result { id, ok, message } => {
                let label = self.pending.remove(&id).unwrap_or_else(|| "Command".into());
                if label == JOIN && !ok {
                    self.joining = None;
                }
                if ok && label == JOIN {
                    self.add_log(false, "Join room: request sent");
                } else if ok && label == REPORT {
                    self.notify(false, "Report sent");
                } else if label.is_empty() {
                    if !ok {
                        self.add_log(true, message.unwrap_or_else(|| "A command failed".into()));
                    }
                } else if ok {
                    self.add_log(false, format!("{label}: done"));
                } else {
                    self.notify(true, format!("{label}: {}", message.as_deref().unwrap_or("failed")));
                }
            }
            Message::Log { level, message } if level == "notice" => self.notify(false, message),
            Message::Log { level, message } if level == "outside" => self.notify_here(false, message),
            Message::Log { level, message } if level == "warning" => {
                self.toast(NoticeKind::Warning, &message);
                self.notify_here(false, message);
            }
            Message::Log { level, message } => self.add_log(level == "error", message),
            Message::Bye => self.notify(false, "Unloaded. The game's own settings are back."),
        }
    }

    fn reapply(&mut self) {
        let s = self.settings.clone();
        if s.quality.is_some() {
            self.send("Quality", Command::SetQuality { value: s.quality });
        }
        if s.fps_cap.is_some() {
            self.send("FPS cap", Command::SetFpsCap { value: s.fps_cap });
        }
        if s.render_scale.is_some() {
            self.send("Render scale", Command::SetRenderScale { value: s.render_scale });
        }
        if s.time.is_some() {
            self.send("Time of day", Command::SetTime { value: s.time });
        }
        if s.weather != Weather::Default {
            self.send("Weather", Command::SetWeather { value: s.weather });
        }
        for (module, value) in s.modules {
            self.send("Module", Command::SetModule { module, value: Some(value) });
        }
    }

    fn save_players(&mut self) {
        if self.players == self.players_saved {
            return;
        }
        self.players_saved = self.players.clone();
        let path = self.settings_path.as_ref().map(|path| path.with_file_name(PLAYERS));
        if let Some(Err(e)) = path.map(|path| self.players.save(&path)) {
            self.notify(true, format!("Could not save players and rooms: {e}"));
        }
    }

    fn save_settings(&mut self) {
        if self.settings == self.saved {
            return;
        }
        self.saved = self.settings.clone();
        if let Some(path) = self.settings_path.clone() {
            if let Err(e) = settings::save(&path, &self.settings) {
                self.notify(true, format!("Could not save settings: {e}"));
            }
        }
    }

    fn poll_window(&mut self, ctx: &egui::Context) {
        if self.on_top != self.settings.on_top {
            self.on_top = self.settings.on_top;
            let level = if self.on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
            ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        }
        if self.settings.panic_key != self.hotkey.is_some() {
            let wake = self.ctx.clone();
            self.hotkey = self.settings.panic_key.then(|| Hotkey::f8(move || wake.request_repaint()));
        }
        match self.hotkey.as_ref().map(Hotkey::poll) {
            Some(Ok(true)) => {
                self.panic();
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            Some(Err(e)) => {
                self.settings.panic_key = false;
                self.notify(true, e);
            }
            _ => {}
        }
    }

    /// Loads sounds that were just chosen and hands over those that are ready.
    fn poll_sounds(&mut self) {
        for slot in 0..self.sounds_synced.len() {
            let chosen = &self.settings.sound_files[slot];
            if *chosen == self.sounds_synced[slot] || (slot == NOTICE_SOUND && !self.connected) {
                continue;
            }
            self.sounds_synced[slot] = chosen.clone();
            self.sound_decode.retain(|(s, _)| *s != slot);
            match chosen {
                Some(name) => {
                    let path = ui::sound::sounds_dir().join(name);
                    self.sound_decode.push((slot, audio::decode_file(path, MAX_SOUND)));
                }
                None if slot == NOTICE_SOUND => {
                    self.send_quietly(Command::NotificationSound { pcm: None, rate: 22_050 });
                }
                None => ui::sound::set_custom(slot, None),
            }
        }
        let ready: Vec<_> = self.sound_decode.iter().filter_map(|(slot, rx)| Some((*slot, rx.try_recv().ok()?))).collect();
        for (slot, sound) in ready {
            self.sound_decode.retain(|(s, _)| *s != slot);
            let Some(sound) = sound else {
                let name = self.settings.sound_files[slot].clone().unwrap_or_default();
                self.notify(true, format!("Windows could not read the sound {name}"));
                continue;
            };
            if slot == NOTICE_SOUND {
                let (pcm, rate) = sound.mono(3);
                self.send_quietly(Command::NotificationSound { pcm: Some(base64(&pcm)), rate });
            } else {
                ui::sound::set_custom(slot, Some(ui::sound::wav_from_pcm(&sound.pcm, sound.rate, sound.channels)));
            }
        }
        if !self.sound_decode.is_empty() {
            self.ctx.request_repaint_after(Duration::from_millis(50));
        }
    }

    /// Call before each frame, and while the window is hidden.
    pub fn update(&mut self, ctx: &egui::Context) {
        self.poll_scans();
        self.poll_injection();
        self.poll_session();
        self.poll_join();
        self.poll_sounds();
        self.auto_load();
        self.poll_window(ctx);
        self.allow_menu();
        self.send_binds();
        self.send_cycle();
        self.send_friends();
        self.poll_checks();
        self.poll_update();
        if self.tab != Tab::Keybinds || self.listening.as_ref().is_some_and(|(.., since)| since.elapsed() > LISTEN_FOR) {
            self.stop_listening();
        }
        self.poll_leaving(ctx);
        if self.notice.as_ref().is_some_and(|(at, ..)| at.elapsed() > Duration::from_secs(8)) {
            self.notice = None;
        }
        if self.seen.0 != self.settings {
            self.seen = (self.settings.clone(), Instant::now());
        }
        // Wait for a drag to finish so a slider does not write the file every frame. The button may
        // seem to be down for good, because Windows keeps its release after moving the window.
        if !ctx.input(|i| i.pointer.any_down()) || self.seen.1.elapsed() > SAVE_AFTER {
            self.save_settings();
        }
        self.save_players();
        ctx.request_repaint_after(Duration::from_millis(500));
    }

    pub fn draw(&mut self, ui: &mut egui::Ui) {
        ui::show(self, ui);
    }
}

/// The folder in Documents and the file for player IDs.
const IDS: (&str, &str) = ("Quiet Loader", "player-ids.txt");

/// The slot in `Settings::sound_files` that the game plays. The others are played here.
const NOTICE_SOUND: usize = 3;
/// About ten seconds in CD quality.
const MAX_SOUND: usize = 44_100 * 4 * 10;

/// The game has ten steps per channel.
fn same_color(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.06)
}

/// "Sam is here", "Sam, Al and Bo are here".
fn sentence(names: &[String], what: &str) -> Option<String> {
    match names {
        [] => None,
        [one] => Some(format!("{one} is {what}")),
        [first @ .., last] => Some(format!("{} and {last} are {what}", first.join(", "))),
    }
}

/// Where Windows keeps it, which may be inside OneDrive.
fn documents() -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath, KF_FLAG_DEFAULT};
    unsafe {
        let path = SHGetKnownFolderPath(&FOLDERID_Documents, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string();
        CoTaskMemFree(Some(path.as_ptr().cast()));
        text.ok().map(PathBuf::from)
    }
}

/// One player per line, with tabs between the columns.
fn id_list(players: &[protocol::Player]) -> String {
    let mut text = String::from("name\tuser id\tplatform\r\n");
    for player in players {
        // A name must not be able to add columns or lines.
        let name = player.name.replace(char::is_control, " ");
        text += &format!("{name}\t{}\t{:?}\r\n", player.user_id.as_deref().unwrap_or("unknown"), player.platform);
    }
    text
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let all = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            let letter = LETTERS[(all >> (18 - 6 * i) & 63) as usize] as char;
            out.push(if i <= chunk.len() { letter } else { '=' });
        }
    }
    out
}

/// What to send to get from one set of settings to another.
fn changes(before: &Config, after: &Config) -> Vec<Command> {
    let mut commands = Vec::new();
    if before.fps_cap != after.fps_cap {
        commands.push(Command::SetFpsCap { value: after.fps_cap });
    }
    if before.render_scale != after.render_scale {
        commands.push(Command::SetRenderScale { value: after.render_scale });
    }
    if before.quality != after.quality {
        commands.push(Command::SetQuality { value: after.quality });
    }
    if before.time != after.time {
        commands.push(Command::SetTime { value: after.time });
    }
    if before.weather != after.weather {
        commands.push(Command::SetWeather { value: after.weather });
    }
    // Off first, so two modules never fight over a button.
    let off = before.modules.keys().filter(|id| !after.modules.contains_key(*id));
    commands.extend(off.map(|id| Command::SetModule { module: id.clone(), value: None }));
    let on = after.modules.iter().filter(|(id, value)| before.modules.get(*id) != Some(value));
    commands.extend(on.map(|(id, value)| Command::SetModule { module: id.clone(), value: Some(*value) }));
    commands
}

const HIDDEN: &str = "\u{2022}\u{2022}\u{2022}\u{2022}";

/// Replaces `word` where it is not part of a longer one.
fn replace_word(text: &str, word: &str, with: &str) -> String {
    if word.is_empty() {
        return text.to_owned();
    }
    let mut result = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(word) {
        let (before, after) = (&rest[..at], &rest[at + word.len()..]);
        let last = before.chars().next_back().or_else(|| result.chars().next_back());
        let inside = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        result += before;
        result += if inside(last) || inside(after.chars().next()) { word } else { with };
        rest = after;
    }
    result + rest
}

/// `age` is how long the game has been running, `since` when the last automatic load ended.
fn should_load(on: bool, age: Option<Duration>, tries: u32, since: Option<Duration>) -> bool {
    on && tries < AUTO_TRIES && age.is_none_or(|age| age >= GAME_START) && since.is_none_or(|since| since >= AUTO_RETRY)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_standard() {
        for (plain, coded) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
    }

    #[test]
    fn buttons_switch_modules_and_are_kept() {
        let mut app = App::new(&egui::Context::default(), false);
        (app.settings, app.settings_path) = (Settings::default(), None);
        app.state.modules = vec![protocol::Module { id: "fly".into(), default: 10.0, max: 40.0, ..Default::default() }];
        app.receive(Message::Toggle { module: "fly".into() });
        assert_eq!(app.settings.modules.get("fly"), Some(&10.0));
        app.settings.modules.insert("fly".into(), 25.0);
        app.receive(Message::Toggle { module: "fly".into() });
        assert!(app.settings.modules.is_empty());
        app.receive(Message::Toggle { module: "fly".into() });
        assert_eq!(app.settings.modules.get("fly"), Some(&25.0), "as it was");
        app.receive(Message::Toggle { module: "gone".into() });
        assert_eq!(app.settings.modules.len(), 1);

        app.listen(Binding::Use("Dash".into()), true);
        app.receive(Message::Bound { input: Some("Left grip".into()) });
        app.receive(Message::Bound { input: Some("A".into()) });
        assert_eq!(app.settings.hands.get("Dash").map(String::as_str), Some("Left grip"), "nobody asked for the second");
        app.listen(Binding::Toggle("fly".into()), false);
        app.receive(Message::Bound { input: None });
        assert!(app.settings.toggles.is_empty() && app.listening.is_none(), "cancelled");
    }

    #[test]
    fn saved_players_and_cheaters_are_announced() {
        let mut app = App::new(&egui::Context::default(), false);
        (app.settings, app.settings_path, app.players) = (Settings { auto_check: true, ..Default::default() }, None, Players::default());
        let player = |actor, name: &str, id: Option<&str>| Player { actor, name: name.into(), user_id: id.map(Into::into), ..Default::default() };
        app.players.star("ID2", "BOB");
        app.players.star("ID3", "EVE");
        app.players.notes.get_mut("ID3").unwrap().alert = false;
        app.players.notes.get_mut("ID2").unwrap().nickname = "Robert".into();
        let state = |players| Message::State(State { in_room: true, room: "R".into(), players, ..Default::default() });
        let me = Player { local: true, ..player(1, "ME", Some("ID1")) };
        app.receive(state(vec![me.clone(), player(2, "BOB", None)]));
        assert!(app.notice.is_none() && app.check_later.len() == 1, "no ID yet, and never yourself");
        app.receive(state(vec![me.clone(), player(2, "BOB", Some("ID2"))]));
        assert_eq!(app.notice.take().unwrap().2, "Robert (BOB) is here");
        app.receive(state(vec![me.clone(), player(2, "BOB", Some("ID2")), player(3, "EVE", Some("ID3"))]));
        assert!(app.notice.is_none(), "once");
        assert_eq!(app.check_later.len(), 2);
        app.receive(state(vec![me.clone(), player(3, "EVE", Some("ID3"))]));
        assert!(app.notice.is_none(), "leaving is off");
        app.settings.tell_left = true;
        app.receive(state(vec![me.clone(), player(4, "BOB", Some("ID2")), player(3, "EVE", Some("ID3"))]));
        app.notice = None;
        app.receive(state(vec![me.clone(), player(3, "EVE", Some("ID3"))]));
        assert_eq!(app.notice.take().unwrap().2, "Robert (BOB) is gone");
        app.receive(state(vec![me.clone(), player(4, "BOB", Some("ID2")), player(3, "EVE", Some("ID3"))]));
        app.receive(Message::State(State::default()));
        assert_eq!(app.notice.take().unwrap().2, "Robert (BOB) is here", "you left, not they");
        app.players.notes.get_mut("ID3").unwrap().alert = true;
        app.receive(state(vec![me.clone(), player(2, "BOB", Some("ID2")), player(3, "EVE", Some("ID3"))]));
        assert_eq!(app.notice.take().unwrap().2, "Robert (BOB) and EVE are here");

        let checked = |legal| Message::Checked { actor: 3, findings: vec![Finding { name: "Void".into(), legal }] };
        app.receive(checked(false));
        assert!(app.notice.is_none(), "the user asked for this one");
        app.checking.insert(3);
        app.receive(checked(true));
        assert!(app.notice.is_none(), "a harmless mod");
        app.checking.insert(3);
        app.receive(checked(false));
        assert_eq!(app.notice.take().unwrap().2, "EVE may be cheating: Void");
        app.settings.streamer = true;
        assert!(!app.name_of(&app.state.players[1]).contains("Robert"));
        app.receive(Message::State(State::default()));
        assert!(app.check_later.is_empty() && app.players.rooms[0].names == ["BOB", "EVE"]);
    }

    #[test]
    fn codes_and_import() {
        let mut app = App::new(&egui::Context::default(), false);
        (app.settings, app.settings_path, app.players) = (Settings::default(), None, Players::default());
        assert_eq!(app.friend_code(false), None, "your ID is not known yet");
        let player = |actor, name: &str, id: &str, local| Player { actor, name: name.into(), user_id: Some(id.into()), local, ..Default::default() };
        let players = vec![player(1, "ME", "A1", true), player(2, "SAM", "B2", false), player(3, "BO", "C3", false)];
        let list = id_list(&players);
        app.receive(Message::State(State { in_room: true, room: "ROOM1".into(), players, ..Default::default() }));
        assert_eq!(app.friend_code(true).as_deref(), Some("QL1;A1;ME;ROOM1"));
        app.receive(Message::State(State::default()));
        assert_eq!((app.friend_code(false).as_deref(), app.friend_code(true)), (Some("QL1;A1;ME"), None));
        app.players.befriend("C3", "BO");
        app.offer(friends::read_list(&list));
        assert_eq!(app.import.iter().map(|(f, on)| (f.name.as_str(), *on)).collect::<Vec<_>>(), [("SAM", false)]);
    }

    #[test]
    fn graphs_keep_five_minutes() {
        let mut app = App::new(&egui::Context::default(), false);
        let start = Instant::now();
        for quarter in 0..4 * 400 {
            app.sample(start + Duration::from_millis(250 * quarter));
        }
        assert!((300..=302).contains(&app.history.len()), "{}", app.history.len());
        app.settings = Settings { newest: "99.0.0".into(), ..Default::default() };
        assert_eq!(app.newer(), Some("99.0.0"));
        app.settings.check_updates = false;
        assert_eq!(app.newer(), None);
        app.settings = Settings { newest: env!("CARGO_PKG_VERSION").into(), ..Default::default() };
        assert_eq!(app.newer(), None);
    }

    #[test]
    fn ids_are_one_line_each() {
        let player = protocol::Player { name: "A\tB\nC".into(), user_id: Some("ID1".into()), ..Default::default() };
        let text = id_list(&[player, protocol::Player::default()]);
        assert_eq!(text.lines().nth(1), Some("A B C\tID1\tUnknown"));
        assert_eq!(text.lines().count(), 3);
        assert!(documents().is_some_and(|d| d.is_dir()));
    }

    #[test]
    fn hides_whole_words_only() {
        assert_eq!(replace_word("AL joined, ALAN left AL", "AL", "Player 1"), "Player 1 joined, ALAN left Player 1");
        assert_eq!(replace_word("nobody", "", "x"), "nobody");
        assert_eq!(replace_word("AA", "A", "x"), "AA");
    }

    #[test]
    fn streamer_mode_and_panic() {
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, false);
        app.settings_path = None;
        app.settings = Settings { rooms: vec!["SAVED1".into()], ..Default::default() };
        app.settings.modules.insert("fly".into(), 10.0);
        let player = |name: &str| protocol::Player { name: name.into(), ..Default::default() };
        let state = State { in_room: true, room: "ROOM9".into(), players: vec![player("BOB"), player("BOB SMITH")], ..Default::default() };
        app.receive(Message::State(state));
        let text = "BOB SMITH and BOB are in ROOM9, not SAVED1";
        assert_eq!(app.shown(text), text);
        app.settings.streamer = true;
        assert_eq!(app.shown(text), format!("Player 2 and Player 1 are in {HIDDEN}, not {HIDDEN}"));
        app.panic();
        assert!(app.settings.modules.is_empty());
    }

    #[test]
    fn notifications_hide_names() {
        let mut app = App::new(&egui::Context::default(), false);
        app.settings_path = None;
        app.settings = Settings { streamer: true, notice_corner: 2, ..Default::default() };
        app.names = vec!["BOB".into()];
        app.codes = vec!["ROOM9".into()];
        assert!(app.toast_command(NoticeKind::Info, "x").is_none(), "nobody to show it to");
        app.connected = true;
        let Some(Command::Notify { text, corner: 2, .. }) = app.toast_command(NoticeKind::Info, "BOB joined ROOM9") else {
            panic!("no notification")
        };
        assert_eq!(text, "Player 1 joined ****");
        app.settings.notices = false;
        assert!(app.toast_command(NoticeKind::Info, "x").is_none());
        // Without a pipe every send fails, which must not notify about itself for ever.
        app.settings.notices = true;
        app.notify(true, "BOB left");
        assert_eq!(app.log.len(), 1);
    }

    #[test]
    fn configs_send_only_what_changes() {
        let mut app = App::new(&egui::Context::default(), false);
        app.settings_path = None;
        app.settings = Settings::default();
        app.settings.modules = [("fly".into(), 10.0), ("gravity".into(), 50.0)].into();
        app.settings.time = Some(3);
        app.save_config(None);
        let saved = app.settings.configs[0].clone();
        assert_eq!(saved.name, "Config 1");
        app.settings.modules = [("gravity".into(), 50.0), ("dash".into(), 12.0)].into();
        app.settings.time = None;
        app.settings.theme = crate::themes::built_in().remove(1);
        app.use_config(7);
        assert_eq!(app.settings.time, None, "no such config");
        let sent = changes(&app.settings.config(String::new()), &saved);
        assert_eq!(
            sent,
            [
                Command::SetTime { value: Some(3) },
                Command::SetModule { module: "dash".into(), value: None },
                Command::SetModule { module: "fly".into(), value: Some(10.0) },
            ]
        );
        app.use_config(0);
        assert_eq!(app.settings.config("Config 1".into()), saved);
        app.config_name = " Fast ".into();
        app.save_config(None);
        app.settings.time = None;
        app.save_config(Some(1));
        let names: Vec<_> = app.settings.configs.iter().map(|c| (c.name.as_str(), c.time)).collect();
        assert_eq!(names, [("Config 1", Some(3)), ("Fast", None)]);
    }

    #[test]
    fn saves_even_if_the_button_seems_stuck() {
        let path = std::env::temp_dir().join(format!("quiet-loader-stuck-{}", std::process::id())).join("settings.json");
        let ctx = egui::Context::default();
        let mut app = App::new(&ctx, false);
        app.settings = Settings { auto_load: false, ..Default::default() };
        app.settings_path = Some(path.clone());
        let pos = egui::pos2(5.0, 5.0);
        let press = egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        };
        let input = egui::RawInput { events: vec![egui::Event::PointerMoved(pos), press], ..Default::default() };
        ctx.run_ui(input, |ui| app.update(&ui.ctx().clone())).drop_without_applying_deltas();
        assert!(!path.exists(), "a drag may still be going on");
        app.seen.1 -= SAVE_AFTER * 2;
        app.update(&ctx);
        assert!(path.exists());
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn automatic_loading() {
        let seconds = |s| Some(Duration::from_secs(s));
        assert!(should_load(true, seconds(600), 0, None));
        assert!(!should_load(false, seconds(600), 0, None));
        assert!(!should_load(true, seconds(3), 0, None), "the game is still starting");
        assert!(!should_load(true, seconds(600), 1, seconds(2)), "too soon after a failure");
        assert!(should_load(true, seconds(600), 1, seconds(11)));
        assert!(!should_load(true, seconds(600), AUTO_TRIES, seconds(60)), "tried enough, or unloaded");
    }
}
