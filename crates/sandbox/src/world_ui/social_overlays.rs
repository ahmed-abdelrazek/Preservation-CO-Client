use super::social_panels::*;
use super::*;
use crate::enums::world_ui::TargetPick;
impl View {
    pub(super) fn render_social_panels(&self, image: &mut RgbaImage) {
        self.draw_composer(image);

        // Target-pick banner.
        if let Some(pick) = self.social_ui.target_pick {
            let px = (self.width as f32 - 340.0) * 0.5;
            draw_panel_box(
                image,
                [px, 8.0, 340.0, 28.0],
                PANEL_BORDER,
                PANEL_BACKGROUND,
            );
            let label = match pick {
                TargetPick::AddFriend => "Click a player to add as Friend",
                TargetPick::TeamInvite => "Click a player to invite to Team",
                TargetPick::TeamJoin => "Click a player to join their Team",
                TargetPick::Trade => "Click a player to request Trade",
                TargetPick::AddPartner => "Click a player to add Trade Partner",
            };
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

        // Incoming prompt banner.
        if let Some(status) = &self.status
            && let Some(prompt) = &status.pending_prompt
        {
            let px = (self.width as f32 - 320.0) * 0.5;
            draw_panel_box(
                image,
                [px, 42.0, 320.0, 44.0],
                PANEL_BORDER,
                PANEL_BACKGROUND,
            );
            let text = match prompt {
                sandbox_net::state::PendingPrompt::FriendRequest { name, .. } => {
                    format!("{name} wants to add you as Friend")
                }
                sandbox_net::state::PendingPrompt::PartnerRequest { name, .. } => {
                    format!("{name} requests Trade Partner")
                }
                sandbox_net::state::PendingPrompt::TeamInvite { name, .. } => {
                    format!("{name} invites you to join Team")
                }
                sandbox_net::state::PendingPrompt::TeamApply { name, .. } => {
                    format!("{name} applies to join your Team")
                }
                sandbox_net::state::PendingPrompt::TradeRequest { name, .. } => {
                    format!("{name} requests a Trade")
                }
            };
            crate::labels::write_sized(
                image,
                &self.font,
                &text,
                [px + 12.0, 46.0],
                12.0,
                [255, 240, 180],
            );
            draw_panel_box(
                image,
                [px + 70.0, 62.0, 76.0, 20.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Accept",
                [px + 86.0, 65.0],
                12.0,
                [140, 255, 160],
            );
            draw_panel_box(
                image,
                [px + 174.0, 62.0, 76.0, 20.0],
                PANEL_BORDER,
                BUTTON_BACKGROUND,
            );
            crate::labels::write_sized(
                image,
                &self.font,
                "Decline",
                [px + 190.0, 65.0],
                12.0,
                [255, 160, 160],
            );
        }

        // Right-edge teammate strip.
        if let Some(status) = &self.status
            && status.team.in_team()
        {
            let rx = (self.width as f32 - 148.0).max(0.0);
            for (i, member) in status.team.members.iter().take(5).enumerate() {
                let ry = 195.0 + i as f32 * 44.0;
                draw_panel_box(image, [rx, ry, 138.0, 38.0], PANEL_BORDER, PANEL_BACKGROUND);
                crate::labels::write_sized(
                    image,
                    &self.font,
                    &member.name,
                    [rx + 8.0, ry + 5.0],
                    12.0,
                    [255, 255, 255],
                );
                let frac = if member.max_hp > 0 {
                    (f32::from(member.hp) / f32::from(member.max_hp)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                fill_rect(image, [rx + 8.0, ry + 24.0, 122.0, 7.0], [35, 10, 10, 240]);
                fill_rect(
                    image,
                    [rx + 8.0, ry + 24.0, 122.0 * frac, 7.0],
                    [200, 45, 45, 255],
                );
            }
        }

        match self.panel {
            Some(Panel::Friends) => self.draw_friends_panel(image),
            Some(Panel::Team) => self.draw_team_panel(image),
            Some(Panel::Guild) => self.draw_guild_panel(image),
            Some(Panel::Trade) => self.draw_trade_panel(image),
            Some(Panel::Booth) => self.draw_booth_panel(image),
            _ => {}
        }
    }
}
