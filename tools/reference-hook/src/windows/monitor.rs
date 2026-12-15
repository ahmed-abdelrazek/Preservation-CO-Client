use super::*;
pub(super) fn snapshot(child: &Child, address: u32) -> Result<[u32; 16]> {
    let mut values = [0u32; 16];
    let mut read = 0;
    unsafe {
        check(
            ReadProcessMemory(
                child.as_raw_handle(),
                address as *const c_void,
                values.as_mut_ptr().cast(),
                64,
                &mut read,
            ) != 0
                && read == 64,
            "Read game counters",
        )?;
    }
    if values[0] != 1 {
        return Err("Unsupported trace snapshot".into());
    }
    Ok(values)
}

pub(super) fn read_remote(child: &Child, address: u32, bytes: &mut [u8]) -> Result<()> {
    let mut read = 0;
    unsafe {
        check(
            ReadProcessMemory(
                child.as_raw_handle(),
                address as *const c_void,
                bytes.as_mut_ptr().cast(),
                bytes.len(),
                &mut read,
            ) != 0
                && read == bytes.len(),
            "Read owned-child wire journal",
        )
    }
}
pub(super) fn drain_wire(
    child: &Child,
    address: u32,
    file: &mut File,
    copied: &mut usize,
) -> Result<(u32, u32)> {
    let mut header = [0; 16];
    read_remote(child, address, &mut header)?;
    let used = u32::from_le_bytes(header[4..8].try_into()?) as usize;
    let dropped = u32::from_le_bytes(header[8..12].try_into()?);
    if used < *copied || used > reference_hook::wire::CAPACITY {
        return Err("Invalid journal bounds".into());
    }
    if used > *copied {
        let mut bytes = vec![0; used - *copied];
        read_remote(
            child,
            address
                .checked_add(16 + *copied as u32)
                .ok_or("Wire address overflow")?,
            &mut bytes,
        )?;
        file.write_all(&bytes)?;
        file.flush()?;
        *copied = used;
    }
    Ok((used as u32, dropped))
}
pub(super) fn monitor(
    child: &mut Child,
    dll: &Path,
    address: u32,
    wire_address: u32,
    capture: bool,
) -> Result<()> {
    let path = dll
        .parent()
        .unwrap()
        .join(format!("game-trace-{}.log", child.id()));
    let mut log = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    println!("Game counters: {} (120-second limit)", path.display());
    let start = Instant::now();
    let mut wire = if capture {
        let path = dll
            .parent()
            .unwrap()
            .join(format!("game-wire-{}.bin", child.id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        file.write_all(b"COWIRE01")?;
        let mut written = 0;
        unsafe {
            check(
                WriteProcessMemory(
                    child.as_raw_handle(),
                    wire_address as *mut c_void,
                    1u32.to_le_bytes().as_ptr().cast(),
                    4,
                    &mut written,
                ) != 0
                    && written == 4,
                "Enable game-only capture",
            )?;
        }
        println!("Private game-only stream journal: {}", path.display());
        Some(file)
    } else {
        None
    };
    let mut copied = 0;
    let mut wire_status = (0, 0);
    let mut previous = [u32::MAX; 16];
    for _ in 0..120 {
        if let Some(exit) = child.try_wait()? {
            writeln!(log, "client_exit={exit}")?;
            break;
        }
        let v = snapshot(child, address)?;
        if let Some(file) = wire.as_mut() {
            wire_status = drain_wire(child, wire_address, file, &mut copied)?;
        }
        if v != previous {
            // Counters are approximate across concurrent socket calls; final
            // stable samples establish byte counts without reading packet data.
            writeln!(log, "t={} connects={} result={} error={} sends={} sent={} send_result={} send_error={} recvs={} received={} recv_result={} recv_error={} closes={} first_receive={}",
                start.elapsed().as_secs(), v[2], v[3] as i32, v[4], v[5], v[6], v[7] as i32, v[8], v[9], v[10], v[11] as i32, v[12], v[13], v[14])?;
            previous = v;
        }
        std::thread::sleep(Duration::from_secs(1));
    }
    if let Some(file) = wire.as_mut() {
        if child.try_wait()?.is_none() {
            let mut written = 0;
            unsafe {
                check(
                    WriteProcessMemory(
                        child.as_raw_handle(),
                        wire_address as *mut c_void,
                        0u32.to_le_bytes().as_ptr().cast(),
                        4,
                        &mut written,
                    ) != 0
                        && written == 4,
                    "Disable game-only capture",
                )?;
            }
            std::thread::sleep(Duration::from_millis(50));
            wire_status = drain_wire(child, wire_address, file, &mut copied)?;
        }
        writeln!(
            log,
            "wire_bytes={} wire_dropped={} account_bytes_excluded=true",
            wire_status.0, wire_status.1
        )?;
        if wire_status.1 != 0 {
            return Err("Wire capture dropped records; cannot certify stream continuity".into());
        }
    }
    writeln!(
        log,
        "monitor_end; original client is left running if still open"
    )?;
    Ok(())
}
