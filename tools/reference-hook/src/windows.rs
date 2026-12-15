//! Narrow adaptation of the 5721 loader/routing design; no 5721 offsets or cipher.
//! Only the process created by this invocation may be inspected or modified.
use reference_hook::pe::{Image, SocketApi};
use std::{
    ffi::{c_void, OsStr, OsString},
    fs::{File, OpenOptions},
    io::{Read, Write},
    mem::{size_of, zeroed},
    os::windows::{
        ffi::{OsStrExt, OsStringExt},
        fs::OpenOptionsExt,
        io::AsRawHandle,
    },
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Handle = *mut c_void;
#[repr(C)]
struct Module {
    size: u32,
    id: u32,
    pid: u32,
    global: u32,
    process: u32,
    base: *mut u8,
    length: u32,
    handle: Handle,
    name: [u16; 256],
    path: [u16; 260],
}
#[link(name = "kernel32")]
extern "system" {
    fn CloseHandle(h: Handle) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Module32FirstW(snapshot: Handle, entry: *mut Module) -> i32;
    fn Module32NextW(snapshot: Handle, entry: *mut Module) -> i32;
    fn GetModuleHandleW(name: *const u16) -> Handle;
    fn GetModuleHandleExW(flags: u32, address: *const u16, module: *mut Handle) -> i32;
    fn GetModuleFileNameW(module: Handle, buffer: *mut u16, size: u32) -> u32;
    fn GetProcAddress(module: Handle, name: *const u8) -> *mut c_void;
    fn LoadLibraryW(name: *const u16) -> Handle;
    fn LoadLibraryExW(name: *const u16, file: Handle, flags: u32) -> Handle;
    fn FreeLibrary(module: Handle) -> i32;
    fn VirtualAllocEx(
        process: Handle,
        at: *mut c_void,
        size: usize,
        kind: u32,
        protection: u32,
    ) -> *mut c_void;
    fn VirtualFreeEx(process: Handle, at: *mut c_void, size: usize, kind: u32) -> i32;
    fn VirtualProtectEx(
        process: Handle,
        at: *mut c_void,
        size: usize,
        protection: u32,
        old: *mut u32,
    ) -> i32;
    fn ReadProcessMemory(
        process: Handle,
        at: *const c_void,
        buffer: *mut c_void,
        size: usize,
        read: *mut usize,
    ) -> i32;
    fn WriteProcessMemory(
        process: Handle,
        at: *mut c_void,
        buffer: *const c_void,
        size: usize,
        written: *mut usize,
    ) -> i32;
    fn CreateRemoteThread(
        process: Handle,
        security: *const c_void,
        stack: usize,
        start: *mut c_void,
        parameter: *mut c_void,
        flags: u32,
        id: *mut u32,
    ) -> Handle;
    fn WaitForSingleObject(handle: Handle, milliseconds: u32) -> u32;
    fn GetExitCodeThread(thread: Handle, code: *mut u32) -> i32;
}
#[link(name = "advapi32")]
extern "system" {
    fn CryptAcquireContextW(
        context: *mut usize,
        container: *const u16,
        provider: *const u16,
        kind: u32,
        flags: u32,
    ) -> i32;
    fn CryptCreateHash(
        context: usize,
        algorithm: u32,
        key: usize,
        flags: u32,
        hash: *mut usize,
    ) -> i32;
    fn CryptHashData(hash: usize, bytes: *const u8, count: u32, flags: u32) -> i32;
    fn CryptGetHashParam(
        hash: usize,
        parameter: u32,
        bytes: *mut u8,
        count: *mut u32,
        flags: u32,
    ) -> i32;
    fn CryptDestroyHash(hash: usize) -> i32;
    fn CryptReleaseContext(context: usize, flags: u32) -> i32;
}
struct OwnedHandle(Handle);
impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn check(ok: bool, operation: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(format!("{operation}: {}", std::io::Error::last_os_error()).into())
    }
}
fn wide(value: &OsStr) -> Vec<u16> {
    value.encode_wide().chain(Some(0)).collect()
}
fn text(value: &[u16]) -> OsString {
    OsString::from_wide(&value[..value.iter().position(|c| *c == 0).unwrap_or(value.len())])
}

fn modules(pid: u32) -> Result<Vec<Module>> {
    unsafe {
        // Windows documents ERROR_BAD_LENGTH while the loader list changes.
        // A DLL load just completed here; retry that one transient error only.
        let mut attempts = 0;
        let raw = loop {
            let raw = CreateToolhelp32Snapshot(8 | 16, pid);
            if raw != -1isize as Handle {
                break raw;
            }
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() != Some(24) || attempts >= 40 {
                return Err(format!("Snapshot modules: {error}").into());
            }
            attempts += 1;
            std::thread::sleep(Duration::from_millis(25));
        };
        let snapshot = OwnedHandle(raw);
        let mut entry: Module = zeroed();
        entry.size = size_of::<Module>() as u32;
        check(
            Module32FirstW(snapshot.0, &mut entry) != 0,
            "Read first module",
        )?;
        let mut result = Vec::new();
        loop {
            result.push(entry);
            entry = zeroed();
            entry.size = size_of::<Module>() as u32;
            if Module32NextW(snapshot.0, &mut entry) == 0 {
                break;
            }
            if result.len() > 1024 {
                return Err("Too many modules".into());
            }
        }
        Ok(result)
    }
}
fn find<'a>(entries: &'a [Module], name: &OsStr) -> Result<&'a Module> {
    entries
        .iter()
        .find(|m| {
            text(&m.name)
                .to_string_lossy()
                .eq_ignore_ascii_case(&name.to_string_lossy())
        })
        .ok_or_else(|| format!("Module not ready: {}", name.to_string_lossy()).into())
}
fn sha256(bytes: &[u8]) -> Result<String> {
    unsafe {
        let mut context = 0;
        check(
            CryptAcquireContextW(&mut context, null(), null(), 24, 0xf0000000) != 0,
            "Acquire SHA256 provider",
        )?;
        let mut hash = 0;
        let result = (|| {
            check(
                CryptCreateHash(context, 0x800c, 0, 0, &mut hash) != 0,
                "Create SHA256",
            )?;
            check(
                CryptHashData(hash, bytes.as_ptr(), bytes.len() as u32, 0) != 0,
                "Hash file",
            )?;
            let mut digest = [0; 32];
            let mut size = 32;
            check(
                CryptGetHashParam(hash, 2, digest.as_mut_ptr(), &mut size, 0) != 0 && size == 32,
                "Read SHA256",
            )?;
            Ok(digest.iter().map(|v| format!("{v:02x}")).collect())
        })();
        if hash != 0 {
            CryptDestroyHash(hash);
        }
        CryptReleaseContext(context, 0);
        result
    }
}
fn locked(path: &Path, expected: Option<&str>) -> Result<(File, Vec<u8>)> {
    let mut file = OpenOptions::new().read(true).share_mode(1).open(path)?;
    if file.metadata()?.len() > 64 * 1024 * 1024 {
        return Err("Image exceeds 64 MiB".into());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)?;
    if let Some(hash) = expected {
        if sha256(&bytes)? != hash {
            return Err(format!("Unsupported binary: {}", path.display()).into());
        }
    }
    Image::parse(&bytes)?;
    Ok((file, bytes))
}

/// Resolve forwarded LoadLibraryW relative to its actual owner in the child.
fn remote_loader(entries: &[Module]) -> Result<usize> {
    unsafe {
        let kernel = GetModuleHandleW(wide(OsStr::new("kernel32.dll")).as_ptr());
        let function = GetProcAddress(kernel, c"LoadLibraryW".as_ptr().cast());
        check(!function.is_null(), "Resolve LoadLibraryW")?;
        let mut owner = null_mut();
        check(
            GetModuleHandleExW(6, function.cast(), &mut owner) != 0,
            "Find LoadLibraryW owner",
        )?;
        let mut path = [0u16; 32768];
        let length = GetModuleFileNameW(owner, path.as_mut_ptr(), path.len() as u32);
        check(
            length > 0 && length < path.len() as u32,
            "Read loader owner path",
        )?;
        let name = PathBuf::from(text(&path));
        let remote = find(
            entries,
            name.file_name().ok_or("Missing loader module name")?,
        )?;
        let offset = (function as usize)
            .checked_sub(owner as usize)
            .ok_or("Invalid loader address")?;
        if offset >= remote.length as usize {
            return Err("Loader offset outside module".into());
        }
        Ok(remote.base as usize + offset)
    }
}
fn load_hook(child: &Child, dll: &Path, entries: &[Module]) -> Result<(u32, [u32; 6])> {
    unsafe {
        // Map exports without running DLL code or resolving its dependencies here.
        let local = LoadLibraryExW(wide(dll.as_os_str()).as_ptr(), null_mut(), 1);
        check(!local.is_null(), "Map hook exports")?;
        let names = [
            c"LabConnect",
            c"LabSend",
            c"LabRecv",
            c"LabClose",
            c"LabTrace",
            c"LabWire",
        ];
        let mut offsets = [0u32; 6];
        for (index, name) in names.iter().enumerate() {
            let function = GetProcAddress(local, name.as_ptr().cast());
            offsets[index] = (function as usize)
                .checked_sub(local as usize)
                .filter(|n| *n > 0 && *n < 64 * 1024 * 1024)
                .unwrap_or(0) as u32;
        }
        FreeLibrary(local);
        if offsets.contains(&0) {
            return Err("Missing routing/trace exports".into());
        }
        let path = wide(dll.as_os_str());
        let size = path.len() * 2;
        let process = child.as_raw_handle();
        let remote = VirtualAllocEx(process, null_mut(), size, 0x3000, 4);
        check(!remote.is_null(), "Allocate remote DLL path")?;
        let mut written = 0;
        if WriteProcessMemory(process, remote, path.as_ptr().cast(), size, &mut written) == 0
            || written != size
        {
            VirtualFreeEx(process, remote, 0, 0x8000);
            return Err("Write remote DLL path failed".into());
        }
        let loader = remote_loader(entries)?;
        let thread = CreateRemoteThread(
            process,
            null(),
            0,
            loader as *mut c_void,
            remote,
            0,
            null_mut(),
        );
        if thread.is_null() {
            VirtualFreeEx(process, remote, 0, 0x8000);
            return Err("Create hook loader thread failed".into());
        }
        let thread = OwnedHandle(thread);
        // On timeout the outer owner kills its child before releasing process memory.
        check(
            WaitForSingleObject(thread.0, 10000) == 0,
            "Wait for hook loader",
        )?;
        VirtualFreeEx(process, remote, 0, 0x8000);
        let mut base = 0;
        check(
            GetExitCodeThread(thread.0, &mut base) != 0 && base != 0,
            "Load hook DLL",
        )?;
        if WaitForSingleObject(process, 0) != 0x102 {
            return Err(
                format!("Client exited during hook loading (thread result 0x{base:08x})").into(),
            );
        }
        let entries = modules(child.id())?;
        let loaded = find(&entries, dll.file_name().ok_or("Missing hook name")?)?;
        if PathBuf::from(text(&loaded.path)).canonicalize()? != dll
            || loaded.base as usize != base as usize
            || offsets.iter().any(|offset| *offset >= loaded.length)
        {
            return Err("Loaded hook identity/address mismatch".into());
        }
        Ok((base, offsets))
    }
}
fn install(
    child: &mut Child,
    dll: &Path,
    images: &[(PathBuf, Vec<u8>)],
    trace: bool,
) -> Result<(usize, u32, u32)> {
    let start = Instant::now();
    let entries = loop {
        if child.try_wait()?.is_some() {
            return Err("New client exited before hook setup".into());
        }
        if let Ok(entries) = modules(child.id()) {
            if find(&entries, images[0].0.file_name().unwrap()).is_ok()
                && remote_loader(&entries).is_ok()
            {
                break entries;
            }
        }
        if start.elapsed() > Duration::from_secs(20) {
            return Err("Client modules not ready within 20 seconds".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    };
    let mut slots = Vec::new();
    for (path, bytes) in images {
        let module = match find(&entries, path.file_name().ok_or("Missing image name")?) {
            Ok(module) => module,
            Err(_) if path.file_name() == Some(OsStr::new("Net.dll")) => {
                println!("Net.dll is not loaded; using the verified Conquer.exe Winsock path. No DLL is force-loaded.");
                continue;
            }
            Err(error) => return Err(error),
        };
        let image = Image::parse(bytes)?;
        if PathBuf::from(text(&module.path)).canonicalize()? != *path || image.size != module.length
        {
            return Err(format!(
                "Remote module identity mismatch: {} (PE size {}, mapped {})",
                path.display(),
                image.size,
                module.length
            )
            .into());
        }
        for (rva, api) in image.socket_slots()? {
            if trace || api == SocketApi::Connect {
                slots.push((module.base as usize + rva as usize, api));
            }
        }
    }
    if slots.is_empty() {
        return Err("No verified connect imports found".into());
    }
    let (base, offsets) = load_hook(child, dll, &entries)?;
    let addresses = offsets.map(|offset| base.checked_add(offset).ok_or("Hook address overflow"));
    let mut replacements = [0; 6];
    for (index, address) in addresses.into_iter().enumerate() {
        replacements[index] = address?;
    }
    // Validate every current pointer before touching any slot. No function bytes,
    // cipher keys, login packets, Flash checks or self-address guards are patched.
    let entries = modules(child.id())?;
    let mut expected = vec![Vec::new(); 4];
    unsafe {
        for name in ["wsock32.dll", "ws2_32.dll"] {
            let local = LoadLibraryW(wide(OsStr::new(name)).as_ptr());
            if local.is_null() {
                return Err("Winsock module unavailable".into());
            }
            for (index, api) in [c"connect", c"send", c"recv", c"closesocket"]
                .iter()
                .enumerate()
            {
                let target = GetProcAddress(local, api.as_ptr().cast());
                let mut owner = null_mut();
                let identified =
                    !target.is_null() && GetModuleHandleExW(6, target.cast(), &mut owner) != 0;
                if identified {
                    let mut path = [0; 32768];
                    let n = GetModuleFileNameW(owner, path.as_mut_ptr(), path.len() as u32);
                    if n > 0 && n < path.len() as u32 {
                        let path = PathBuf::from(text(&path));
                        if let Ok(remote) = find(&entries, path.file_name().unwrap()) {
                            let delta = target as usize - owner as usize;
                            if delta < remote.length as usize {
                                expected[index].push(remote.base as usize + delta);
                            }
                        }
                    }
                }
            }
            FreeLibrary(local);
        }
        for &(slot, api) in &slots {
            let mut pointer = 0u32;
            let mut read = 0;
            check(
                ReadProcessMemory(
                    child.as_raw_handle(),
                    slot as *const c_void,
                    (&mut pointer as *mut u32).cast(),
                    4,
                    &mut read,
                ) != 0
                    && read == 4,
                "Read connect import",
            )?;
            if !expected[api.index()].contains(&(pointer as usize)) {
                return Err("Socket import differs from original Winsock export".into());
            }
        }
        for &(slot, api) in &slots {
            let replacement = replacements[api.index()];
            let mut old = 0;
            let mut written = 0;
            check(
                VirtualProtectEx(child.as_raw_handle(), slot as *mut c_void, 4, 4, &mut old) != 0,
                "Unprotect import slot",
            )?;
            let ok = WriteProcessMemory(
                child.as_raw_handle(),
                slot as *mut c_void,
                (&replacement as *const u32).cast(),
                4,
                &mut written,
            ) != 0
                && written == 4;
            let mut ignored = 0;
            let restored = VirtualProtectEx(
                child.as_raw_handle(),
                slot as *mut c_void,
                4,
                old,
                &mut ignored,
            ) != 0;
            check(ok && restored, "Write/protect connect import")?;
        }
    }
    Ok((slots.len(), replacements[4], replacements[5]))
}

use monitor::{monitor, read_remote, snapshot};
mod monitor;
pub use launcher::run;
mod launcher;
use fixture::*;
mod fixture;
