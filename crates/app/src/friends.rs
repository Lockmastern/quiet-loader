//! Friend codes, invites and the list of IDs in Documents. All of it is text from outside, so nothing in it is trusted.
use protocol::normalize_room_code;

/// `QL1;<player ID>;<name>`, and `;<room>` after it in an invite.
const START: &str = "QL1";
const LONGEST: usize = 200;
/// More than a full room many times over.
const MOST: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub room: Option<String>,
}

pub fn write(id: &str, name: &str, room: Option<&str>) -> String {
    let room = room.map(|r| format!(";{r}")).unwrap_or_default();
    format!("{START};{id};{}{room}", clean(name))
}

pub fn read(text: &str) -> Result<Found, &'static str> {
    const WRONG: &str = "This is not a friend code or an invite";
    let text = text.trim();
    if text.len() > LONGEST {
        return Err(WRONG);
    }
    let parts: Vec<&str> = text.split(';').collect();
    let (id, name, room) = match parts[..] {
        [START, id, name] => (id, name, None),
        [START, id, name, room] => (id, name, Some(room)),
        _ => return Err(WRONG),
    };
    if !is_id(id) {
        return Err(WRONG);
    }
    let room = room.map(normalize_room_code).transpose().map_err(|_| "The room in this invite is not valid")?;
    Ok(Found { id: id.into(), name: clean(name), room })
}

/// The players in a file that "Get all IDs" wrote, each once.
pub fn read_list(text: &str) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for line in text.lines() {
        let mut parts = line.split('\t');
        let (Some(name), Some(id)) = (parts.next(), parts.next()) else { continue };
        // The first line has "user id" here, and a player without a known one has "unknown".
        if is_id(id) && id != "unknown" && !found.iter().any(|f| f.id == id) && found.len() < MOST {
            found.push(Found { id: id.into(), name: clean(name), room: None });
        }
    }
    found
}

fn is_id(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn clean(name: &str) -> String {
    name.chars().filter(|c| !c.is_control() && *c != ';').take(24).collect::<String>().trim().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_invites() {
        let found = |id: &str, name: &str, room: Option<&str>| Found { id: id.into(), name: name.into(), room: room.map(Into::into) };
        assert_eq!(write("A1", "SAM", None), "QL1;A1;SAM");
        assert_eq!(read(&write("A1", "S;A\nM", None)), Ok(found("A1", "SAM", None)));
        assert_eq!(read(&format!("  {}\r\n", write("A1", "SAM", Some("ROOM1")))), Ok(found("A1", "SAM", Some("ROOM1"))));
        assert_eq!(read("QL1;A1;"), Ok(found("A1", "", None)));
        let long = format!("QL1;A1;{}", "x".repeat(300));
        for bad in ["", "A1", "QL2;A1;SAM", "QL1;;SAM", "QL1;A 1;SAM", "QL1;A1;SAM;ROOM;MORE", "QL1;A1;SAM;", "QL1;A1;SAM;NO/ROOM", "QL1;../x;SAM", &long] {
            assert!(read(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn lists_of_ids() {
        let text = "name\tuser id\tplatform\r\nSAM\tA1\tQuest\r\nSAM\tA1\tQuest\r\nNEW\tunknown\tSteam\r\nbroken\r\nBO\tB2\r\nX\t../y\tQuest";
        assert_eq!(read_list(text).iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["A1", "B2"]);
        let many: String = (0..1000).map(|i| format!("P\tID{i}\n")).collect();
        assert_eq!(read_list(&many).len(), MOST);
    }
}
