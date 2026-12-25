//! Minimal OS clipboard text access without external dependencies.

#[cfg(target_os = "windows")]
mod imp {
    use std::ffi::c_void;

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    const MAX_CHARS: usize = 8192;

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
            let ptr = GlobalLock(handle) as *const u16;
            if ptr.is_null() {
                return None;
            }
            let mut len = 0;
            while len < MAX_CHARS && *ptr.add(len) != 0 {
                len += 1;
            }
            let slice = std::slice::from_raw_parts(ptr, len);
            let text = String::from_utf16_lossy(slice);
            GlobalUnlock(handle);
            Some(text)
        }
    }

    pub fn set_text(text: &str) {
        let mut utf16: Vec<u16> = text.encode_utf16().take(MAX_CHARS).collect();
        utf16.push(0);
        let bytes = utf16.len() * std::mem::size_of::<u16>();
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return;
            }
            let _guard = ClipboardGuard;
            if EmptyClipboard() == 0 {
                return;
            }
            let mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
            if mem.is_null() {
                return;
            }
            let dst = GlobalLock(mem) as *mut u16;
            if dst.is_null() {
                GlobalFree(mem);
                return;
            }
            std::ptr::copy_nonoverlapping(utf16.as_ptr(), dst, utf16.len());
            GlobalUnlock(mem);
            if SetClipboardData(CF_UNICODETEXT, mem).is_null() {
                GlobalFree(mem);
            }
        }
    }
}

#[cfg(not(target_os = "windows"))]
mod imp {
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::sync::{Mutex, OnceLock};

    const MAX_BYTES: usize = 32 * 1024;
    static FALLBACK: OnceLock<Mutex<String>> = OnceLock::new();

    fn fallback() -> &'static Mutex<String> {
        FALLBACK.get_or_init(|| Mutex::new(String::new()))
    }

    pub fn get_text() -> Option<String> {
        for (cmd, args) in [
            ("wl-paste", &["--no-newline"][..]),
            ("xclip", &["-selection", "clipboard", "-o"][..]),
            ("xsel", &["--clipboard", "--output"][..]),
        ] {
            if let Ok(output) = Command::new(cmd).args(args).output()
                && output.status.success()
                && output.stdout.len() <= MAX_BYTES
                && let Ok(text) = String::from_utf8(output.stdout)
            {
                return Some(text);
            }
        }
        fallback().lock().ok().map(|s| s.clone())
    }

    pub fn set_text(text: &str) {
        if let Ok(mut guard) = fallback().lock() {
            *guard = text.to_owned();
        }
        for (cmd, args) in [
            ("wl-copy", &[][..]),
            ("xclip", &["-selection", "clipboard"][..]),
            ("xsel", &["--clipboard", "--input"][..]),
        ] {
            if let Ok(mut child) = Command::new(cmd)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                if let Some(mut stdin) = child.stdin.take() {
                    let _ = stdin.write_all(text.as_bytes());
                }
                if child.wait().is_ok_and(|status| status.success()) {
                    return;
                }
            }
        }
    }
}

pub fn get_text() -> Option<String> {
    imp::get_text()
}

pub fn set_text(text: &str) {
    imp::set_text(text);
}
