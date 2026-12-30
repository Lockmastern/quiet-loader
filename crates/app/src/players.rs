//! Players with a note, and the last rooms. Kept in %APPDATA%\\QuietLoader\\players.json, never sent anywhere.
use protocol::{Player, State};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub const MAX_ROOMS: usize = 20;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Players {
    /// Your own ID and name, as last seen in a room.
    pub me: Option<(String, String)>,
    /// By the player's ID, which stays the same when the name changes.
    pub notes: BTreeMap<String, Note>,
    /// The newest first.
    pub rooms: Vec<Visit>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub nickname: String,
    pub text: String,
    /// What they were called the last time.
    pub name: String,
    pub friend: bool,
    /// Say when this friend comes in.
    pub alert: bool,
    /// The last time in the same room, in seconds since 1970. 0 is never.
    pub last_seen: u64,
    /// Seconds in the same room, all rooms together.
    pub together: u64,
    #[serde(skip)]
    pub here: bool,
}

impl Default for Note {
    fn default() -> Self {
        let (nickname, text, name) = Default::default();
        Self { nickname, text, name, friend: false, alert: true, last_seen: 0, together: 0, here: false }
    }
}

/// Times are brought up to date this often, so the file is not written with every report.
const TIME_EVERY: u64 = 60;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Visit {
    pub code: String,
    pub mode: String,
    pub private: bool,
    /// When you joined, in seconds since 1970.
    pub at: u64,
    pub names: Vec<String>,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs())
}

/// As people say it. A clock that was set back counts as now.
pub fn ago(at: u64, now: u64) -> String {
    let minutes = now.saturating_sub(at) / 60;
    let (n, unit) = match minutes {
        0 => return "just now".into(),
        1..60 => (minutes, "minute"),
        60..1440 => (minutes / 60, "hour"),
        _ => (minutes / 1440, "day"),
    };
    format!("{n} {unit}{} ago", if n == 1 { "" } else { "s" })
}

impl Players {
    /// A damaged file is kept as `players.json.bad`.
    pub fn load(path: &Path) -> Self {
        let Ok(text) = std::fs::read_to_string(path) else { return Self::default() };
        serde_json::from_str(&text).unwrap_or_else(|_| {
            let _ = std::fs::rename(path, path.with_extension("json.bad"));
            Self::default()
        })
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("json.tmp");
        std::fs::write(&temp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(temp, path)
    }

    pub fn note(&self, player: &Player) -> Option<&Note> {
        self.notes.get(player.user_id.as_deref()?)
    }

    /// Adds or removes a friend. Nicknames and notes stay.
    pub fn star(&mut self, id: &str, name: &str) {
        if id.is_empty() {
            return;
        }
        let note = self.notes.entry(id.to_owned()).or_insert_with(|| Note { name: name.to_owned(), ..Default::default() });
        note.friend = !note.friend;
        if !note.friend && note.nickname.trim().is_empty() && note.text.trim().is_empty() {
            self.notes.remove(id);
        }
    }

    /// Adds someone who may not be here.
    pub fn befriend(&mut self, id: &str, name: &str) {
        let note = self.notes.entry(id.to_owned()).or_insert_with(|| Note { name: name.to_owned(), ..Default::default() });
        note.friend = true;
    }

    /// Time spent in the same room with people the user saved, and nobody else.
    fn count_time(&mut self, state: &State, now: u64) {
        for (id, note) in &mut self.notes {
            let here = state.in_room && state.players.iter().any(|p| !p.local && p.user_id.as_ref() == Some(id));
            let passed = now.saturating_sub(note.last_seen);
            if note.here && (!here || passed >= TIME_EVERY) {
                // A longer gap means that the computer slept.
                note.together += passed.min(2 * TIME_EVERY);
                note.last_seen = now;
            } else if here && !note.here {
                note.last_seen = now;
            }
            note.here = here;
        }
    }

    /// Call with every report from the game. `joined` is whether the room is a new one.
    pub fn see(&mut self, state: &State, joined: bool, now: u64) {
        self.count_time(state, now);
        if !state.in_room || state.room.is_empty() {
            return;
        }
        let me = state.players.iter().find(|p| p.local && !p.name.is_empty());
        if let Some(me) = me.and_then(|p| Some((p.user_id.clone().filter(|id| !id.is_empty())?, p.name.clone()))) {
            self.me = Some(me);
        }
        if joined || self.rooms.is_empty() {
            // One line per room, with everyone met there.
            let old = self.rooms.iter().position(|r| r.code == state.room).map(|i| self.rooms.remove(i));
            let names = old.map(|r| r.names).unwrap_or_default();
            self.rooms.insert(0, Visit { code: state.room.clone(), at: now, names, ..Default::default() });
            self.rooms.truncate(MAX_ROOMS);
        }
        let room = &mut self.rooms[0];
        if room.code == state.room {
            (room.mode, room.private) = (state.mode.clone(), state.private);
            for player in state.players.iter().filter(|p| !p.local && !p.name.is_empty()) {
                if !room.names.contains(&player.name) {
                    room.names.push(player.name.clone());
                }
            }
        }
        for player in &state.players {
            let note = player.user_id.as_ref().and_then(|id| self.notes.get_mut(id));
            if let Some(note) = note.filter(|n| n.name != player.name && !player.name.is_empty()) {
                note.name.clone_from(&player.name);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(name: &str, id: &str) -> Player {
        Player { name: name.into(), user_id: Some(id.into()), ..Default::default() }
    }

    fn room(code: &str, players: Vec<Player>) -> State {
        State { in_room: true, room: code.into(), players, ..Default::default() }
    }

    #[test]
    fn rooms_are_kept_once_and_not_forever() {
        let mut p = Players::default();
        p.see(&State::default(), true, 1);
        assert!(p.rooms.is_empty());
        p.see(&room("A", vec![player("BOB", "1"), Player { local: true, name: "ME".into(), ..Default::default() }]), true, 1);
        p.see(&room("A", vec![player("AL", "2")]), false, 2);
        assert_eq!((p.rooms[0].names.join(" ").as_str(), p.rooms[0].at), ("BOB AL", 1));
        p.see(&room("B", vec![]), true, 3);
        p.see(&room("A", vec![]), true, 4);
        assert_eq!(p.rooms.iter().map(|r| r.code.as_str()).collect::<String>(), "AB");
        assert_eq!((p.rooms[0].names.len(), p.rooms[0].at), (2, 4));
        for i in 0..30 {
            p.see(&room(&format!("R{i}"), vec![]), true, 5);
        }
        assert_eq!((p.rooms.len(), p.rooms[0].code.as_str()), (MAX_ROOMS, "R29"));
    }

    #[test]
    fn notes_follow_the_id_and_survive_the_file() {
        let mut p = Players::default();
        p.star("1", "BOB");
        p.notes.get_mut("1").unwrap().nickname = "Robert".into();
        p.star("", "NOBODY");
        p.see(&room("A", vec![player("NEW NAME", "1")]), true, 1);
        assert_eq!(p.notes.len(), 1);
        assert_eq!(p.note(&player("", "1")).map(|n| (n.nickname.as_str(), n.name.as_str())), Some(("Robert", "NEW NAME")));
        let dir = std::env::temp_dir().join(format!("quiet-players-{}", std::process::id()));
        let path = dir.join("players.json");
        p.see(&State::default(), true, 2);
        p.save(&path).unwrap();
        assert_eq!(Players::load(&path), p);
        std::fs::write(&path, "{broken").unwrap();
        assert_eq!(Players::load(&path), Players::default());
        assert!(dir.join("players.json.bad").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn friends_keep_notes_and_time() {
        let mut p: Players = serde_json::from_str(r#"{"notes":{"1":{"nickname":"Robert","text":"","name":"BOB"}}}"#).unwrap();
        assert!(!p.notes["1"].friend && p.notes["1"].alert, "saved before there were friends");
        p.star("1", "BOB");
        p.star("2", "AL");
        assert!(p.notes["1"].friend && p.notes["2"].friend);
        p.star("1", "BOB");
        p.star("2", "AL");
        assert!(!p.notes["1"].friend && !p.notes.contains_key("2"), "only one with a nickname stays");

        let bob = room("A", vec![player("BOB", "1")]);
        p.see(&bob, true, 1000);
        let first = p.clone();
        for now in 1001..1060 {
            p.see(&bob, false, now);
        }
        assert_eq!(p, first, "nothing to write to the file");
        p.see(&bob, false, 1060);
        p.see(&room("A", vec![]), false, 1070);
        assert_eq!((p.notes["1"].together, p.notes["1"].last_seen), (70, 1070));
        p.see(&room("A", vec![]), false, 1500);
        assert_eq!((p.notes["1"].together, p.notes["1"].last_seen), (70, 1070));
        p.see(&bob, false, 2000);
        p.see(&State::default(), true, 9000);
        assert_eq!(p.notes["1"].together, 190, "the computer slept");
    }

    #[test]
    fn times_in_words() {
        let words = [0, 60, 3 * 60, 3600, 50 * 3600].map(|s| ago(1_000_000 - s, 1_000_000));
        assert_eq!(words, ["just now", "1 minute ago", "3 minutes ago", "1 hour ago", "2 days ago"]);
        assert_eq!(ago(10, 5), "just now");
    }
}
