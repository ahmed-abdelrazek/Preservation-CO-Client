//! Minimal OS clipboard text access without external dependencies.

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    use super::{MAX_CHARS, decode_text};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(hwnd_new_owner: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
        fn SetClipboardData(format: u32, mem: *mut c_void) -> *mut c_void;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalAlloc(flags: u32, bytes: usize) -> *mut c_void;
        fn GlobalSize(mem: *mut c_void) -> usize;
        fn GlobalLock(mem: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(mem: *mut c_void) -> i32;
        fn GlobalFree(mem: *mut c_void) -> *mut c_void;
    }

    struct ClipboardGuard;
    impl Drop for ClipboardGuard {
        fn drop(&mut self) {
            unsafe {
                CloseClipboard();
            }
        }
    }

    pub fn get_text() -> Option<String> {
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let _guard = ClipboardGuard;
            let handle = GetClipboardData(CF_UNICODETEXT);
            if handle.is_null() {
                return None;
            }
            let size = GlobalSize(handle);
            if size < 2 || !size.is_multiple_of(2) {
                return None;
            }
            let ptr = GlobalLock(handle) as *const u16;
            if ptr.is_null() {
                return None;
            }
            // GlobalLock keeps this allocation stable until GlobalUnlock.
            let text = decode_text(ptr, size / 2);
            GlobalUnlock(handle);
            text
        }
    }

    pub fn set_text(window: &winit::window::Window, text: &str) -> bool {
        let Ok(handle) = window.window_handle() else {
            return false;
        };
        let RawWindowHandle::Win32(owner) = handle.as_raw() else {
            return false;
        };
        let mut utf16: Vec<u16> = text.encode_utf16().take(MAX_CHARS + 1).collect();
        if utf16.len() > MAX_CHARS || utf16.contains(&0) {
            return false;
        }
        utf16.push(0);
        let bytes = utf16.len() * std::mem::size_of::<u16>();
        unsafe {
            if OpenClipboard(owner.hwnd.get() as *mut c_void) == 0 {
                return false;
            }
            let _guard = ClipboardGuard;
            let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if mem.is_null() {
                return false;
            }
            let dst = GlobalLock(mem) as *mut u16;
            if dst.is_null() {
                GlobalFree(mem);
                return false;
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
            GlobalUnlock(mem);
            // Only a successful SetClipboardData transfers ownership.
            if EmptyClipboard() == 0 || SetClipboardData(CF_UNICODETEXT, mem).is_null() {
                GlobalFree(mem);
                return false;
            }
            true
        }
    }
}

#[cfg(any(windows, test))]
const MAX_CHARS: usize = 8192;

#[cfg(any(windows, test))]
// Safety: ptr must be readable for units UTF-16 code units or up to the first NUL.
unsafe fn decode_text(ptr: *const u16, units: usize) -> Option<String> {
    for i in 0..units.min(MAX_CHARS + 1) {
        if unsafe { *ptr.add(i) } == 0 {
            return String::from_utf16(unsafe { std::slice::from_raw_parts(ptr, i) }).ok();
        }
    }
    None
}

#[test]
fn clipboard_requires_bounded_terminated_utf16() {
    let decode = |s: &[u16]| unsafe { decode_text(s.as_ptr(), s.len()) };
    assert_eq!(decode(&[]), None);
    assert_eq!(decode(&[65]), None);
    assert_eq!(decode(&[0xd800, 0]), None);
    assert_eq!(decode(&[65, 0, 66]).as_deref(), Some("A"));
    let mut full = vec![65; MAX_CHARS];
    full.push(0);
    assert_eq!(decode(&full).unwrap().len(), MAX_CHARS);
    full.insert(0, 65);
    assert_eq!(decode(&full), None);
}

#[cfg(windows)]
pub use imp::{get_text, set_text};

#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::Worker;

pub enum Action {
    Copy,
    Cut,
    Paste,
}
