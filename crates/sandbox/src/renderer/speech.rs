use super::*;
// Reuse the speech lifetime, leaving a quiet period between advertisements.
const HAWK_PERIOD_SECONDS: u64 = 20;
impl Renderer {
    pub fn sync_speech(
        &mut self,
        ui: &crate::world_ui::View,
        actors: &std::collections::BTreeMap<u32, sandbox_net::actors::Actor>,
    ) {
        self.hud_pigeon = ui.pigeon_effect(self.logical());
        let status = ui.status.as_ref();
        self.speech.retain(|_, (key, at, _, _)| {
            if status.is_none() || (!key.starts_with("@hawk/") && at.elapsed().as_secs() >= 6) {
                self.textures.remove(key);
                false
            } else {
                true
            }
        });
        let Some(s) = status else {
            self.speech_last = 0;
            return;
        };
        for m in &s.messages {
            if m.id <= self.speech_last {
                continue;
            }
            self.speech_last = m.id;
            // Whispers are private to the row and conversation, including nearby senders.
            if !matches!(m.channel, 2000 | 2003 | 2004 | 2009 | 2014)
                || m.sender.is_empty()
                || m.sender == "SYSTEM"
            {
                continue;
            }
            let name = if m.sender == s.character.name {
                String::new()
            } else {
                m.sender.clone()
            };
            if self.speech.len() >= 32 && !self.speech.contains_key(&name) {
                continue;
            }
            let key = format!("@speech/{name}");
            if let Some((previous, ..)) = self.speech.get(&name)
                && previous != &key
            {
                self.textures.remove(previous);
            }
            self.upload(&key, ui.speech_image(&m.text));
            self.speech.insert(
                name,
                (
                    key,
                    std::time::Instant::now(),
                    m.text.clone(),
                    ui.social_ui.face_tick,
                ),
            );
        }
        // Only the text is sent. Replay bubbles locally without flooding chat.
        self.speech.retain(|name, (key, _, _, _)| {
            let keep = !key.starts_with("@hawk/")
                || if name.is_empty() {
                    s.booth.own_booth && !s.booth.hawk.is_empty()
                } else {
                    actors
                        .values()
                        .any(|a| !a.hawk.is_empty() && a.spawn.name() == name)
                };
            if !keep {
                self.textures.remove(key);
            }
            keep
        });
        if s.booth.own_booth {
            self.hawk_bubble(ui, "", &s.booth.hawk);
        }
        for actor in actors.values().filter(|a| !a.hawk.is_empty()) {
            self.hawk_bubble(ui, actor.spawn.name(), &actor.hawk);
        }
        let mut changed = Vec::new();
        for (key, _, text, tick) in self.speech.values_mut() {
            if *tick != ui.social_ui.face_tick && text.contains('#') {
                *tick = ui.social_ui.face_tick;
                changed.push((key.clone(), ui.speech_image(text)));
            }
        }
        for (key, image) in changed {
            self.upload(&key, image);
        }
    }
    fn hawk_bubble(&mut self, ui: &crate::world_ui::View, name: &str, text: &str) {
        if text.is_empty() {
            return;
        }
        if let Some((key, _, previous, _)) = self.speech.get(name) {
            if !key.starts_with("@hawk/") || previous == text {
                return;
            }
        } else if self.speech.len() >= 32 {
            return;
        }
        let key = format!("@hawk/{name}");
        self.upload(&key, ui.speech_image(text));
        self.speech.insert(
            name.to_owned(),
            (
                key,
                std::time::Instant::now(),
                text.to_owned(),
                ui.social_ui.face_tick,
            ),
        );
    }
    pub(super) fn draw_speech(
        &mut self,
        name: &str,
        anchor: [f32; 2],
        viewport: [f32; 2],
        draws: &mut Vec<Draw>,
    ) {
        let Some((key, at)) = self.speech.get(name).map(|(k, at, ..)| (k.clone(), *at)) else {
            return;
        };
        if key.starts_with("@hawk/") && at.elapsed().as_secs() % HAWK_PERIOD_SECONDS >= 6 {
            return;
        }
        if let Some(texture) = self.textures.id(&key) {
            let vertices =
                self.push_quad([anchor[0] - 167., anchor[1] - 84.], [156., 86.], viewport);
            draws.push(Draw {
                texture,
                vertices,
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
    }
}
