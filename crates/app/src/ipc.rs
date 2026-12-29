//! Pipe server for one game process. Waits for the agent, and waits again if it drops.
use protocol::{command_pipe, telemetry_pipe, Envelope, Message};
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;
use windows::core::HSTRING;
use windows::Win32::Foundation::{ERROR_PIPE_CONNECTED, HANDLE};
use windows::Win32::Storage::FileSystem::{
    FILE_FLAGS_AND_ATTRIBUTES, FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_INBOUND, PIPE_ACCESS_OUTBOUND,
};
use windows::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, GetNamedPipeClientProcessId, PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_WAIT,
};
use windows::Win32::System::IO::CancelSynchronousIo;

#[derive(Debug)]
pub enum Event {
    Connected,
    Message(Message),
    Disconnected,
    Problem(String),
}

type Outbox = Arc<Mutex<Option<Sender<String>>>>;

pub struct Session {
    pub pid: u32,
    pub events: Receiver<Event>,
    outbox: Outbox,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Session {
    /// `wake` is called after each event so the window can redraw.
    pub fn start(pid: u32, wake: impl Fn() + Send + 'static) -> Self {
        let (tx, events) = channel();
        let outbox = Outbox::default();
        let stop = Arc::new(AtomicBool::new(false));
        let thread = std::thread::spawn({
            let (outbox, stop) = (outbox.clone(), stop.clone());
            move || {
                let emit = |e| {
                    let _ = tx.send(e);
                    wake();
                };
                while !stop.load(Ordering::SeqCst) {
                    if let Err(e) = serve(pid, &outbox, &stop, &emit) {
                        if stop.load(Ordering::SeqCst) {
                            break;
                        }
                        emit(Event::Problem(e));
                        std::thread::sleep(Duration::from_secs(1));
                    }
                }
            }
        });
        Self { pid, events, outbox, stop, thread: Some(thread) }
    }

    /// Returns false when the agent is not connected.
    pub fn send(&self, envelope: &Envelope) -> bool {
        let line = serde_json::to_string(envelope).expect("commands always serialize");
        let outbox = self.outbox.lock().unwrap();
        outbox.as_ref().is_some_and(|tx| tx.send(line).is_ok())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let Some(thread) = self.thread.take() else { return };
        // The thread may be between two blocking calls, so repeat until it notices.
        for _ in 0..100 {
            if thread.is_finished() {
                break;
            }
            unsafe {
                let _ = CancelSynchronousIo(HANDLE(thread.as_raw_handle()));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

fn serve(pid: u32, outbox: &Outbox, stop: &AtomicBool, emit: &impl Fn(Event)) -> Result<(), String> {
    // Both pipes exist before the agent can open either of them.
    let commands = create(&command_pipe(pid), PIPE_ACCESS_OUTBOUND)?;
    let telemetry = create(&telemetry_pipe(pid), PIPE_ACCESS_INBOUND)?;
    for pipe in [&commands, &telemetry] {
        connect(pipe)?;
        if stop.load(Ordering::SeqCst) {
            return Ok(());
        }
        let mut client = 0;
        unsafe { GetNamedPipeClientProcessId(HANDLE(pipe.as_raw_handle()), &mut client) }
            .map_err(|e| e.to_string())?;
        if client != pid {
            return Err(format!("Refused a connection from another process (PID {client})"));
        }
    }

    let (tx, rx) = channel::<String>();
    *outbox.lock().unwrap() = Some(tx);
    let writer = std::thread::spawn(move || {
        let mut commands = commands;
        for line in rx {
            if commands.write_all(format!("{line}\n").as_bytes()).is_err() {
                break;
            }
        }
    });
    emit(Event::Connected);
    for line in BufReader::new(telemetry).lines() {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let Ok(line) = line else { break };
        match serde_json::from_str(&line) {
            Ok(message) => emit(Event::Message(message)),
            Err(e) => emit(Event::Problem(format!("Unreadable message from the agent: {e}"))),
        }
    }
    *outbox.lock().unwrap() = None; // ends the writer
    let _ = writer.join();
    emit(Event::Disconnected);
    Ok(())
}

fn create(name: &str, direction: FILE_FLAGS_AND_ATTRIBUTES) -> Result<File, String> {
    let handle = unsafe {
        CreateNamedPipeW(
            &HSTRING::from(name),
            direction | FILE_FLAG_FIRST_PIPE_INSTANCE,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            1,
            65536,
            65536,
            0,
            None,
        )
    };
    if handle.is_invalid() {
        let e = windows::core::Error::from_thread();
        return Err(format!("Could not open the connection (is Quiet Loader already running?): {e}"));
    }
    Ok(unsafe { File::from_raw_handle(handle.0) })
}

fn connect(pipe: &File) -> Result<(), String> {
    match unsafe { ConnectNamedPipe(HANDLE(pipe.as_raw_handle()), None) } {
        Err(e) if e.code() != ERROR_PIPE_CONNECTED.to_hresult() => Err(e.to_string()),
        _ => Ok(()),
    }
}
