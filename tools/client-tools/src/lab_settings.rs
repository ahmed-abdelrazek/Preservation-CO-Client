//! Explicit Linux/Wine private lab launcher. Applies the already-authorized
//! punishment-off data flag (and opt-in 10x weapon proficiency scaling) to its
//! own child, never a discovered host process.
use crate::Result;
use std::ffi::OsString;

#[cfg(any(target_os = "linux", test))]
const WEAPON_SKILL_EXP_ADDR: u64 = 0x004d83b8;

#[cfg(any(target_os = "linux", test))]
const ORIGINAL_WEAPON_SKILL_EXP: [u32; 20] = [
    0, 1200, 68000, 250000, 640000, 1600000, 4000000, 10000000, 22000000, 40000000, 90000000,
    95000000, 142500000, 213750000, 320625000, 480937500, 721406250, 1082109375, 1623164062,
    2100000000,
];

#[cfg(any(target_os = "linux", test))]
fn parse_weapon_exp_divisor(raw: &str) -> Result<u32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(10);
    }
    let divisor: u32 = trimmed
        .parse()
        .map_err(|_| format!("Invalid weapon EXP divisor in marker file: {trimmed:?}"))?;
    if !(1..=10_000).contains(&divisor) {
        return Err(format!("Weapon EXP divisor {divisor} out of valid range 1..=10000").into());
    }
    Ok(divisor)
}

#[cfg(any(target_os = "linux", test))]
fn scaled_weapon_skill_exp(original: &[u32; 20], divisor: u32) -> [u32; 20] {
    let mut scaled = [0u32; 20];
    for (index, &value) in original.iter().enumerate() {
        scaled[index] = if index == 0 {
            0
        } else {
            (value / divisor).max(1)
        };
    }
    scaled
}

#[cfg(target_os = "linux")]
fn encode_u32_table(values: &[u32; 20]) -> [u8; 80] {
    let mut bytes = [0u8; 80];
    for (index, value) in values.iter().enumerate() {
        bytes[index * 4..(index + 1) * 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes
}

#[cfg(target_os = "linux")]
fn map_covers(maps: &str, addr: u64, len: u64, require_write: bool) -> bool {
    let Some(end_addr) = addr.checked_add(len) else {
        return false;
    };
    maps.lines().any(|line| {
        let mut columns = line.split_whitespace();
        let Some((start, end)) = columns.next().and_then(|s| s.split_once('-')) else {
            return false;
        };
        let range = u64::from_str_radix(start, 16)
            .ok()
            .zip(u64::from_str_radix(end, 16).ok());
        let permissions = columns.next().unwrap_or("");
        let has_perm = if require_write {
            permissions.starts_with("rw")
        } else {
            permissions.starts_with('r') && line.ends_with("MsgServer.exe")
        };
        range.is_some_and(|(start, end)| addr >= start && end_addr <= end) && has_perm
    })
}

#[cfg(target_os = "linux")]
pub fn run(args: &[OsString]) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::{
        fs, io,
        os::unix::fs::FileExt,
        path::Path,
        process::{Child, Command},
        thread,
        time::{Duration, Instant},
    };
    if args.len() != 1
        || std::env::var("CONQUER_LAB_NATIVE_SETTINGS").as_deref() != Ok("punishment-off")
    {
        return Err("lab-native-game <new-report> requires the explicit private container punishment-off profile".into());
    }
    let root = Path::new("/tmp/server/GameServer");
    if !Path::new("/lab/PREPARED.json").is_file() || !root.is_dir() {
        return Err("Prepared private lab required".into());
    }
    let exe = root.join("MsgServer.exe");
    let digest = sandbox_net::crypto::digest_hex(Sha256::digest(fs::read(&exe)?));
    if digest != "38c676e1db7e9918ca354cd1372d87e77ce0edd28373a2524e04689a709e8351" {
        return Err("Native server identity differs from the reviewed punishment profile".into());
    }
    let report = Path::new(&args[0]);
    let parent = report
        .parent()
        .ok_or("Missing lab evidence directory")?
        .canonicalize()?;
    if !parent.starts_with("/lab/logs") || report.exists() {
        return Err("Use a new /lab/logs report".into());
    }
    struct Owned(Child);
    impl Drop for Owned {
        fn drop(&mut self) {
            let _ = self.0.kill();
            let _ = self.0.wait();
        }
    }
    let weapon_exp_marker = Path::new("/lab/weapon-exp-10x.enabled");
    let weapon_exp_divisor = if weapon_exp_marker.is_file() {
        Some(parse_weapon_exp_divisor(&fs::read_to_string(
            weapon_exp_marker,
        )?)?)
    } else {
        None
    };
    let mut child = Owned(Command::new("wine").arg(&exe).current_dir(root).spawn()?);
    let pid = child.0.id();
    let address = 0x004f74e7_u64;
    let deadline = Instant::now() + Duration::from_secs(180);
    let previous = loop {
        if let Some(status) = child.0.try_wait()? {
            return Err(format!("Native server exited before settings: {status}").into());
        }
        let maps = fs::read_to_string(format!("/proc/{pid}/maps"))?;
        let image = maps
            .lines()
            .any(|line| line.starts_with("00400000-") && line.ends_with("MsgServer.exe"));
        let writable = map_covers(&maps, address, 1, true);
        let weapon_table_mapped =
            weapon_exp_divisor.is_none() || map_covers(&maps, WEAPON_SKILL_EXP_ADDR, 80, false);
        let ready = fs::read_to_string("/proc/net/tcp")?.lines().any(|line| {
            let columns: Vec<_> = line.split_whitespace().collect();
            columns
                .get(1)
                .is_some_and(|address| address.ends_with(":16B8"))
                && columns.get(3) == Some(&"0A")
        });
        if image && writable && weapon_table_mapped && ready {
            let memory = fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(format!("/proc/{pid}/mem"))?;
            let mut flag = [255];
            if memory.read_at(&mut flag, address)? != 1 || ![0, 1].contains(&flag[0]) {
                return Err("Unexpected native punishment flag".into());
            }
            let previous = flag[0];
            if memory.write_at(&[0], address)? != 1
                || memory.read_at(&mut flag, address)? != 1
                || flag[0] != 0
            {
                return Err("Native punishment read-back failed".into());
            }
            if let Some(divisor) = weapon_exp_divisor {
                let expected = encode_u32_table(&ORIGINAL_WEAPON_SKILL_EXP);
                let mut current = [0u8; 80];
                if memory.read_at(&mut current, WEAPON_SKILL_EXP_ADDR)? != 80 || current != expected
                {
                    return Err("Unexpected native weapon skill EXP table".into());
                }
                let updated = encode_u32_table(&scaled_weapon_skill_exp(
                    &ORIGINAL_WEAPON_SKILL_EXP,
                    divisor,
                ));
                let mut read_back = [0u8; 80];
                if memory.write_at(&updated, WEAPON_SKILL_EXP_ADDR)? != 80
                    || memory.read_at(&mut read_back, WEAPON_SKILL_EXP_ADDR)? != 80
                    || read_back != updated
                {
                    return Err("Native weapon skill EXP read-back failed".into());
                }
            }
            break previous;
        }
        if Instant::now() >= deadline {
            return Err(
                "Owned native process did not expose the reviewed image/data mapping".into(),
            );
        }
        thread::sleep(Duration::from_millis(20));
    };
    let mut receipt = serde_json::json!({
        "schema": 1,
        "ownedChildOnly": true,
        "pid": pid,
        "binarySha256": digest,
        "imageBase": "0x400000",
        "flagRva": "0xf74e7",
        "before": previous,
        "after": 0,
        "weaponExp10x": weapon_exp_divisor.is_some(),
        "executableUnchanged": true
    });
    if let Some(divisor) = weapon_exp_divisor {
        receipt["weaponExpRva"] = serde_json::json!("0xd83b8");
        receipt["weaponExpDivisor"] = serde_json::json!(divisor);
    }
    serde_json::to_writer_pretty(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(report)?,
        &receipt,
    )?;
    println!("Native private-lab punishment verified OFF for owned process {pid}");
    if let Some(divisor) = weapon_exp_divisor {
        println!(
            "Native private-lab weapon proficiency EXP verified {divisor}x easier for owned process {pid}"
        );
    }
    let status = child.0.wait()?;
    if !status.success() {
        return Err(io::Error::other(format!("Native game exited: {status}")).into());
    }
    Ok(())
}
#[cfg(not(target_os = "linux"))]
pub fn run(_args: &[OsString]) -> Result<()> {
    Err("lab-native-game is only for the explicit Linux/Wine private container; use the documented VM helper on Windows".into())
}

#[cfg(test)]
#[path = "tests/lab_settings.rs"]
mod tests;
