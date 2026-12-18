//! Bounded asynchronous image decoding for an entered online scene.
use crate::{assets::Assets, online_world::Texture};
use std::{
    collections::HashSet,
    sync::mpsc::{self, Receiver, SyncSender, TrySendError},
};
pub struct Stream {
    requests: SyncSender<String>,
    results: Receiver<Texture>,
    pending: HashSet<String>,
}
impl Stream {
    pub fn idle(&self) -> bool {
        self.pending.is_empty()
    }
    pub fn start(mut assets: Assets) -> std::io::Result<Self> {
        Self::with_decoder(move |path| match assets.image(path) {
            Ok(image) => Some(image),
            Err(e) => {
                eprintln!("Skipped texture {path}: {e}");
                None
            }
        })
    }
    fn with_decoder(
        mut decode: impl FnMut(&str) -> Option<image::RgbaImage> + Send + 'static,
    ) -> std::io::Result<Self> {
        let (requests, rx) = mpsc::sync_channel::<String>(64);
        let (tx, results) = mpsc::sync_channel(4);
        std::thread::Builder::new()
            .name("scene-textures".into())
            .spawn(move || {
                while let Ok(path) = rx.recv() {
                    let image = decode(&path);
                    if tx.send((path, image)).is_err() {
                        break;
                    }
                }
            })?;
        Ok(Self {
            requests,
            results,
            pending: HashSet::new(),
        })
    }
    pub fn prefetch(&mut self, path: &str) -> bool {
        // Reserve most of the queue for newly visible objects and actors.
        self.pending.len() < 16 && self.request(path)
    }
    pub fn request(&mut self, path: &str) -> bool {
        if self.pending.contains(path) {
            return false;
        }
        match self.requests.try_send(path.to_owned()) {
            Ok(()) => self.pending.insert(path.to_owned()),
            Err(TrySendError::Full(_) | TrySendError::Disconnected(_)) => false,
        }
    }
    pub fn poll(&mut self) -> Option<Texture> {
        let value = self.results.try_recv().ok()?;
        self.pending.remove(&value.0);
        Some(value)
    }
}

#[cfg(test)]
#[path = "tests/texture_stream.rs"]
mod tests;
