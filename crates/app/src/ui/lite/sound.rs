//! Sound effects. Recordings that belong to others are not part of the repository.
use crate::settings::Settings;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

/// Empty unless `assets/local/click.wav` was there during the build.
const CLICK: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/click.wav"));

#[derive(Default)]
struct Player {
    /// Startup, tab, click. Silent until the settings are known.
    volumes: [f32; 3],
    /// Every sound as it is on disk, read when first needed.
    files: [Option<Vec<u8>>; 3],
    /// A sound chosen by the user, as a ready-to-play WAV, when one is set for the slot.
    custom: [Option<Vec<u8>>; 3],
    /// Windows reads from this while it plays.
    playing: Vec<u8>,
}

static PLAYER: Mutex<Player> = Mutex::new(Player {
    volumes: [0.0; 3],
    files: [const { None }; 3],
    custom: [const { None }; 3],
    playing: Vec::new(),
});

pub fn set_volumes(s: &Settings) {
    PLAYER.lock().unwrap().volumes = [s.startup_volume, s.tab_volume, s.click_volume];
}

/// The folder beside the exe where drop-in sounds live.
pub fn sounds_dir() -> PathBuf {
    std::env::current_exe().unwrap_or_default().with_file_name("sounds")
}

/// The names of the files in the sounds folder, sorted. Empty if there is no folder.
pub fn list_files() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(sounds_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// Gives a slot (0 startup, 1 tabs, 2 clicks) a chosen sound as a WAV, or clears it with `None`.
pub fn set_custom(slot: usize, wav: Option<Vec<u8>>) {
    if let Some(cell) = PLAYER.lock().unwrap().custom.get_mut(slot) {
        *cell = wav;
    }
}

/// Wraps raw 16-bit little-endian PCM in a minimal WAV so it can be played.
pub fn wav_from_pcm(pcm: &[u8], rate: u32, channels: u16) -> Vec<u8> {
    let block = channels.max(1) * 2;
    let byte_rate = rate * block as u32;
    let mut wav = Vec::with_capacity(44 + pcm.len());
    wav.extend(b"RIFF");
    wav.extend(((36 + pcm.len()) as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); // PCM
    wav.extend(channels.max(1).to_le_bytes());
    wav.extend(rate.to_le_bytes());
    wav.extend(byte_rate.to_le_bytes());
    wav.extend(block.to_le_bytes());
    wav.extend(16u16.to_le_bytes());
    wav.extend(b"data");
    wav.extend((pcm.len() as u32).to_le_bytes());
    wav.extend_from_slice(pcm);
    wav
}

pub fn startup() {
    play(0, "startup.wav", &[], &["Windows XP Print complete.wav", "Windows Print complete.wav"]);
}

pub fn tab() {
    play(1, "tab.wav", &[], &["Windows XP Ding.wav", "ding.wav"]);
}

pub fn click() {
    play(2, "click.wav", CLICK, &["Windows Navigation Start.wav", "Windows XP Start.wav"]);
}

/// Plays the user's own file, or else the one in the program, or else the first one that Windows
/// has. Does not wait for the end.
fn play(slot: usize, own: &str, embedded: &[u8], windows: &[&str]) {
    let mut player = PLAYER.lock().unwrap();
    let volume = player.volumes[slot];
    if volume <= 0.0 {
        return;
    }
    // A sound the user chose wins over the built-in one.
    if let Some(custom) = player.custom[slot].clone() {
        let mut sound = custom;
        if set_volume(&mut sound, volume * volume) {
            play_bytes(&mut player, sound);
            return;
        }
    }
    let file = player.files[slot].get_or_insert_with(|| {
        let own = std::env::current_exe().unwrap_or_default().with_file_name("sounds").join(own);
        let media = std::env::var_os("WINDIR").map_or("C:\\Windows".into(), PathBuf::from).join("Media");
        let windows = if embedded.is_empty() { windows } else { &[] };
        choose(&own, &media, windows).and_then(|f| std::fs::read(f).ok()).unwrap_or_else(|| embedded.to_vec())
    });
    let mut sound = file.clone();
    // Loudness is heard in steps, so half the slider is a quarter of the wave.
    if !set_volume(&mut sound, volume * volume) {
        return;
    }
    play_bytes(&mut player, sound);
}

/// Hands a ready WAV to Windows to play, keeping the bytes alive while it reads them.
fn play_bytes(player: &mut Player, sound: Vec<u8>) {
    unsafe {
        // Stops the last one, so that nothing reads it any more.
        let _ = PlaySoundW(PCWSTR::null(), None, Default::default());
        player.playing = sound;
        let data = PCWSTR(player.playing.as_ptr().cast());
        let _ = PlaySoundW(data, None, SND_MEMORY | SND_ASYNC | SND_NODEFAULT);
    }
}

/// Changes the samples of a WAV file. Returns false if it is not one that can be played.
fn set_volume(file: &mut [u8], volume: f32) -> bool {
    if file.len() < 12 || &file[..4] != b"RIFF" || &file[8..12] != b"WAVE" {
        return false;
    }
    let (mut at, mut bits, mut whole) = (12, 0, false);
    while at + 8 <= file.len() {
        let length = u32::from_le_bytes(file[at + 4..at + 8].try_into().unwrap()) as usize;
        let body = at + 8..(at + 8).saturating_add(length).min(file.len());
        if &file[at..at + 4] == b"fmt " && body.len() >= 16 {
            let number = |i: usize| u16::from_le_bytes([file[body.start + i], file[body.start + i + 1]]);
            // Plain numbers, not fractions or something compressed.
            whole = matches!(number(0), 1 | 0xFFFE);
            bits = number(14);
        } else if &file[at..at + 4] == b"data" {
            let samples = &mut file[body];
            match bits {
                16 if whole => samples.as_chunks_mut().0.iter_mut().for_each(|s| {
                    *s = ((i16::from_le_bytes(*s) as f32 * volume) as i16).to_le_bytes();
                }),
                8 if whole => samples.iter_mut().for_each(|s| *s = ((*s as f32 - 128.0) * volume + 128.0) as u8),
                _ => {} // Played as it is.
            }
            return true;
        }
        at = at.saturating_add(8 + length + length % 2);
    }
    false
}

fn choose(own: &Path, media: &Path, builtin: &[&str]) -> Option<PathBuf> {
    let builtin = builtin.iter().map(|name| media.join(name));
    std::iter::once(own.to_owned()).chain(builtin).find(|file| file.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volume_changes_only_the_samples() {
        let mut file = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\xBB\0\0\0\x77\x01\0\x02\0\x10\0".to_vec();
        file.extend(b"LIST\x03\0\0\0abc\0data\x04\0\0\0");
        let start = file.len();
        for sample in [1000i16, -30000] {
            file.extend(sample.to_le_bytes());
        }
        let before = file.clone();
        assert!(set_volume(&mut file, 0.5));
        assert_eq!(file[..start], before[..start]);
        assert_eq!(file[start..], [500i16.to_le_bytes(), (-15000i16).to_le_bytes()].concat());
        for length in 0..before.len() {
            set_volume(&mut before[..length].to_vec(), 0.5); // Cut off files are no problem.
        }
        assert!(!set_volume(&mut b"ID3 this is an mp3".to_vec(), 0.5));
        assert!(CLICK.is_empty() || set_volume(&mut CLICK.to_vec(), 0.5));
    }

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
