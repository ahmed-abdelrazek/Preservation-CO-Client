//! Explicitly remembered account names only; passwords never enter this format.
use crate::assets::Result;
use std::{fs, path::Path};
pub fn read(path: &Path) -> Result<Vec<String>> {
    let data = match fs::metadata(path) {
        Ok(meta) if meta.len() <= 16 * 1024 => fs::read(path)?,
        Ok(_) => return Err("Account history exceeds size limit".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let names: Vec<String> = serde_json::from_slice(&data)?;
    validate(&names)?;
    Ok(names)
}
fn validate(names: &[String]) -> Result<()> {
    if names.len() > 10
        || names.iter().enumerate().any(|(i, n)| {
            n.is_empty()
                || n.trim() != n
                || n.chars().count() > 15
                || n.chars().any(char::is_control)
                || names[..i].iter().any(|old| old.eq_ignore_ascii_case(n))
        })
    {
        return Err("Invalid account history".into());
    }
    Ok(())
}
pub fn write(path: &Path, names: &[String]) -> Result<()> {
    validate(names)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let temporary = path.with_extension(format!("{}.tmp", std::process::id()));
    let result = (|| -> Result<()> {
        fs::write(&temporary, serde_json::to_vec_pretty(names)?)?;
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}
#[cfg(test)]
#[path = "tests/account_history.rs"]
mod tests;
