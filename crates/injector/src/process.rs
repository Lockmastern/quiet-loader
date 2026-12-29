//! Detects processes that have a Mono runtime loaded.
use std::collections::HashMap;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HMODULE};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::ProcessStatus::{
    K32EnumProcessModulesEx, K32GetModuleFileNameExW, LIST_MODULES_ALL,
};
use windows::Win32::System::SystemInformation::{IMAGE_FILE_MACHINE, IMAGE_FILE_MACHINE_UNKNOWN};
use windows::Win32::System::Threading::{
    GetProcessTimes, IsWow64Process2, OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
    PROCESS_VM_READ,
};

pub const TARGET_EXE: &str = "Gorilla Tag.exe";
const MONO_DLLS: [&str; 3] = ["mono-2.0-bdwgc.dll", "mono-2.0-sgen.dll", "mono.dll"];

/// Closes a Win32 handle on drop.
pub struct Handle(pub HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Access {
    Ok,
    /// Windows refused to open the process, so Mono could not be confirmed.
    Denied,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonoProcess {
    pub pid: u32,
    pub name: String,
    pub is_64bit: bool,
    pub access: Access,
    pub mono_path: Option<PathBuf>,
}

impl MonoProcess {
    pub fn is_game(&self) -> bool {
        self.name.eq_ignore_ascii_case(TARGET_EXE)
    }
    pub fn can_inject(&self) -> bool {
        self.is_game() && self.is_64bit && self.access == Access::Ok && self.mono_path.is_some()
    }
}

/// How long a process has been running.
pub fn age(pid: u32) -> Option<Duration> {
    /// From 1601, where Windows starts counting, to 1970.
    const EPOCH: Duration = Duration::from_secs(11_644_473_600);
    let process = Handle(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?);
    let (mut start, mut other) = (FILETIME::default(), [FILETIME::default(); 3]);
    let [exit, kernel, user] = &mut other;
    unsafe { GetProcessTimes(process.0, &mut start, exit, kernel, user) }.ok()?;
    let ticks = (start.dwHighDateTime as u64) << 32 | start.dwLowDateTime as u64; // 100 ns each
    let start = Duration::from_micros(ticks / 10);
    Some((SystemTime::now().duration_since(UNIX_EPOCH).ok()? + EPOCH).saturating_sub(start))
}

pub struct Scan {
    pub mono: Vec<MonoProcess>,
    /// How many other processes could not be inspected.
    pub denied: usize,
}

/// Longest wait before a process without Mono is checked again.
const MAX_RECHECK: Duration = Duration::from_secs(30);

enum Finding {
    Mono(MonoProcess),
    Denied,
    Other,
}

struct Known {
    name: String,
    finding: Finding,
    checked: Instant,
    recheck: Duration,
}

/// Lists Mono processes repeatedly. Reading modules is the slow part, so results are
/// remembered and rechecked less and less often. The game itself is checked every time.
#[derive(Default)]
pub struct Scanner {
    known: HashMap<u32, Known>,
}

/// Runs a single scan.
pub fn scan() -> windows::core::Result<Scan> {
    Scanner::default().scan()
}

impl Scanner {
    /// An unreadable game process is listed as `Denied`; other unreadable processes are
    /// only counted, since they may not use Mono.
    pub fn scan(&mut self) -> windows::core::Result<Scan> {
        let snapshot = Handle(unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)? });
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut running = HashMap::new();
        let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) }.is_ok();
        while more {
            let len = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..len]);
            if !matches!(entry.th32ProcessID, 0 | 4) {
                running.insert(entry.th32ProcessID, name);
            }
            more = unsafe { Process32NextW(snapshot.0, &mut entry) }.is_ok();
        }

        // Windows reuses PIDs, so the name must match too.
        self.known.retain(|pid, k| running.get(pid) == Some(&k.name));
        for (pid, name) in running {
            let recheck = match self.known.get(&pid) {
                Some(k) if !name.eq_ignore_ascii_case(TARGET_EXE) && k.checked.elapsed() < k.recheck => continue,
                Some(k) => (k.recheck * 2).min(MAX_RECHECK),
                None => Duration::from_secs(2),
            };
            let finding = inspect(pid, &name);
            self.known.insert(pid, Known { name, finding, checked: Instant::now(), recheck });
        }

        let mut out = Scan { mono: Vec::new(), denied: 0 };
        for known in self.known.values() {
            match &known.finding {
                Finding::Mono(p) => out.mono.push(p.clone()),
                Finding::Denied => out.denied += 1,
                Finding::Other => {}
            }
        }
        out.mono.sort_by_key(|p| (!p.is_game(), p.name.to_lowercase(), p.pid));
        Ok(out)
    }
}

fn inspect(pid: u32, name: &str) -> Finding {
    let mut found =
        MonoProcess { pid, name: name.to_owned(), is_64bit: false, access: Access::Denied, mono_path: None };
    match unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, false, pid) } {
        Ok(h) => {
            let h = Handle(h);
            let Some((_, path)) = find_mono(h.0) else { return Finding::Other };
            found.is_64bit = is_64bit(h.0);
            found.access = Access::Ok;
            found.mono_path = Some(path);
            Finding::Mono(found)
        }
        Err(_) if found.is_game() => Finding::Mono(found),
        Err(_) => Finding::Denied,
    }
}

fn is_64bit(process: HANDLE) -> bool {
    let mut machine = IMAGE_FILE_MACHINE::default();
    unsafe { IsWow64Process2(process, &mut machine, None) }.is_ok()
        && machine == IMAGE_FILE_MACHINE_UNKNOWN
}

/// Returns the base address and file path of the Mono module, if loaded.
pub fn find_mono(process: HANDLE) -> Option<(usize, PathBuf)> {
    let mut modules = vec![HMODULE::default(); 1024];
    let mut needed = 0u32;
    loop {
        let bytes = (modules.len() * size_of::<HMODULE>()) as u32;
        let ok = unsafe {
            K32EnumProcessModulesEx(process, modules.as_mut_ptr(), bytes, &mut needed, LIST_MODULES_ALL.0)
        };
        if !ok.as_bool() {
            return None;
        }
        if needed <= bytes {
            break;
        }
        modules.resize(needed as usize / size_of::<HMODULE>() + 64, HMODULE::default());
    }
    modules.truncate(needed as usize / size_of::<HMODULE>());
    modules.into_iter().find_map(|module| {
        let mut buf = [0u16; 1024];
        let len = unsafe { K32GetModuleFileNameExW(Some(process), Some(module), &mut buf) } as usize;
        let path = PathBuf::from(OsString::from_wide(&buf[..len]));
        let file = path.file_name()?.to_str()?;
        MONO_DLLS
            .iter()
            .any(|m| file.eq_ignore_ascii_case(m))
            .then(|| (module.0 as usize, path.clone()))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn age_counts_from_the_start_of_the_process() {
        let age = super::age(std::process::id()).unwrap();
        assert!(age.as_secs() < 600, "{age:?}");
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(super::age(std::process::id()).unwrap() > age);
        assert!(super::age(1).is_none());
    }
}
