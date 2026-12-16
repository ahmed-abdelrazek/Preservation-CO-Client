use super::social_panels::*;
use super::*;
use crate::enums::world_ui::TargetPick;
impl View {
    pub(super) fn render_social_panels(&self, image: &mut RgbaImage) {
        self.draw_composer(image);

        // Target-pick banner.
        if self.social_ui.target_pick == Some(TargetPick::AddPartner) {
            let px = (self.width as f32 - 340.0) * 0.5;
            draw_panel_box(
                image,
                [px, 8.0, 340.0, 28.0],
                PANEL_BORDER,
                PANEL_BACKGROUND,
            );
            let label = "Click a player to add Trade Partner";
            crate::labels::write_sized(
                image,
                &self.font,
                label,
                [px + 10.0, 14.0],
                12.0,
                [255, 230, 140],
            );
            draw_panel_box(
                image,
                [px + 256.0, 12.0, 74.0, 20.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Cancel",
                [px + 272.0, 15.0],
                12.0,
                [255, 255, 255],
            );
        }

        self.draw_team_strip(image);

        match self.panel {
            Some(Panel::Furniture) => self.draw_furniture(image),
            Some(Panel::MentorRewards) => self.draw_rewards(image),
            Some(Panel::Friends) if self.social_ui.friend_tab == 1 => self.draw_guide(image),
            Some(Panel::Friends) if self.social_ui.friend_tab == 3 => {
                self.draw_partner_panel(image)
            }
            Some(Panel::Friends) => self.draw_friends_panel(image),
            Some(Panel::Contribution) => self.draw_contribution(image),
            Some(Panel::Team) => self.draw_team_panel(image),
            Some(Panel::Guild) => self.draw_guild_panel(image),
            Some(Panel::ItemLock) => self.draw_item_lock(image),
            Some(Panel::Trade) => self.draw_trade_panel(image),
            Some(Panel::Booth) => self.draw_booth_panel(image),
            _ => {}
        }
        if let Some(prompt) = self.status.as_ref().and_then(|s| s.pending_prompt.as_ref()) {
            use sandbox_net::state::PendingPrompt::*;
            let text = match prompt {
                Proposal { name, .. } => format!("Marry {name}?"),
                Mentor { name, action, .. } => format!(
                    "{name} wants to be your {}. OK?",
                    if *action == 9 { "apprentice" } else { "mentor" }
                ),
                Guild { name, invite, .. } => {
                    if *invite {
                        format!("Join {name}'s guild?")
                    } else {
                        format!("Accept {name} into your guild?")
                    }
                }
                FriendRequest { name, .. } => format!("{name} wants to add you as a friend. OK?"),
                PartnerRequest { name, .. } => format!("Become trade partners with {name}?"),
                TradeRequest { name, .. } => format!("{name} wants to trade with you. OK?"),
                TeamInvite { name, .. } => format!("{name} invites you to join a team. OK?"),
                TeamApply { name, .. } => format!("{name} wants to join your team. OK?"),
            };
            let [x, y, ..] = self.invite_rect();
            self.art(image, "Dialog15", 0, x as i64, y as i64);
            self.market_label(image, &text, x + 10., y + 16., [255, 255, 40]);
            self.market_art(image, self.invite_buttons());
        }
    }
    pub(super) fn invite_rect(&self) -> [f32; 4] {
        [
            (self.width as f32 - 290.) * 0.5 + 28.,
            (self.height as f32 - 110.) * 0.5 - 34.,
            290.,
            110.,
        ]
    }
    pub(super) fn invite_buttons(&self) -> trade_panel::Buttons {
        let [x, y, ..] = self.invite_rect();
        vec![
            (Action::MarketBackground, self.invite_rect(), ""),
            (
                Action::PromptAccept,
                [x + 149., y + 72., 39., 22.],
                "Button150",
            ),
            (
                Action::PromptDecline,
                [x + 219., y + 72., 39., 22.],
                "Button151",
            ),
        ]
    }
}
