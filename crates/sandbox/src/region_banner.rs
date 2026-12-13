//! Native `ini/region.ini` area-name entry banner & minimap label state (Conquer.exe `0x48e20d`).
use crate::assets::{Assets, Result};
use sandbox_data::region::Catalog;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};

const DWELL_DURATION: Duration = Duration::from_millis(3000);
const COOLDOWN: Duration = Duration::from_secs(600);

#[derive(Clone, Debug, Default)]
pub struct Tracker {
    catalog: Catalog,
    current_map: Option<u32>,
    pending_map_entry: bool,
    current_name: String,
    dwell_region: Option<(String, Instant)>,
    leave_since: Option<Instant>,
    cooldowns: HashMap<(u32, String), Instant>,
    active_banner: Option<(String, Instant)>,
}

impl Tracker {
    #[must_use]
    pub fn from_catalog(catalog: Catalog) -> Self {
        Self {
            catalog,
            ..Self::default()
        }
    }

    pub fn load(assets: &mut Assets) -> Result<Self> {
        let bytes = assets.read("ini/region.ini")?;
        Ok(Self::from_catalog(Catalog::parse(&bytes)))
    }

    pub fn enter_map(&mut self, map_id: u32) {
        self.current_map = Some(map_id);
        self.pending_map_entry = true;
        self.current_name.clear();
        self.dwell_region = None;
        self.leave_since = None;
        self.active_banner = None;
    }

    pub fn reset(&mut self) {
        self.current_map = None;
        self.pending_map_entry = false;
        self.current_name.clear();
        self.dwell_region = None;
        self.leave_since = None;
        self.cooldowns.clear();
        self.active_banner = None;
    }

    pub fn update(&mut self, map_id: u32, cell: [i32; 2], now: Instant) -> Option<String> {
        if self.current_map != Some(map_id) {
            self.enter_map(map_id);
        }
        if let Some(region) = self.catalog.sub_region(map_id, cell).cloned() {
            self.pending_map_entry = false;
            self.leave_since = None;
            let cooled = self
                .cooldowns
                .get(&(map_id, region.name.clone()))
                .is_none_or(|&last| now.saturating_duration_since(last) >= COOLDOWN);
            if region.name != self.current_name && cooled {
                match &self.dwell_region {
                    Some((name, started)) if name == &region.name => {
                        if now.saturating_duration_since(*started) >= DWELL_DURATION {
                            self.current_name = region.name.clone();
                            self.cooldowns.insert((map_id, region.name), now);
                            self.dwell_region = None;
                            self.active_banner = region.effect.clone().map(|e| (e, now));
                            return region.effect;
                        }
                    }
                    _ => {
                        self.dwell_region = Some((region.name, now));
                    }
                }
            }
            return None;
        }

        self.dwell_region = None;
        if self.pending_map_entry {
            self.pending_map_entry = false;
            if let Some(region) = self.catalog.map_region(map_id).cloned() {
                self.current_name = region.name;
                self.active_banner = region.effect.clone().map(|e| (e, now));
                return region.effect;
            }
            return None;
        }

        let map_default = self.catalog.map_region(map_id).map(|r| r.name.as_str());
        if !self.current_name.is_empty() && map_default != Some(self.current_name.as_str()) {
            match self.leave_since {
                Some(started) if now.saturating_duration_since(started) >= DWELL_DURATION => {
                    self.current_name = map_default.unwrap_or("").to_owned();
                    self.leave_since = None;
                }
                None => {
                    self.leave_since = Some(now);
                }
                _ => {}
            }
        } else {
            self.leave_since = None;
        }
        None
    }

    #[must_use]
    pub fn current_name(&self) -> Option<&str> {
        if !self.current_name.is_empty() {
            return Some(&self.current_name);
        }
        self.current_map
            .and_then(|m| self.catalog.map_region(m))
            .map(|r| r.name.as_str())
    }

    #[must_use]
    pub fn active_banner(&self) -> Option<(&str, Instant)> {
        self.active_banner
            .as_ref()
            .map(|(name, started)| (name.as_str(), *started))
    }
}

#[cfg(test)]
#[path = "tests/region_banner.rs"]
mod tests;
