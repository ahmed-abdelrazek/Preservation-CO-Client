use super::{OpenDialog, PendingPrompt, State};

impl State {
    pub(crate) fn spouse(&mut self, id: u32, mate: &str) {
        let Some(hero) = self.character.as_mut().filter(|c| c.identity == id) else {
            return;
        };
        if hero.mate != mate {
            // A cached 1015/26 profile may still name the previous spouse.
            // Keep all appearance fields and update only a confirmed pair.
            let profiles = &mut self.social.whisper_profiles;
            if let Some(old) = profiles.get_mut(&hero.mate.to_ascii_lowercase())
                && old.spouse.eq_ignore_ascii_case(&hero.name)
            {
                old.spouse.clear();
            }
            if !matches!(mate, "" | "无" | "None")
                && let Some(new) = profiles.get_mut(&mate.to_ascii_lowercase())
            {
                new.spouse.clone_from(&hero.name);
            }
            hero.mate = mate.into();
            if let Some(own) = profiles.get_mut(&hero.name.to_ascii_lowercase()) {
                own.spouse.clone_from(&hero.mate);
            }
            self.revision = self.revision.wrapping_add(1);
        }
        self.clear_proposal();
    }
    pub(crate) fn proposal(&mut self, actor: u32, target: u32, name: &str) {
        if actor != 0
            && actor != target
            && !name.is_empty()
            && self
                .character
                .as_ref()
                .is_some_and(|c| c.identity == target)
        {
            self.pending_prompt = Some(PendingPrompt::Proposal {
                id: actor,
                name: name.into(),
            });
            self.revision = self.revision.wrapping_add(1);
        }
    }
    pub(crate) fn dismiss_proposer(&mut self, peer: u32) {
        if matches!(self.pending_prompt,Some(PendingPrompt::Proposal{id,..}) if id==peer) {
            self.clear_prompt();
        }
    }
    pub(crate) fn clear_proposal(&mut self) {
        if self.open_dialog == Some(OpenDialog::Propose) {
            self.open_dialog = None;
            self.revision = self.revision.wrapping_add(1);
        }
        if matches!(self.pending_prompt, Some(PendingPrompt::Proposal { .. })) {
            self.clear_prompt();
        }
    }
}
