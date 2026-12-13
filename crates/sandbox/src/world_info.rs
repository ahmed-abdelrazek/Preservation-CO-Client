//! Original English world status line; all online values come from the session.
use sandbox_net::telemetry::Calendar;
pub fn line(
    server: &str,
    cell: Option<[u16; 2]>,
    ping: Option<u32>,
    fps: Option<u32>,
    date: Option<Calendar>,
) -> String {
    let cell = cell.map_or_else(|| "---,---".to_owned(), |[x, y]| format!("{x:03},{y:03}"));
    let ping = ping.map_or_else(|| "----".to_owned(), |p| format!("{p:04}"));
    let fps = fps.map_or_else(|| "--".to_owned(), |f| format!("{f:02}"));
    let date = date.map_or_else(|| "--/--/---- --- --:--".to_owned(), Calendar::label);
    format!("[{server}] ({cell}) Ping: {ping}; Fps: {fps}; {date}")
}
#[cfg(test)]
#[path = "tests/world_info.rs"]
mod tests;
