//! Blurs whatever is behind the window, using the acrylic effect built into Windows.
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::ffi::c_void;
use windows::core::{s, w, BOOL};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows::Win32::Graphics::Gdi::{GetStockObject, InvalidateRect, BLACK_BRUSH};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD};
use windows::Win32::UI::WindowsAndMessaging::{SetClassLongPtrW, GCLP_HBRBACKGROUND};

const ACCENT_POLICY: u32 = 19;
const ACRYLIC: i32 = 4;

#[repr(C)]
struct Policy {
    state: i32,
    flags: i32,
    /// Alpha, blue, green, red. Windows ignores the effect if alpha is 0.
    tint: u32,
    animation: i32,
}

#[repr(C)]
struct Attribute {
    id: u32,
    data: *mut c_void,
    size: usize,
}

/// Returns false if the window has to stay solid. The documented acrylic setting turns solid
/// whenever the window loses focus, which is most of the time next to a game, so this uses
/// the older call that keeps the blur.
pub fn enable(window: &impl HasWindowHandle) -> bool {
    let Ok(handle) = window.window_handle() else { return false };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else { return false };
    let hwnd = HWND(handle.hwnd.get() as *mut c_void);
    transparency_allowed() && blur(hwnd)
}

/// The "Transparency effects" switch in Windows Settings.
fn transparency_allowed() -> bool {
    let mut on = 1u32;
    let mut size = size_of::<u32>() as u32;
    // On failure the value keeps its default, which is also Windows' default.
    let _ = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut on).cast()),
            Some(&mut size),
        )
    };
    on != 0
}

fn blur(hwnd: HWND) -> bool {
    type SetAttribute = unsafe extern "system" fn(HWND, *mut Attribute) -> BOOL;
    let mut policy = Policy { state: ACRYLIC, flags: 0, tint: 0x10_14_10_10, animation: 0 };
    let mut attribute =
        Attribute { id: ACCENT_POLICY, data: (&raw mut policy).cast(), size: size_of::<Policy>() };
    unsafe {
        let Ok(user32) = GetModuleHandleW(w!("user32.dll")) else { return false };
        let Some(function) = GetProcAddress(user32, s!("SetWindowCompositionAttribute")) else { return false };
        let set: SetAttribute = std::mem::transmute(function);
        // Windows 10 has no rounded corners and reports an error, which is fine.
        let round = DWMWCP_ROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const round).cast(),
            size_of_val(&round) as u32,
        );
        // Windows keeps its own opaque layer under the DirectX one. Its black has zero alpha, so
        // painting that layer black, now and after every resize, makes it see-through.
        SetClassLongPtrW(hwnd, GCLP_HBRBACKGROUND, GetStockObject(BLACK_BRUSH).0 as isize);
        let _ = InvalidateRect(Some(hwnd), None, true);
        set(hwnd, &mut attribute).as_bool()
    }
}
