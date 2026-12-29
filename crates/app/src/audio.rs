//! Soundboard and music playback to a chosen output device.
//!
//! Any file is decoded to 16-bit PCM with Media Foundation (so mp3, wav, m4a and more all work),
//! then played through the classic `waveOut` API, which can target a specific device without COM
//! on the playback side. Point the device at a virtual audio cable set as the game's microphone
//! and your friends hear it; leave it on the default and only you do.
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;
use windows::core::PCWSTR;
use windows::Win32::Media::Audio::{
    waveOutClose, waveOutGetDevCapsW, waveOutGetNumDevs, waveOutOpen, waveOutPause, waveOutPrepareHeader,
    waveOutReset, waveOutRestart, waveOutUnprepareHeader, waveOutWrite, HWAVEOUT, MIDI_WAVE_OPEN_TYPE,
    WAVEFORMATEX, WAVEHDR, WAVEOUTCAPSW, WAVE_FORMAT_PCM, WHDR_DONE,
};
use windows::Win32::Media::MediaFoundation::{
    MFCreateMediaType, MFCreateSourceReaderFromURL, MFShutdown, MFStartup, IMFSourceReader, MFAudioFormat_PCM,
    MFMediaType_Audio, MFSTARTUP_LITE, MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND, MF_MT_MAJOR_TYPE,
    MF_MT_SUBTYPE, MF_SOURCE_READERF_ENDOFSTREAM, MF_SOURCE_READER_FIRST_AUDIO_STREAM, MF_VERSION,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

/// Sound the soundboard and music player share. The names are what the device picker shows.
#[derive(Default, Clone)]
pub struct Status {
    /// The track now playing, if any.
    pub track: Option<String>,
    pub paused: bool,
}

enum Cmd {
    Device(Option<String>),
    Volume(f32),
    /// Play this one file now (soundboard).
    Clip(PathBuf, f32),
    /// Play these in order (music).
    Folder(Vec<PathBuf>, f32),
    Pause,
    Next,
    Stop,
}

struct Engine {
    tx: Sender<Cmd>,
    status: Arc<Mutex<Status>>,
}

static ENGINE: OnceLock<Engine> = OnceLock::new();

fn engine() -> &'static Engine {
    ENGINE.get_or_init(|| {
        let (tx, rx) = channel();
        let status = Arc::new(Mutex::new(Status::default()));
        let theirs = status.clone();
        std::thread::spawn(move || {
            let mut worker = Worker { rx, status: theirs, device: None, volume: 1.0, queue: Vec::new(), index: 0 };
            worker.run();
        });
        Engine { tx, status }
    })
}

pub fn status() -> Status {
    engine().status.lock().unwrap().clone()
}
pub fn set_device(name: Option<String>) {
    let _ = engine().tx.send(Cmd::Device(name));
}
pub fn set_volume(volume: f32) {
    let _ = engine().tx.send(Cmd::Volume(volume));
}
pub fn play_clip(path: PathBuf, volume: f32) {
    let _ = engine().tx.send(Cmd::Clip(path, volume));
}
pub fn play_folder(paths: Vec<PathBuf>, volume: f32) {
    let _ = engine().tx.send(Cmd::Folder(paths, volume));
}
pub fn pause() {
    let _ = engine().tx.send(Cmd::Pause);
}
pub fn next() {
    let _ = engine().tx.send(Cmd::Next);
}
pub fn stop() {
    let _ = engine().tx.send(Cmd::Stop);
}

/// The output devices, with the system default first. The others are offered by name.
pub fn output_devices() -> Vec<String> {
    let mut names = vec!["System default".to_owned()];
    unsafe {
        for id in 0..waveOutGetNumDevs() {
            let mut caps = WAVEOUTCAPSW::default();
            if waveOutGetDevCapsW(id as usize, &mut caps, size_of::<WAVEOUTCAPSW>() as u32) == 0 {
                names.push(device_name(&caps));
            }
        }
    }
    names
}

/// The device's name, copied out of the packed caps struct first so the field stays aligned.
fn device_name(caps: &WAVEOUTCAPSW) -> String {
    let pname = caps.szPname;
    let end = pname.iter().position(|&c| c == 0).unwrap_or(pname.len());
    String::from_utf16_lossy(&pname[..end])
}

enum End {
    Done,
    Next,
    Stop,
    Replaced,
}

struct Worker {
    rx: Receiver<Cmd>,
    status: Arc<Mutex<Status>>,
    device: Option<String>,
    volume: f32,
    queue: Vec<PathBuf>,
    index: usize,
}

impl Worker {
    fn run(&mut self) {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            let _ = MFStartup(MF_VERSION, MFSTARTUP_LITE);
        }
        loop {
            // Nothing to play: wait for the next command.
            let Ok(first) = self.rx.recv() else { break };
            self.apply(first);
            while let Ok(cmd) = self.rx.try_recv() {
                self.apply(cmd);
            }
            while self.index < self.queue.len() {
                self.set_status(self.queue.get(self.index).map(name_of), false);
                match unsafe { self.play_current() } {
                    End::Done | End::Next => self.index += 1,
                    End::Stop => {
                        self.queue.clear();
                        self.index = 0;
                    }
                    End::Replaced => {} // The queue already points at the new track.
                }
            }
            self.set_status(None, false);
        }
        unsafe {
            let _ = MFShutdown();
        }
    }

    fn apply(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::Device(name) => self.device = name.filter(|n| n != "System default"),
            Cmd::Volume(v) => self.volume = v,
            Cmd::Clip(path, v) => {
                self.volume = v;
                self.queue = vec![path];
                self.index = 0;
            }
            Cmd::Folder(paths, v) => {
                self.volume = v;
                self.queue = paths;
                self.index = 0;
            }
            Cmd::Next => self.index += 1,
            Cmd::Stop => {
                self.queue.clear();
                self.index = 0;
            }
            Cmd::Pause => {} // Only means something while a track is playing.
        }
    }

    fn set_status(&self, track: Option<String>, paused: bool) {
        *self.status.lock().unwrap() = Status { track, paused };
    }

    /// Plays the current track, watching for commands. Returns why it ended.
    unsafe fn play_current(&mut self) -> End {
        let path = self.queue[self.index].clone();
        let Some((pcm, rate, channels)) = decode(&path) else { return End::Done };
        let scaled = scale(pcm, self.volume * self.volume);
        let device = self.device_index();

        let block = channels.max(1) * 2;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: channels.max(1),
            nSamplesPerSec: rate.max(8000),
            wBitsPerSample: 16,
            nBlockAlign: block,
            nAvgBytesPerSec: rate.max(8000) * block as u32,
            cbSize: 0,
        };
        let mut handle = HWAVEOUT::default();
        if waveOutOpen(Some(&mut handle), device, &format, None, None, MIDI_WAVE_OPEN_TYPE(0)) != 0 {
            return End::Done;
        }
        let mut header = WAVEHDR {
            lpData: windows::core::PSTR(scaled.as_ptr() as *mut u8),
            dwBufferLength: scaled.len() as u32,
            ..Default::default()
        };
        let ok = waveOutPrepareHeader(handle, &mut header, size_of::<WAVEHDR>() as u32) == 0
            && waveOutWrite(handle, &mut header, size_of::<WAVEHDR>() as u32) == 0;

        let mut reason = End::Done;
        let mut paused = false;
        if ok {
            loop {
                if header.dwFlags & WHDR_DONE != 0 {
                    break;
                }
                match self.rx.try_recv() {
                    Ok(Cmd::Pause) => {
                        paused = !paused;
                        let _ = if paused { waveOutPause(handle) } else { waveOutRestart(handle) };
                        self.set_status(Some(name_of(&path)), paused);
                    }
                    Ok(Cmd::Volume(v)) => self.volume = v, // Takes effect on the next track.
                    Ok(Cmd::Device(name)) => self.device = name.filter(|n| n != "System default"),
                    Ok(Cmd::Next) => {
                        reason = End::Next;
                        break;
                    }
                    Ok(Cmd::Stop) => {
                        reason = End::Stop;
                        break;
                    }
                    Ok(cmd @ (Cmd::Clip(..) | Cmd::Folder(..))) => {
                        self.apply(cmd);
                        reason = End::Replaced;
                        break;
                    }
                    Err(TryRecvError::Disconnected) => {
                        reason = End::Stop;
                        break;
                    }
                    Err(TryRecvError::Empty) => std::thread::sleep(Duration::from_millis(15)),
                }
            }
        }
        let _ = waveOutReset(handle);
        let _ = waveOutUnprepareHeader(handle, &mut header, size_of::<WAVEHDR>() as u32);
        let _ = waveOutClose(handle);
        reason
    }

    /// The waveOut id for the chosen device, or the mapper (default) when none matches.
    fn device_index(&self) -> u32 {
        const WAVE_MAPPER: u32 = 0xFFFF_FFFF;
        let Some(wanted) = &self.device else { return WAVE_MAPPER };
        unsafe {
            for id in 0..waveOutGetNumDevs() {
                let mut caps = WAVEOUTCAPSW::default();
                if waveOutGetDevCapsW(id as usize, &mut caps, size_of::<WAVEOUTCAPSW>() as u32) == 0
                    && device_name(&caps) == *wanted
                {
                    return id;
                }
            }
        }
        WAVE_MAPPER
    }
}

/// The track's name without the folder or extension.
fn name_of(path: &PathBuf) -> String {
    path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
}

/// Loudness is heard in steps, so the caller passes volume squared.
fn scale(mut pcm: Vec<u8>, volume: f32) -> Vec<u8> {
    if (volume - 1.0).abs() > 0.001 {
        for sample in pcm.as_chunks_mut::<2>().0 {
            *sample = ((i16::from_le_bytes(*sample) as f32 * volume) as i16).to_le_bytes();
        }
    }
    pcm
}

/// Decodes any Media-Foundation-supported file to interleaved 16-bit PCM. Returns the samples, the
/// sample rate and the channel count.
unsafe fn decode(path: &Path) -> Option<(Vec<u8>, u32, u16)> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let reader: IMFSourceReader = MFCreateSourceReaderFromURL(PCWSTR(wide.as_ptr()), None).ok()?;
    let stream = MF_SOURCE_READER_FIRST_AUDIO_STREAM.0 as u32;

    let wanted = MFCreateMediaType().ok()?;
    wanted.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Audio).ok()?;
    wanted.SetGUID(&MF_MT_SUBTYPE, &MFAudioFormat_PCM).ok()?;
    reader.SetCurrentMediaType(stream, None, &wanted).ok()?;

    let actual = reader.GetCurrentMediaType(stream).ok()?;
    let rate = actual.GetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND).unwrap_or(44100);
    let channels = actual.GetUINT32(&MF_MT_AUDIO_NUM_CHANNELS).unwrap_or(2) as u16;

    let mut out = Vec::new();
    loop {
        let mut flags = 0u32;
        let mut sample = None;
        reader.ReadSample(stream, 0, None, Some(&mut flags), None, Some(&mut sample)).ok()?;
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            break;
        }
        let Some(sample) = sample else { continue };
        let Ok(buffer) = sample.ConvertToContiguousBuffer() else { continue };
        let mut ptr = std::ptr::null_mut();
        let mut len = 0u32;
        if buffer.Lock(&mut ptr, None, Some(&mut len)).is_ok() {
            out.extend_from_slice(std::slice::from_raw_parts(ptr, len as usize));
            let _ = buffer.Unlock();
        }
        // A safety cap, about 10 minutes of CD-quality stereo.
        if out.len() > 300_000_000 {
            break;
        }
    }
    (!out.is_empty()).then_some((out, rate, channels))
}
