//! Local presentation bindings; item identities and ownership stay server-owned.
use crate::assets::Result;
use sandbox_net::social::Social;
use std::path::{Path, PathBuf};
/// Native HUD 0x436338 advances ItemUse once per 50 ms, without looping.
pub fn use_frame(elapsed: std::time::Duration) -> Option<usize> {
    let frame = elapsed.as_millis() / 50;
    (frame < 9).then_some(frame as usize)
}
pub use crate::enums::hotbar::Binding;
#[derive(Clone, Default)]
pub struct Bar {
    pub slots: [Option<Binding>; 10],
    profile: Option<(String, u32, PathBuf)>,
}
impl Bar {
    pub fn select_profile(&mut self, settings: &Path, realm: &str, identity: u32) -> Result<bool> {
        if self
            .profile
            .as_ref()
            .is_some_and(|(r, id, _)| r == realm && *id == identity)
        {
            return Ok(false);
        }
        let key = realm
            .as_bytes()
            .iter()
            .take(64)
            .map(|b| format!("{b:02x}"))
            .collect::<String>();
        let path = settings.with_file_name(format!("hotbar-{key}-{identity}.json"));
        self.slots = [None; 10];
        self.profile = Some((realm.to_owned(), identity, path.clone()));
        if path.exists() {
            if std::fs::metadata(&path)?.len() > 4096 {
                return Err("Shortcut cache exceeds limit".into());
            }
            self.slots = decode(&std::fs::read(path)?)?;
        }
        Ok(true)
    }
    pub fn save(&self) -> Result<()> {
        if let Some((_, _, path)) = &self.profile {
            let slots = self.slots.map(|slot| match slot {
                Some(Binding::Social(a)) => serde_json::json!({"action":a.id()}),
                Some(Binding::Skill(id)) => serde_json::json!({"skill":id}),
                Some(Binding::Consumable(kind)) => serde_json::json!({"item":kind}),
                None => serde_json::Value::Null,
            });
            std::fs::write(
                path,
                serde_json::to_vec(&serde_json::json!({"schema":1,"slots":slots}))?,
            )?;
        }
        Ok(())
    }
    pub fn drop_binding(
        &mut self,
        source: Option<usize>,
        binding: Binding,
        target: Option<usize>,
    ) -> Result<()> {
        if source.is_some_and(|s| s >= 10 || self.slots[s] != Some(binding))
            || target.is_some_and(|t| t >= 10)
        {
            return Err("Shortcut changed during dragging".into());
        }
        match (source, target) {
            (Some(a), Some(b)) => self.slots.swap(a, b),
            (None, Some(b)) => self.slots[b] = Some(binding),
            (Some(a), None) => self.slots[a] = None,
            (None, None) => return Ok(()),
        }
        self.save()
    }
    pub fn item_types(&self) -> Vec<u32> {
        self.slots
            .iter()
            .filter_map(|b| match b {
                Some(Binding::Consumable(kind)) => Some(*kind),
                _ => None,
            })
            .collect()
    }
}
fn decode(bytes: &[u8]) -> Result<[Option<Binding>; 10]> {
    let value: serde_json::Value = serde_json::from_slice(bytes)?;
    if value["schema"] != 1 {
        return Err("Unknown shortcut cache schema".into());
    }
    let slots = value["slots"]
        .as_array()
        .filter(|s| s.len() == 10)
        .ok_or("Shortcut cache needs ten cells")?;
    let mut result = [None; 10];
    for (i, slot) in slots.iter().enumerate() {
        result[i] = if slot.is_null() {
            None
        } else if let Some(id) = slot["action"].as_u64() {
            Some(Binding::Social(
                Social::from_id(id.try_into()?).ok_or("Unknown shortcut action")?,
            ))
        } else if let Some(id) = slot["skill"].as_u64().filter(|id| *id > 0) {
            Some(Binding::Skill(id.try_into()?))
        } else if let Some(id) = slot["item"].as_u64().filter(|id| *id > 0) {
            Some(Binding::Consumable(id.try_into()?))
        } else {
            return Err("Invalid shortcut binding".into());
        };
    }
    Ok(result)
}
#[cfg(test)]
#[path = "tests/hotbar.rs"]
mod tests;
