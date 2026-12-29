//! F8 anywhere in Windows, also while the game is in front.
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_F8};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, PostThreadMessageW, MSG, WM_HOTKEY, WM_QUIT};

/// Registered until dropped.
pub struct Hotkey {
    presses: Receiver<()>,
    thread: Option<u32>,
}

impl Hotkey {
    /// `wake` is called after each press.
    pub fn f8(wake: impl Fn() + Send + 'static) -> Self {
        let (ready, started) = channel();
        let (press, presses) = channel();
        std::thread::spawn(move || unsafe {
            // Windows reports the key to the thread that asked for it.
            let registered = RegisterHotKey(None, 1, MOD_NOREPEAT, VK_F8.0 as u32).is_ok();
            let _ = ready.send(registered.then(|| GetCurrentThreadId()));
            if !registered {
                return;
            }
            let mut message = MSG::default();
            while GetMessageW(&mut message, None, 0, 0).as_bool() {
                if message.message == WM_HOTKEY {
                    let _ = press.send(());
                    wake();
                }
            }
            let _ = UnregisterHotKey(None, 1);
        });
        Self { presses, thread: started.recv().ok().flatten() }
    }

    /// Whether the key was pressed since the last call.
    pub fn poll(&self) -> Result<bool, &'static str> {
        if self.thread.is_none() {
            return Err("Another program already uses F8, so the panic key is off.");
        }
        match self.presses.try_recv() {
            Ok(()) => Ok(true),
            Err(TryRecvError::Empty | TryRecvError::Disconnected) => Ok(false),
        }
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        if let Some(thread) = self.thread {
            let _ = unsafe { PostThreadMessageW(thread, WM_QUIT, WPARAM(0), LPARAM(0)) };
        }
    }
}
