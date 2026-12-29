//! Deletes the program itself. Only files that belong to Quiet Loader, each by its exact path.
use std::io::{ErrorKind, Result};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;

/// The sound files a user can put next to the program. The folder goes too if nothing else is in it.
pub fn sounds(program: &Path) -> Result<()> {
    let folder = program.with_file_name("sounds");
    for name in ["startup.wav", "tab.wav", "click.wav"] {
        match std::fs::remove_file(folder.join(name)) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    let _ = std::fs::remove_dir(folder); // Fails if there are other files, which stay.
    Ok(())
}

/// Windows cannot delete a running program, so a hidden command keeps trying for about 20 seconds.
pub fn after_exit(program: &Path) -> Result<()> {
    let system = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), PathBuf::from).join("System32");
    // The path is a variable, so characters such as & in it are not read as part of the command.
    let script = "/d /v:off /c for /l %i in (1,1,20) do @if exist \"%QUIET_LOADER_EXE%\" \
                  (del /f /q \"%QUIET_LOADER_EXE%\" & ping -n 2 127.0.0.1 >nul)";
    Command::new(system.join("cmd.exe"))
        .raw_arg(script)
        .env("QUIET_LOADER_EXE", program)
        .current_dir(system)
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()
        .map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn only_own_files_are_deleted() {
        let dir = std::env::temp_dir().join(format!("quiet loader & (remove) {}", std::process::id()));
        let (program, sounds_dir) = (dir.join("quiet.exe"), dir.join("sounds"));
        std::fs::create_dir_all(&sounds_dir).unwrap();
        for file in ["quiet.exe", "friend.txt", "sounds/startup.wav", "sounds/click.wav", "sounds/song.wav"] {
            std::fs::write(dir.join(file), "").unwrap();
        }
        sounds(&program).unwrap();
        assert!(!sounds_dir.join("startup.wav").exists() && sounds_dir.join("song.wav").exists());
        std::fs::remove_file(sounds_dir.join("song.wav")).unwrap();
        sounds(&program).unwrap();
        assert!(!sounds_dir.exists());
        sounds(&program).unwrap(); // Nothing left to delete is fine.

        after_exit(&program).unwrap();
        for _ in 0..50 {
            if !program.exists() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!program.exists() && dir.join("friend.txt").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
