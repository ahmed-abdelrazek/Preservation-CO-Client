//! Opt-in lifecycle trace for diagnosing server-owned despawns. Set the
//! `CONQUER_NET_TRACE` environment variable to append short lines to
//! `conquer-net-trace.log` in the temporary directory. Off by default; it
//! records only packet kinds, identities and coordinates, never credentials.
use std::{io::Write, sync::OnceLock, time::Instant};
static LOG: OnceLock<Option<(std::path::PathBuf, Instant)>> = OnceLock::new();
pub fn line(args: std::fmt::Arguments<'_>) {
    let Some((path, start)) = LOG.get_or_init(|| {
        std::env::var_os("CONQUER_NET_TRACE").map(|_| {
            (
                std::env::temp_dir().join("conquer-net-trace.log"),
                Instant::now(),
            )
        })
    }) else {
        return;
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "{:9.3} {args}", start.elapsed().as_secs_f32());
    }
}
