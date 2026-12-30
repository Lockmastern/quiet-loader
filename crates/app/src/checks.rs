//! The user's own list for the mod check: %APPDATA%\\QuietLoader\\checks.txt.
use protocol::{CheckKind, Signature};

pub const FILE: &str = "checks.txt";

/// What a new file says.
pub const TEMPLATE: &str = "\
# Your own list for the mod check. Quiet Loader reads it again when you save it.
#
# Mods often put a label on their player, which everyone in the room can read. One label per line:
#   label = name to show, mod        a harmless mod, shown in green
#   label = name to show, cheat      a cheat menu, shown in red
#   label = ignore                   never shown, also if it is on the built-in list
#
# Capital letters do not matter. A line that starts with # does nothing. For example:
# somemenu = Some Menu, cheat
";

/// The list, and the numbers of the lines that make no sense.
pub fn parse(text: &str) -> (Vec<Signature>, Vec<usize>) {
    let (mut list, mut bad) = (Vec::new(), Vec::new());
    for (i, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match signature(line) {
            Some(signature) => list.push(signature),
            None => bad.push(i + 1),
        }
    }
    (list, bad)
}

fn signature(line: &str) -> Option<Signature> {
    let (key, value) = line.split_once('=')?;
    let (key, value) = (key.trim(), value.trim());
    let (name, kind) = if value.eq_ignore_ascii_case("ignore") {
        ("", CheckKind::Ignore)
    } else {
        // The name may have commas in it.
        let (name, kind) = value.rsplit_once(',')?;
        let kind = match kind.trim().to_ascii_lowercase().as_str() {
            "mod" => CheckKind::Mod,
            "cheat" => CheckKind::Cheat,
            _ => return None,
        };
        (name.trim(), kind)
    };
    (!key.is_empty() && (kind == CheckKind::Ignore || !name.is_empty())).then(|| Signature { key: key.into(), name: name.into(), kind })
}

/// For a message about lines that were left out.
pub fn complain(bad: &[usize]) -> String {
    let numbers: Vec<_> = bad.iter().take(5).map(usize::to_string).collect();
    let more = if bad.len() > 5 { " and more" } else { "" };
    let (s, was) = if bad.len() == 1 { ("", "was") } else { ("s", "were") };
    format!("{FILE}: line{s} {}{more} {was} left out. Write: label = name, mod or label = name, cheat", numbers.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn good_and_bad_lines() {
        let text = "\u{feff}# note\r\n\r\nabc = A, B and C, Cheat\r\nx y=Nice,mod\r\nvoid = IGNORE\r\nnope\r\n= a, mod\r\nz = , mod\r\nz = a, evil\r\n";
        let (list, bad) = parse(text);
        let list: Vec<_> = list.iter().map(|s| (s.key.as_str(), s.name.as_str(), s.kind)).collect();
        assert_eq!(list, [("abc", "A, B and C", CheckKind::Cheat), ("x y", "Nice", CheckKind::Mod), ("void", "", CheckKind::Ignore)]);
        assert_eq!(bad, [6, 7, 8, 9]);
        assert!(complain(&bad).contains("lines 6, 7, 8, 9 were"));
        assert_eq!(parse(TEMPLATE), (vec![], vec![]));
    }
}
