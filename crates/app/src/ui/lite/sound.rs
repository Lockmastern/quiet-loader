//! Sound effects. They are not part of the program, because the recordings belong to Microsoft.
use std::path::{Path, PathBuf};
use windows::core::{HSTRING, PCWSTR};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_FILENAME, SND_NODEFAULT};

pub fn startup() {
    play("startup.wav", &["Windows XP Print complete.wav", "Windows Print complete.wav"]);
}

pub fn tab() {
    play("tab.wav", &["Windows XP Ding.wav", "ding.wav"]);
}

/// Plays the user's own file, or else the first one that Windows has. Does not wait for the end.
fn play(own: &str, builtin: &[&str]) {
    let program = std::env::current_exe().unwrap_or_default();
    let own_folder = program.with_file_name("sounds");
    let windows = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), PathBuf::from);
    if let Some(file) = choose(&own_folder.join(own), &windows.join("Media"), builtin) {
        let name = HSTRING::from(file.as_path());
        let _ = unsafe { PlaySoundW(PCWSTR(name.as_ptr()), None, SND_FILENAME | SND_ASYNC | SND_NODEFAULT) };
    }
}

fn choose(own: &Path, media: &Path, builtin: &[&str]) -> Option<PathBuf> {
    let builtin = builtin.iter().map(|name| media.join(name));
    std::iter::once(own.to_owned()).chain(builtin).find(|file| file.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_files_come_first() {
        let dir = std::env::temp_dir().join(format!("quiet-loader-sounds-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (own, names) = (dir.join("own.wav"), ["old.wav", "new.wav"]);
        assert_eq!(choose(&own, &dir, &names), None);
        for file in ["new.wav", "old.wav", "own.wav"] {
            std::fs::write(dir.join(file), "").unwrap();
            assert_eq!(choose(&own, &dir, &names), Some(dir.join(file)));
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
