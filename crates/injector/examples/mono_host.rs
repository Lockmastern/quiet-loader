//! Test helper: a process that hosts the game's Mono runtime without the game.
//! Usage: mono_host <game folder>. Runs until stdin closes.
use std::ffi::{c_char, c_void, CString};
use std::io::Read;
use windows::core::{s, PCSTR};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA};

fn main() {
    let game = std::env::args().nth(1).expect("game folder");
    let c = |s: String| CString::new(s).unwrap();
    let dll = c(format!("{game}\\MonoBleedingEdge\\EmbedRuntime\\mono-2.0-bdwgc.dll"));
    let managed = c(format!("{game}\\Gorilla Tag_Data\\Managed"));
    let etc = c(format!("{game}\\MonoBleedingEdge\\etc"));
    unsafe {
        let mono = LoadLibraryA(PCSTR(dll.as_ptr().cast())).expect("load mono");
        let set_dirs: extern "C" fn(*const c_char, *const c_char) =
            std::mem::transmute(GetProcAddress(mono, s!("mono_set_dirs")).unwrap());
        let set_path: extern "C" fn(*const c_char) =
            std::mem::transmute(GetProcAddress(mono, s!("mono_set_assemblies_path")).unwrap());
        let init: extern "C" fn(*const c_char, *const c_char) -> *mut c_void =
            std::mem::transmute(GetProcAddress(mono, s!("mono_jit_init_version")).unwrap());
        set_dirs(managed.as_ptr(), etc.as_ptr());
        set_path(managed.as_ptr());
        let domain = init(c"host".as_ptr(), c"v4.0.30319".as_ptr());
        assert!(!domain.is_null());
    }
    println!("ready");
    let _ = std::io::stdin().read(&mut [0u8; 1]);
}
