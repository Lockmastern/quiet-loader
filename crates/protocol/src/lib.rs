//! Messages exchanged with the in-game agent: one JSON object per line.
//! Keep in step with `agent/Runner.cs`.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const PROTOCOL_VERSION: u32 = 1;

/// Pipe carrying app -> agent commands.
pub fn command_pipe(pid: u32) -> String {
    format!(r"\\.\pipe\quiet-loader-{pid}-cmd")
}
/// Pipe carrying agent -> app messages.
pub fn telemetry_pipe(pid: u32) -> String {
    format!(r"\\.\pipe\quiet-loader-{pid}-out")
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Weather {
    #[default]
    Default,
    Clear,
    Rain,
}

/// Where a player runs the game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Quest,
    /// SteamVR.
    Steam,
    /// The Meta store on a computer.
    MetaPc,
    #[default]
    #[serde(other)]
    Unknown,
}

/// The reasons on the game's own board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason {
    HateSpeech,
    Cheating,
    Toxicity,
}

/// Sets the color of a notification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoticeKind {
    Info,
    On,
    Off,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Command {
    /// `None` restores the game's own value, here and below.
    SetFpsCap { value: Option<i32> },
    SetRenderScale { value: Option<f32> },
    SetQuality { value: Option<i32> },
    SetTime { value: Option<i32> },
    SetWeather { value: Weather },
    JoinRoom { code: String },
    LeaveRoom,
    SetMute { actor: i32, value: bool },
    SetVolume { actor: i32, value: f32 },
    /// Goes to the game's moderators and cannot be taken back.
    ReportPlayer { actor: i32, reason: ReportReason },
    /// `None` switches the module off.
    SetModule { module: String, value: Option<f32> },
    /// Whether the menu may open in the game.
    /// `dead_zone` is how far a stick has to move to scroll, up to 1. `accent` colors the pointer.
    SetMenu { enabled: bool, stick: bool, dead_zone: f32, size: f32, accent: [u8; 3] },
    /// The shared memory that holds the menu's picture. See `crates/app/src/lite/panel.rs`.
    MenuPicture { name: String },
    CloseMenu,
    /// Master of a private room only, here and below. `kind` is "it", "infect" or "cure".
    MasterTag { actor: i32, kind: String },
    MasterRound,
    MasterFreeze,
    /// How many players it takes for infection, and the seconds between tags.
    MasterRules { players: i32, cooldown: f32 },
    /// `None` gives the game its own time back.
    MasterTime { value: Option<i32> },
    MasterWeather { value: Weather },
    /// Tag everyone at once (master of a private room only).
    MasterTagAll,
    /// Run the mod checks on one player; results come back as `Checked`.
    Check { actor: i32 },
    /// Run the mod checks on everyone in the room.
    CheckAll,
    /// The user's own list for the checks, on top of the agent's. `advertise` lets others see the checker.
    SetChecks { list: Vec<Signature>, advertise: bool },
    /// Players with a look of their own in the overlays. The color is 0..255.
    SetFriends { friends: Vec<Friend>, color: [u8; 3] },
    /// The sound the game plays for a notification. `pcm` is base64 16-bit little-endian mono
    /// samples at `rate` Hz; `None` restores the built-in chime.
    NotificationSound { pcm: Option<String>, rate: u32 },
    /// A key pressed on the virtual computer: "a".."z", "0".."9", ".", ",", "up"/"down"/"left"/
    /// "right", "option1".."option4", "enter" or "delete". The game has no key for the rest.
    ComputerKey { key: String },
    /// Change the player's gorilla colour. Each channel is 0..1; the game saves and networks it.
    SetColor { r: f32, g: f32, b: f32 },
    /// What the color cycle fades through, in this order.
    SetCycle { colors: Vec<[f32; 3]> },
    /// The buttons that are not the usual ones, by the id of what they do. `hands` is for controllers.
    /// An empty name is no button. `toggles` has the buttons that switch a module, by its id.
    SetBinds { keys: BTreeMap<String, String>, hands: BTreeMap<String, String>, toggles: BTreeMap<String, ToggleBind> },
    /// Answered with `Bound` once the user presses something in the game.
    BindListen { on: bool, vr: bool },
    /// A card in the user's view. `corner`: top right, top left, bottom right, bottom left.
    Notify { kind: NoticeKind, text: String, corner: u8, seconds: f32, volume: f32 },
    Unload,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Envelope {
    pub id: u64,
    #[serde(flatten)]
    pub command: Command,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    pub id: String,
    pub available: bool,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u32,
    pub agent_version: String,
    pub game_version: String,
    pub unity_version: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub actor: i32,
    pub name: String,
    pub local: bool,
    pub host: bool,
    pub muted: bool,
    /// `None` if the game did not say.
    pub mic: Option<bool>,
    pub color: Option<[u8; 3]>,
    pub platform: Platform,
    /// Worked out from the player's items, not reported by the game.
    pub platform_guess: bool,
    /// A share of the normal volume. `None` when the player has no voice stream to adjust.
    pub volume: Option<f32>,
    /// Reasons already sent for this player in this room.
    pub reported: Vec<ReportReason>,
    /// The player's game user id. `None` until the Info tab asks the agent to include it.
    pub user_id: Option<String>,
}

/// `name` is the nickname the user gave them, or empty.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Friend {
    pub id: String,
    pub name: String,
}

/// The tab that lists a module.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Movement,
    Visual,
    Room,
    Advantage,
    Stealth,
    Misc,
    Fun,
    /// Also stands for categories this version does not know.
    #[default]
    #[serde(other)]
    General,
}

/// The buttons that switch a module on and off. An empty name is no button.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ToggleBind {
    pub key: String,
    pub hand: String,
}

/// Something a module does while a button is down.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bind {
    pub id: String,
    pub module: String,
    pub name: String,
    /// The key or mouse button now. Empty is none, `None` means that it needs no button there.
    pub key: Option<String>,
    /// The same on a controller.
    pub hand: Option<String>,
}

/// A module as the agent describes it. One with a range has a slider, or a list if it has choices.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Module {
    pub id: String,
    pub name: String,
    pub about: String,
    pub category: Category,
    pub group: String,
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub default: f32,
    pub suffix: String,
    /// The value is the place in this list.
    pub choices: Vec<String>,
    /// Works only outside normal public rooms.
    pub restricted: bool,
    /// `None` while it is off.
    pub value: Option<f32>,
    /// On, but waiting because this is a normal public room.
    pub paused: bool,
    pub unavailable: Option<String>,
}

/// Fields the agent cannot read are left at their defaults.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub fps: f32,
    pub ping: Option<i32>,
    pub in_room: bool,
    pub room: String,
    pub mode: String,
    pub private: bool,
    pub players: Vec<Player>,
    pub vr: bool,
    pub quality_levels: Vec<String>,
    pub time_slots: Vec<String>,
    pub fps_cap: Option<i32>,
    pub render_scale: Option<f32>,
    pub quality: Option<i32>,
    pub time: Option<i32>,
    pub weather: Weather,
    pub sky_blocked: Option<String>,
    pub features: Vec<Feature>,
    pub modules: Vec<Module>,
    pub master: Master,
    pub computer: Computer,
    pub binds: Vec<Bind>,
    /// `None` from an older agent.
    pub session: Option<Session>,
}

/// What happened since the game started.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub seconds: f32,
    pub tags: u32,
    pub tagged: u32,
    /// In meters per second.
    pub top_speed: f32,
}

/// A mirror of the in-game computer, for the virtual computer tab.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Computer {
    /// Whether the agent could read the computer at all.
    pub present: bool,
    /// The screen, one string per line.
    pub lines: Vec<String>,
    /// The function (option) the computer is showing.
    pub function: String,
    /// The player's current gorilla colour as [r, g, b] in 0..1, when known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<[f32; 3]>,
}

/// What the user can do as master of the room.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Master {
    /// Why nothing can be done, or `None` if it can.
    pub blocked: Option<String>,
    /// A tag game mode is running.
    pub tag_game: bool,
    /// A small game with a single "it", rather than infection with many.
    pub small: bool,
    /// The one who is "it" in a small game.
    pub it: Option<i32>,
    pub infected: Vec<i32>,
    pub players_needed: i32,
    pub cooldown: f32,
    /// The game shows a master's time and weather to others only if this is true.
    pub subscribed: bool,
    pub freeze_ready: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    Hello(Hello),
    State(State),
    /// How loud each player is, from 0 to 1. Silent players are left out.
    Voices { levels: Vec<(i32, f32)> },
    /// The user opened or closed the menu in the game.
    Menu { open: bool },
    /// Where the user points at the menu's picture, in its pixels. No place means next to it.
    Pointer { at: Option<(f32, f32)>, down: bool, #[serde(default)] scroll: f32 },
    Result { id: u64, ok: bool, #[serde(default)] message: Option<String> },
    Log { level: String, message: String },
    /// Mod-check results for one player, in reply to `Check`/`CheckAll`.
    Checked { actor: i32, findings: Vec<Finding> },
    /// The button the user chose. `None` if they pressed Escape or nothing at all.
    Bound { input: Option<String> },
    /// The user pressed the button that switches this module.
    Toggle { module: String },
    Bye,
}

/// What a label on a player means.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckKind {
    Mod,
    Cheat,
    /// Never shown.
    Ignore,
}

/// A label that mods put on their player, and what to show for it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Signature {
    pub key: String,
    pub name: String,
    pub kind: CheckKind,
}

/// One thing the mod checker found on a player.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Finding {
    pub name: String,
    /// A known, allowed mod (green) rather than a cheat menu (red).
    pub legal: bool,
}

/// Room codes as the in-game computer accepts them: letters and digits, up to 12.
pub fn normalize_room_code(input: &str) -> Result<String, &'static str> {
    let code = input.trim().to_ascii_uppercase();
    if code.is_empty() {
        Err("Enter a room code")
    } else if code.len() > 12 {
        Err("Room codes are at most 12 characters")
    } else if !code.bytes().all(|b| b.is_ascii_alphanumeric()) {
        Err("Use only letters and numbers")
    } else {
        Ok(code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_wire_format() {
        let line = serde_json::to_string(&Envelope { id: 7, command: Command::SetFpsCap { value: Some(90) } }).unwrap();
        assert_eq!(line, r#"{"id":7,"cmd":"set_fps_cap","value":90}"#);
        let line = serde_json::to_string(&Envelope { id: 8, command: Command::LeaveRoom }).unwrap();
        assert_eq!(line, r#"{"id":8,"cmd":"leave_room"}"#);
        let command = Command::ReportPlayer { actor: 3, reason: ReportReason::HateSpeech };
        let line = serde_json::to_string(&Envelope { id: 9, command }).unwrap();
        assert_eq!(line, r#"{"id":9,"cmd":"report_player","actor":3,"reason":"hate_speech"}"#);
        let command = Command::SetModule { module: "vibration".into(), value: None };
        let line = serde_json::to_string(&Envelope { id: 10, command }).unwrap();
        assert_eq!(line, r#"{"id":10,"cmd":"set_module","module":"vibration","value":null}"#);
        let player: Player = serde_json::from_str(r#"{"actor":3,"reported":["toxicity"]}"#).unwrap();
        assert_eq!(player.reported, [ReportReason::Toxicity]);
    }

    #[test]
    fn master_commands_and_state() {
        let command = Command::MasterTag { actor: 5, kind: "infect".into() };
        let line = serde_json::to_string(&Envelope { id: 1, command }).unwrap();
        assert_eq!(line, r#"{"id":1,"cmd":"master_tag","actor":5,"kind":"infect"}"#);
        let command = Command::MasterWeather { value: Weather::Rain };
        let line = serde_json::to_string(&Envelope { id: 2, command }).unwrap();
        assert_eq!(line, r#"{"id":2,"cmd":"master_weather","value":"rain"}"#);
        let command = Command::MasterTime { value: None };
        let line = serde_json::to_string(&Envelope { id: 3, command }).unwrap();
        assert_eq!(line, r#"{"id":3,"cmd":"master_time","value":null}"#);
        // The agent reports the master state; an older agent that omits it still parses.
        let m: Message = serde_json::from_str(
            r#"{"type":"state","master":{"blocked":null,"tag_game":true,"small":false,"infected":[4,7],"players_needed":4,"subscribed":false}}"#,
        )
        .unwrap();
        let Message::State(s) = m else { panic!() };
        assert!(s.master.blocked.is_none() && s.master.tag_game && !s.master.small);
        assert_eq!(s.master.infected, [4, 7]);
        let bare: Message = serde_json::from_str(r#"{"type":"state"}"#).unwrap();
        let session: Message = serde_json::from_str(r#"{"type":"state","session":{"seconds":61.5,"tags":3,"tagged":1,"top_speed":7.5}}"#).unwrap();
        assert!(matches!(session, Message::State(s) if s.session.as_ref().is_some_and(|s| s.tags == 3 && s.top_speed == 7.5)));
        assert!(matches!(bare, Message::State(s) if !s.master.tag_game && s.master.infected.is_empty()));
    }

    #[test]
    fn binds_wire() {
        let one = |a: &str, b: &str| BTreeMap::from([(a.to_owned(), b.to_owned())]);
        let toggles = BTreeMap::from([("fly".to_owned(), ToggleBind { key: "H".into(), hand: String::new() })]);
        let command = Command::SetBinds { keys: one("Dash", "Q"), hands: one("Fly", ""), toggles };
        assert_eq!(
            serde_json::to_string(&Envelope { id: 1, command }).unwrap(),
            r#"{"id":1,"cmd":"set_binds","keys":{"Dash":"Q"},"hands":{"Fly":""},"toggles":{"fly":{"key":"H","hand":""}}}"#
        );
        let line = serde_json::to_string(&Envelope { id: 2, command: Command::BindListen { on: true, vr: false } }).unwrap();
        assert_eq!(line, r#"{"id":2,"cmd":"bind_listen","on":true,"vr":false}"#);
        let bound: Message = serde_json::from_str(r#"{"type":"bound","input":null}"#).unwrap();
        assert!(matches!(bound, Message::Bound { input: None }));
        let state = r#"{"type":"state","binds":[{"id":"Fly","module":"fly","name":"Fly","key":null,"hand":"A"}]}"#;
        let Message::State(state) = serde_json::from_str(state).unwrap() else { panic!() };
        assert_eq!((state.binds[0].key.as_deref(), state.binds[0].hand.as_deref()), (None, Some("A")));
    }

    #[test]
    fn checker_and_computer_wire() {
        let line = serde_json::to_string(&Envelope { id: 1, command: Command::Check { actor: 9 } }).unwrap();
        assert_eq!(line, r#"{"id":1,"cmd":"check","actor":9}"#);
        let list = vec![Signature { key: "a".into(), name: "B".into(), kind: CheckKind::Cheat }];
        let line = serde_json::to_string(&Envelope { id: 1, command: Command::SetChecks { list, advertise: false } }).unwrap();
        assert_eq!(line, r#"{"id":1,"cmd":"set_checks","list":[{"key":"a","name":"B","kind":"cheat"}],"advertise":false}"#);
        let friends = vec![Friend { id: "A1".into(), name: "Sam".into() }];
        let line = serde_json::to_string(&Envelope { id: 1, command: Command::SetFriends { friends, color: [1, 2, 3] } }).unwrap();
        assert_eq!(line, r#"{"id":1,"cmd":"set_friends","friends":[{"id":"A1","name":"Sam"}],"color":[1,2,3]}"#);
        let line = serde_json::to_string(&Envelope { id: 2, command: Command::MasterTagAll }).unwrap();
        assert_eq!(line, r#"{"id":2,"cmd":"master_tag_all"}"#);
        let line = serde_json::to_string(&Envelope { id: 3, command: Command::ComputerKey { key: "option1".into() } }).unwrap();
        assert_eq!(line, r#"{"id":3,"cmd":"computer_key","key":"option1"}"#);
        let line = serde_json::to_string(&Envelope { id: 4, command: Command::NotificationSound { pcm: None, rate: 22050 } }).unwrap();
        assert_eq!(line, r#"{"id":4,"cmd":"notification_sound","pcm":null,"rate":22050}"#);
        let line = serde_json::to_string(&Envelope { id: 5, command: Command::SetColor { r: 1.0, g: 0.0, b: 0.5 } }).unwrap();
        assert_eq!(line, r#"{"id":5,"cmd":"set_color","r":1.0,"g":0.0,"b":0.5}"#);
        let line = serde_json::to_string(&Envelope { id: 6, command: Command::SetCycle { colors: vec![[1.0, 0.0, 0.5]] } }).unwrap();
        assert_eq!(line, r#"{"id":6,"cmd":"set_cycle","colors":[[1.0,0.0,0.5]]}"#);
        // Checked message and findings parse.
        let m: Message = serde_json::from_str(r#"{"type":"checked","actor":5,"findings":[{"name":"VOID","legal":false},{"name":"Bark"}]}"#).unwrap();
        let Message::Checked { actor, findings } = m else { panic!() };
        assert_eq!(actor, 5);
        assert_eq!(findings, [Finding { name: "VOID".into(), legal: false }, Finding { name: "Bark".into(), legal: false }]);
        // Player user_id and the computer mirror parse, and are optional for old agents.
        let p: Player = serde_json::from_str(r#"{"actor":3,"user_id":"ABC123"}"#).unwrap();
        assert_eq!(p.user_id.as_deref(), Some("ABC123"));
        assert_eq!(Player::default().user_id, None);
        let m: Message = serde_json::from_str(r#"{"type":"state","computer":{"present":true,"lines":["ROOM","ABCD"],"function":"room","color":[1.0,0.5,0.0]}}"#).unwrap();
        assert!(matches!(&m, Message::State(s) if s.computer.present && s.computer.lines == ["ROOM", "ABCD"] && s.computer.color == Some([1.0, 0.5, 0.0])));
        assert!(matches!(serde_json::from_str::<Message>(r#"{"type":"state"}"#).unwrap(), Message::State(s) if !s.computer.present));
    }

    #[test]
    fn fun_category_is_known() {
        assert_eq!(serde_json::from_str::<Category>(r#""fun""#).unwrap(), Category::Fun);
        assert_eq!(serde_json::from_str::<Category>(r#""master""#).unwrap(), Category::General);
    }

    #[test]
    fn partial_state_is_accepted() {
        let m: Message = serde_json::from_str(r#"{"type":"state","fps":72.5,"ping":null}"#).unwrap();
        assert!(matches!(m, Message::State(s) if s.fps == 72.5 && s.players.is_empty()));
    }

    #[test]
    fn voices_and_player_details() {
        let m: Message = serde_json::from_str(r#"{"type":"voices","levels":[[4,0.25],[7,1]]}"#).unwrap();
        assert_eq!(m, Message::Voices { levels: vec![(4, 0.25), (7, 1.0)] });
        let player = |text| serde_json::from_str::<Player>(text).unwrap();
        let p = player(r#"{"actor":4,"mic":true,"color":[255,0,113],"platform":"meta_pc","platform_guess":true}"#);
        assert_eq!((p.mic, p.color, p.platform), (Some(true), Some([255, 0, 113]), Platform::MetaPc));
        assert_eq!(player(r#"{"platform":"from the future"}"#).platform, Platform::Unknown);
        assert_eq!(player("{}").mic, None);
    }

    #[test]
    fn menu_messages() {
        let m: Message = serde_json::from_str(r#"{"type":"pointer","at":[12.5,3],"down":true}"#).unwrap();
        assert_eq!(m, Message::Pointer { at: Some((12.5, 3.0)), down: true, scroll: 0.0 });
        let m: Message = serde_json::from_str(r#"{"type":"pointer","at":null,"down":false,"scroll":-2}"#).unwrap();
        assert_eq!(m, Message::Pointer { at: None, down: false, scroll: -2.0 });
        let m: Message = serde_json::from_str(r#"{"type":"menu","open":true}"#).unwrap();
        assert_eq!(m, Message::Menu { open: true });
    }

    #[test]
    fn notifications() {
        let command =
            Command::Notify { kind: NoticeKind::On, text: "Fly: on".into(), corner: 1, seconds: 5.0, volume: 0.5 };
        let json = serde_json::to_value(&command).unwrap();
        // Read by agent/Features/Notifications.cs.
        assert_eq!(
            json,
            serde_json::json!({"cmd":"notify","kind":"on","text":"Fly: on","corner":1,"seconds":5.0,"volume":0.5})
        );
    }

    #[test]
    fn module_categories() {
        let category = |name: &str| {
            let text = format!(r#"{{"id":"a","category":"{name}"}}"#);
            serde_json::from_str::<Module>(&text).unwrap().category
        };
        assert_eq!(category("advantage"), Category::Advantage);
        assert_eq!(category("general"), Category::General);
        assert_eq!(category("from the future"), Category::General);
        let esp: Module = serde_json::from_str(r#"{"id":"esp","choices":["Box","Chams"],"restricted":true}"#).unwrap();
        assert!(esp.restricted && esp.choices == ["Box", "Chams"]);
    }

    #[test]
    fn room_codes() {
        assert_eq!(normalize_room_code(" abc1 ").unwrap(), "ABC1");
        assert!(normalize_room_code("").is_err());
        assert!(normalize_room_code("A B").is_err());
        assert!(normalize_room_code("ABCDEFGHIJKLM").is_err());
    }
}
