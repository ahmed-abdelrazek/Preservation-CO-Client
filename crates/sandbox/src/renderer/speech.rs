use super::*;
impl Renderer {
    pub fn sync_speech(&mut self, ui: &crate::world_ui::View) {
        self.hud_pigeon = ui.pigeon_effect(self.logical());
        let status = ui.status.as_ref();
        self.speech.retain(|_, (key, at, _, _)| {
            if status.is_none() || at.elapsed().as_secs() >= 6 {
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
    pub(super) fn draw_speech(
        &self,
        name: &str,
        anchor: [f32; 2],
        viewport: [f32; 2],
        draws: &mut Vec<Draw>,
    ) {
        if let Some((key, ..)) = self.speech.get(name) {
            draws.push(Draw {
                texture: key.clone(),
                vertices: quad([anchor[0] - 167., anchor[1] - 84.], [156., 86.], viewport),
                depth_test: false,
                depth_write: false,
                depth_group: 0,
                scissor: None,
                blend: Blend::Alpha,
            });
        }
    }
}
