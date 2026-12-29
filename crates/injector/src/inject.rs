//! Runs the stub in the target process and reports how far it got.
use crate::process::{find_mono, Handle};
use crate::stub::{build_with_len, Slot, BLOCK_SIZE, DONE, EXPORTS, STEPS};
use std::ffi::c_void;
use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::Diagnostics::Debug::{
    FlushInstructionCache, ReadProcessMemory, WriteProcessMemory,
};
use windows::Win32::System::Memory::{
    VirtualAllocEx, VirtualFreeEx, VirtualProtectEx, MEM_COMMIT, MEM_RELEASE, MEM_RESERVE,
    PAGE_EXECUTE_READ, PAGE_PROTECTION_FLAGS, PAGE_READWRITE,
};
use windows::Win32::System::Threading::{
    CreateRemoteThread, OpenProcess, WaitForSingleObject, PROCESS_CREATE_THREAD,
    PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE,
};

const TIMEOUT_MS: u32 = 10_000;

#[derive(Debug, thiserror::Error)]
pub enum InjectError {
    #[error("Windows would not open the game process ({0}). If the game runs as administrator, run Quiet Loader the same way.")]
    Open(windows::core::Error),
    #[error("Mono is not loaded in that process yet. Wait for the game to finish starting.")]
    NoMono,
    #[error("could not read the Mono DLL: {0}")]
    MonoFile(String),
    #[error("could not write to the game process: {0}")]
    Memory(windows::core::Error),
    #[error("could not start a thread in the game: {0}")]
    Thread(windows::core::Error),
    #[error("timed out after 10 seconds during: {0}")]
    Timeout(&'static str),
    #[error("stopped at: {step} (Mono status {status})")]
    Step { step: &'static str, status: u32 },
    #[error("the entry point threw an exception: {0}")]
    Exception(String),
}

pub struct Request<'a> {
    pub pid: u32,
    pub dll: &'a [u8],
    /// Name Mono shows for the in-memory image.
    pub image_name: &'a str,
    pub namespace: &'a str,
    pub class: &'a str,
    pub method: &'a str,
}

struct Remote {
    process: HANDLE,
    base: *mut c_void,
    keep: bool,
}
impl Remote {
    fn alloc(process: HANDLE, size: usize) -> Result<Self, InjectError> {
        let base = unsafe {
            VirtualAllocEx(process, None, size, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE)
        };
        if base.is_null() {
            return Err(InjectError::Memory(windows::core::Error::from_thread()));
        }
        Ok(Self { process, base, keep: false })
    }
    fn write(&self, bytes: &[u8]) -> Result<(), InjectError> {
        unsafe { WriteProcessMemory(self.process, self.base, bytes.as_ptr().cast(), bytes.len(), None) }
            .map_err(InjectError::Memory)
    }
}
impl Drop for Remote {
    fn drop(&mut self) {
        if !self.keep {
            unsafe {
                let _ = VirtualFreeEx(self.process, self.base, 0, MEM_RELEASE);
            }
        }
    }
}

/// Loads the assembly and calls its static, parameterless entry point.
/// `log` receives progress lines.
pub fn inject(req: &Request, mut log: impl FnMut(String)) -> Result<(), InjectError> {
    let access = PROCESS_CREATE_THREAD
        | PROCESS_QUERY_INFORMATION
        | PROCESS_VM_OPERATION
        | PROCESS_VM_READ
        | PROCESS_VM_WRITE;
    let process = Handle(unsafe { OpenProcess(access, false, req.pid) }.map_err(InjectError::Open)?);
    let (mono_base, mono_path) = find_mono(process.0).ok_or(InjectError::NoMono)?;
    log(format!("Found Mono at {mono_base:#x}"));

    let mono = std::fs::read(&mono_path).map_err(|e| InjectError::MonoFile(e.to_string()))?;
    let names = EXPORTS.map(|(n, _)| n);
    let rvas = crate::exports::resolve(&mono, &names).map_err(InjectError::MonoFile)?;
    log(format!("Resolved {} Mono functions", rvas.len()));

    // Data region: slots, strings, then the assembly bytes.
    let mut data = vec![0u8; BLOCK_SIZE];
    let mut strings = Vec::new();
    for (slot, text) in [
        (Slot::NamePtr, req.image_name),
        (Slot::NamespacePtr, req.namespace),
        (Slot::ClassPtr, req.class),
        (Slot::MethodPtr, req.method),
    ] {
        strings.push((slot, data.len()));
        data.extend_from_slice(text.as_bytes());
        data.push(0);
    }
    data.resize(data.len().next_multiple_of(16), 0);
    strings.push((Slot::DllPtr, data.len()));
    data.extend_from_slice(req.dll);

    let mut block = Remote::alloc(process.0, data.len())?;
    let mut set = |slot: Slot, v: u64| data[slot.offset()..][..8].copy_from_slice(&v.to_le_bytes());
    for (name, slot) in EXPORTS {
        set(slot, mono_base as u64 + rvas[name] as u64);
    }
    for (slot, at) in strings {
        set(slot, block.base as u64 + at as u64);
    }
    block.write(&data)?;

    let code = build_with_len(req.dll.len() as u32);
    let mut stub = Remote::alloc(process.0, code.len())?;
    stub.write(&code)?;
    let mut old = PAGE_PROTECTION_FLAGS::default();
    unsafe {
        VirtualProtectEx(process.0, stub.base, code.len(), PAGE_EXECUTE_READ, &mut old)
            .map_err(InjectError::Memory)?;
        let _ = FlushInstructionCache(process.0, Some(stub.base), code.len());
    }
    log(format!("Wrote {} KB to the game", data.len() / 1024));

    let start = unsafe {
        std::mem::transmute::<*mut c_void, unsafe extern "system" fn(*mut c_void) -> u32>(stub.base)
    };
    let thread = Handle(
        unsafe { CreateRemoteThread(process.0, None, 0, Some(start), Some(block.base), 0, None) }
            .map_err(InjectError::Thread)?,
    );
    let wait = unsafe { WaitForSingleObject(thread.0, TIMEOUT_MS) };

    let mut slots = [0u64; Slot::Count as usize];
    let read = unsafe {
        ReadProcessMemory(process.0, block.base, slots.as_mut_ptr().cast(), BLOCK_SIZE, None)
    };
    let step = slots[Slot::Step as usize];
    let step_name = STEPS.get(step as usize).copied().unwrap_or("unknown step");
    if wait != WAIT_OBJECT_0 {
        // The thread may still be running this code, so the memory must stay.
        block.keep = true;
        stub.keep = true;
        return Err(InjectError::Timeout(step_name));
    }
    read.map_err(InjectError::Memory)?;
    if slots[Slot::Exception as usize] != 0 {
        let text = read_c_string(process.0, slots[Slot::ExceptionUtf8 as usize]);
        return Err(InjectError::Exception(text));
    }
    if step != DONE {
        let status = slots[Slot::Status as usize] as u32;
        return Err(InjectError::Step { step: step_name, status });
    }
    log("Entry point ran successfully".into());
    Ok(())
}

fn read_c_string(process: HANDLE, address: u64) -> String {
    let mut out = Vec::new();
    while address != 0 && out.len() < 4096 {
        let mut byte = [0u8; 1];
        let at = (address + out.len() as u64) as *const c_void;
        let ok = unsafe { ReadProcessMemory(process, at, byte.as_mut_ptr().cast(), 1, None) };
        if ok.is_err() || byte[0] == 0 {
            break;
        }
        out.push(byte[0]);
    }
    if out.is_empty() {
        return "no details available".into();
    }
    String::from_utf8_lossy(&out).into_owned()
}
