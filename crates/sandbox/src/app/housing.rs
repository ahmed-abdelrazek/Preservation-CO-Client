use super::*;
impl App {
    pub(super) fn furniture_click(
        &mut self,
        state: ElementState,
        event_loop: &ActiveEventLoop,
    ) -> bool {
        if let Some(s) = &self.session
            && let Some(token) = s.placement()
        {
            self.held = false;
            if state == ElementState::Pressed {
                if !self
                    .npcs
                    .furniture
                    .parts
                    .get(&token.lookface)
                    .is_some_and(|p| !p.sprites.is_empty())
                {
                    let _ = s.push_system_notice(
                        "Furniture preview unavailable. Wait or right-click to cancel.".into(),
                    );
                } else if let Some(tile) = self.furniture_tile(token.lookface) {
                    if let Err(err) = s.place_furniture(token, tile) {
                        let _ = s.push_system_notice(err.to_string());
                    }
                } else {
                    let _ =
                        s.push_system_notice("Choose clear floor space for the whole item.".into());
                }
            }
            return true;
        }
        if self.world_ui.social_ui.removing_furniture {
            self.held = false;
            if state == ElementState::Pressed {
                self.world_ui.social_ui.removing_furniture = false;
                if let Some(id) = self.renderer.as_ref().and_then(|r| {
                    r.furniture_at(
                        renderer::Scene {
                            map: &self.map,
                            character: &self.character,
                            portrait_character: None,
                            player: &self.player.pose(),
                            npcs: &self.npcs,
                        },
                        self.cursor,
                        self.clock.presentation_seconds(),
                    )
                }) {
                    let command = self.world_ui.furniture_target(id);
                    self.world_ui_command(command, event_loop);
                }
            }
            return true;
        }
        false
    }
}
