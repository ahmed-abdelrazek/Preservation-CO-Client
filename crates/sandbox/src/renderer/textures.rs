// Source: @digitalm1nd on x.com / _dek on Discord — Preservation Conquer project — https://discord.gg/CvKPXEHYRY
use std::collections::HashMap;

/// Compact interned handle for a texture slot in `TextureStore`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub(super) struct TextureId(pub(super) usize);

/// Slot-backed texture table that maps string keys to compact `TextureId` handles
/// and recycles evicted slots without per-draw string allocations.
pub(super) struct TextureStore<T> {
    by_name: HashMap<String, TextureId>,
    slots: Vec<Option<(String, T)>>,
    free: Vec<usize>,
}

impl<T> TextureStore<T> {
    pub(super) fn new() -> Self {
        Self {
            by_name: HashMap::new(),
            slots: Vec::new(),
            free: Vec::new(),
        }
    }

    pub(super) fn len(&self) -> usize {
        self.by_name.len()
    }

    pub(super) fn id(&self, path: &str) -> Option<TextureId> {
        self.by_name.get(path).copied()
    }

    pub(super) fn contains(&self, path: &str) -> bool {
        self.by_name.contains_key(path)
    }

    pub(super) fn get(&self, id: TextureId) -> Option<&T> {
        self.slots.get(id.0)?.as_ref().map(|(_, value)| value)
    }

    pub(super) fn get_by_name(&self, path: &str) -> Option<(TextureId, &T)> {
        let id = self.id(path)?;
        self.get(id).map(|value| (id, value))
    }

    pub(super) fn name(&self, id: TextureId) -> Option<&str> {
        self.slots
            .get(id.0)?
            .as_ref()
            .map(|(name, _)| name.as_str())
    }

    pub(super) fn insert(&mut self, path: &str, value: T) -> TextureId {
        if let Some(id) = self.id(path) {
            if let Some(slot) = self.slots.get_mut(id.0) {
                *slot = Some((path.to_owned(), value));
            }
            return id;
        }
        let key = path.to_owned();
        if let Some(index) = self.free.pop() {
            let id = TextureId(index);
            self.slots[index] = Some((key.clone(), value));
            self.by_name.insert(key, id);
            id
        } else {
            let id = TextureId(self.slots.len());
            self.slots.push(Some((key.clone(), value)));
            self.by_name.insert(key, id);
            id
        }
    }

    pub(super) fn remove(&mut self, path: &str) -> Option<T> {
        let id = self.by_name.remove(path)?;
        let (_, value) = self.slots.get_mut(id.0)?.take()?;
        self.free.push(id.0);
        Some(value)
    }

    pub(super) fn retain(&mut self, mut keep: impl FnMut(&str, &T) -> bool) {
        for (index, slot) in self.slots.iter_mut().enumerate() {
            let drop_slot = match slot.as_ref() {
                Some((name, value)) => !keep(name, value),
                None => false,
            };
            if drop_slot && let Some((name, _)) = slot.take() {
                self.by_name.remove(&name);
                self.free.push(index);
            }
        }
    }

    pub(super) fn keys(&self) -> impl Iterator<Item = &str> {
        self.by_name.keys().map(String::as_str)
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = (&str, &T)> {
        self.slots
            .iter()
            .flatten()
            .map(|(name, value)| (name.as_str(), value))
    }
}
