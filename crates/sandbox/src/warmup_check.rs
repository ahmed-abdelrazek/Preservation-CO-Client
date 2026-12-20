//! Explicit private loopback fixture check. Uses a real window/GPU, no movement or grants.
use crate::assets::Result;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
pub struct Check {
    pub output: PathBuf,
    pub started: Instant,
    pub handoff: Option<serde_json::Value>,
    pub entered: Option<Instant>,
    pub frame_ms: Vec<f64>,
    pub draw_ms: Vec<f64>,
    pub max_passes: usize,
    pub max_batches: usize,
    pub max_vertices: u32,
    pub last_vram_bytes: u64,
    pub input_ready: bool,
}
impl Check {
    pub fn new(output: PathBuf, assets: &Path) -> Result<Self> {
        let repository = assets
            .parent()
            .and_then(Path::parent)
            .ok_or("Missing repository root")?;
        let private = repository.join("private-validation").canonicalize()?;
        if output.exists()
            || !output
                .parent()
                .ok_or("Missing check report directory")?
                .canonicalize()?
                .starts_with(private)
        {
            return Err("Use a new private-validation report for the warm-up check".into());
        }
        Ok(Self {
            output,
            started: Instant::now(),
            handoff: None,
            entered: None,
            frame_ms: Vec::new(),
            draw_ms: Vec::new(),
            max_passes: 0,
            max_batches: 0,
            max_vertices: 0,
            last_vram_bytes: 0,
            input_ready: false,
        })
    }
    pub fn frame(
        &mut self,
        interval: Duration,
        draw: Duration,
        stats: crate::renderer::RenderStats,
    ) -> bool {
        let entered = *self.entered.get_or_insert_with(Instant::now);
        if self.frame_ms.len() < 2048 {
            self.frame_ms.push(interval.as_secs_f64() * 1000.0);
            self.draw_ms.push(draw.as_secs_f64() * 1000.0);
        }
        self.max_passes = self.max_passes.max(stats.passes);
        self.max_batches = self.max_batches.max(stats.batches);
        self.max_vertices = self.max_vertices.max(stats.vertices);
        self.last_vram_bytes = stats.resident_texture_bytes;
        entered.elapsed() >= Duration::from_secs(5)
    }
    pub fn timed_out(&self) -> bool {
        self.started.elapsed() > Duration::from_secs(90)
    }
    pub fn finish(&self, error: Option<&str>) -> Result<()> {
        let max = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
        let mut sorted = self.draw_ms.clone();
        sorted.sort_by(f64::total_cmp);
        let p95 = sorted
            .get(sorted.len().saturating_sub(1) * 95 / 100)
            .copied()
            .unwrap_or(0.0);
        let report = serde_json::json!({
            "schema": 1,
            "privateNativeLab": true,
            "gpuWindowCheck": true,
            "gameplayVerified": false,
            "noMovementOrGrants": true,
            "handoff": self.handoff,
            "inputAccepted": self.input_ready,
            "worldFrames": self.frame_ms.len(),
            "maxFrameIntervalMs": max(&self.frame_ms),
            "maxCpuDrawMs": max(&self.draw_ms),
            "p95CpuDrawMs": p95,
            "maxRenderPasses": self.max_passes,
            "maxDrawBatches": self.max_batches,
            "maxVertices": self.max_vertices,
            "residentTextureMiB": (self.last_vram_bytes as f64) / (1024.0 * 1024.0),
            "error": error
        });
        serde_json::to_writer_pretty(
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&self.output)?,
            &report,
        )?;
        if error.is_some()
            || self.handoff.is_none()
            || !self.input_ready
            || self.frame_ms.is_empty()
        {
            return Err(
                "Warm-up check did not reach a ready world; inspect its private report".into(),
            );
        }
        Ok(())
    }
}
