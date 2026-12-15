use super::*;
impl View {
    pub fn export_unicode(
        &mut self,
        character: &Character,
        directory: &std::path::Path,
    ) -> Result<()> {
        let old = self.status.clone();
        let Some(status) = self.status.as_mut() else {
            return Err("Unicode UI check needs a recorded snapshot".into());
        };
        status.messages = vec![sandbox_net::state::ChatMessage {
            sender_lookface: 0,
            id: 1,
            channel: 2000,
            color: 0xffffff,
            sender: "Hero".into(),
            recipient: String::new(),
            text: "مرحباً بالعالم 👋🏽 — Conquer 5065 — أهلاً يا أحمد 🇪🇬".into(),
        }];
        let item = status
            .items
            .iter()
            .find(|i| i.slot == 0)
            .cloned()
            .ok_or("Unicode tooltip check needs an inventory item")?;
        let info = self
            .catalog
            .items
            .get_mut(&item.kind)
            .ok_or("Missing tooltip metadata")?;
        let name = std::mem::replace(&mut info.name, "سيف خارق ⚔️ — العربية".into());
        self.inventory = true;
        self.panel = None;
        self.hover = Some(Action::Item(item.identity));
        self.cursor = [900., 200.];
        self.revision = self.revision.wrapping_add(1);
        let result = self
            .render(character)
            .0
            .save(directory.join("unicode-chat-tooltip.png"));
        self.catalog
            .items
            .get_mut(&item.kind)
            .expect("retained metadata")
            .name = name;
        self.status = old;
        self.hover = None;
        self.revision = self.revision.wrapping_add(1);
        result?;
        Ok(())
    }
}
