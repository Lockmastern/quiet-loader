//! Asks GitHub whether there is a newer version. Sends nothing about the user, and never downloads one.
use std::ffi::c_void;
use std::sync::mpsc::{channel, Receiver};
use windows::core::{w, Error, Result, PCWSTR};
use windows::Win32::Networking::WinHttp::*;

/// Where people get it. Never taken from an answer.
pub const PAGE: &str = "https://github.com/Lockmastern/quiet-loader/releases/latest";
const HOST: PCWSTR = w!("api.github.com");
const PATH: PCWSTR = w!("/repos/Lockmastern/quiet-loader/releases/latest");
const MOST: usize = 1 << 20;

/// The newest version, such as "0.6.0". `None` without a connection.
pub fn ask(wake: impl FnOnce() + Send + 'static) -> Receiver<Option<String>> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        let answer = unsafe { download() }.ok();
        let _ = tx.send(answer.and_then(|body| newest(&body)));
        wake();
    });
    rx
}

fn newest(body: &[u8]) -> Option<String> {
    let release: serde_json::Value = serde_json::from_slice(body).ok()?;
    let version = numbers(release.get("tag_name")?.as_str()?)?;
    Some(version.map(|n| n.to_string()).join("."))
}

fn numbers(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.trim_start_matches('v').split('.').map(|n| n.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

pub fn is_newer(version: &str, than: &str) -> bool {
    matches!((numbers(version), numbers(than)), (Some(a), Some(b)) if a > b)
}

struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Self> {
        if handle.is_null() { Err(Error::from_thread()) } else { Ok(Self(handle)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

unsafe fn download() -> Result<Vec<u8>> {
    // GitHub wants a name, and this one is the same for everybody.
    let session = Handle::new(WinHttpOpen(w!("QuietLoader"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
    WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 10000)?;
    let connection = Handle::new(WinHttpConnect(session.0, HOST, 443, 0))?;
    let request = WinHttpOpenRequest(connection.0, w!("GET"), PATH, None, None, std::ptr::null(), WINHTTP_FLAG_SECURE);
    let request = Handle::new(request)?;
    WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
    WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;
    let (mut status, mut size) = (0u32, 4u32);
    let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
    WinHttpQueryHeaders(request.0, what, None, Some((&raw mut status).cast()), &mut size, std::ptr::null_mut())?;
    let mut body = Vec::new();
    while status == 200 && body.len() < MOST {
        let (mut part, mut read) = ([0u8; 8192], 0);
        WinHttpReadData(request.0, part.as_mut_ptr().cast(), part.len() as u32, &mut read)?;
        if read == 0 {
            break;
        }
        body.extend_from_slice(&part[..read as usize]);
    }
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer("0.10.0", "0.9.9") && is_newer("v1.0.0", "0.6.0"));
        assert!(!is_newer("0.6.0", "0.6.0") && !is_newer("0.5.9", "0.6.0") && !is_newer("nonsense", "0.6.0"));
        assert_eq!(newest(br#"{"tag_name":"v0.6.1","html_url":"https://example.com"}"#).as_deref(), Some("0.6.1"));
        for bad in [&br#"{"message":"Not Found"}"#[..], b"", b"<html>", br#"{"tag_name":"v1 <b>"}"#] {
            assert_eq!(newest(bad), None);
        }
    }

    /// Needs a connection: cargo test asks_github -- --ignored
    #[test]
    #[ignore]
    fn asks_github() {
        println!("{:?}", ask(|| {}).recv().unwrap());
    }
}
