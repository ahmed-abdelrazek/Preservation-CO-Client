use super::{social_panels::SocialTextField, *};
impl View {
    pub(super) fn trade_and_message_action(&mut self, action: Action) -> Command {
        match action {
            Action::TradeSilverFocus => {
                self.social_ui.active_input = Some(SocialTextField::TradeSilver);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::TradeEmoneyFocus => {
                self.social_ui.active_input = Some(SocialTextField::TradeEmoney);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::TradeAccept => Command::TradeAction {
                action: 10,
                param: 0,
            },
            Action::TradeClose => {
                self.panel = None;
                self.revision = self.revision.wrapping_add(1);
                Command::TradeAction {
                    action: 2,
                    param: 0,
                }
            }

            Action::WhisperInputFocus => {
                self.social_ui.active_input = Some(SocialTextField::Whisper);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::WhisperSend => {
                let text = self.social_ui.whisper_input.trim().to_owned();
                let peer = self.social_ui.comm.peer.clone().unwrap_or_default();
                self.social_ui.active_input = Some(SocialTextField::Whisper);
                if text.is_empty() || peer.is_empty() {
                    return Command::None;
                }
                self.social_ui.whisper_input.clear();
                self.revision = self.revision.wrapping_add(1);
                Command::SendChat {
                    channel: 2001,
                    recipient: peer,
                    message: text,
                }
            }
            Action::WhisperMinimize => {
                self.social_ui.whisper_minimized = true;
                self.social_ui.active_input = None;
                self.social_ui.comm.faces = None;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }

            Action::BlacklistInputFocus => {
                self.social_ui.active_input = Some(SocialTextField::Blacklist);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::BlacklistAdd => {
                let name = self.social_ui.blacklist_input.trim().to_owned();
                if name.is_empty() {
                    return Command::None;
                }
                self.social_ui.blacklist_input.clear();
                self.revision = self.revision.wrapping_add(1);
                Command::BlacklistAdd(name)
            }
            Action::BlacklistRemove(i) => {
                if let Some(name) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.blacklist.get(i))
                    .cloned()
                {
                    return Command::BlacklistRemove(name);
                }
                Command::None
            }
            Action::BoothOpen => {
                self.panel = Some(Panel::Booth);
                self.revision = self.revision.wrapping_add(1);
                Command::BoothOpen
            }
            Action::BoothClose => {
                self.panel = None;
                self.social_ui.booth_price_item = None;
                self.revision = self.revision.wrapping_add(1);
                Command::BoothClose
            }
            Action::BoothBuy(item_id) => {
                let booth_id = self.status.as_ref().map_or(0, |s| s.booth.booth_id);
                Command::BoothItemAction {
                    action: 24,
                    identity: item_id,
                    parameter: booth_id,
                }
            }
            Action::BoothRemove(item_id) => Command::BoothItemAction {
                action: 23,
                identity: item_id,
                parameter: 0,
            },
            Action::BoothHawkFocus => {
                self.social_ui.active_input = Some(SocialTextField::BoothHawk);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::BoothHawkSubmit => {
                let text = self.social_ui.booth_hawk_input.trim().to_owned();
                if text.is_empty() {
                    return Command::None;
                }
                self.revision = self.revision.wrapping_add(1);
                Command::SendChat {
                    channel: 2104,
                    recipient: "ALLUSERS".into(),
                    message: text,
                }
            }
            Action::BoothPriceFocus => {
                self.social_ui.active_input = Some(SocialTextField::BoothPrice);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::BoothPriceMode(emoney) => {
                self.social_ui.booth_price_emoney = emoney;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::BoothPriceConfirm => {
                let Some(item_id) = self.social_ui.booth_price_item.take() else {
                    return Command::None;
                };
                let price = self
                    .social_ui
                    .booth_price_input
                    .trim()
                    .parse::<u32>()
                    .unwrap_or(0);
                self.social_ui.booth_price_input.clear();
                self.revision = self.revision.wrapping_add(1);
                if price == 0 {
                    return Command::None;
                }
                Command::BoothItemAction {
                    action: if self.social_ui.booth_price_emoney {
                        29
                    } else {
                        22
                    },
                    identity: item_id,
                    parameter: price,
                }
            }
            Action::BoothPriceCancel => {
                self.social_ui.booth_price_item = None;
                self.social_ui.booth_price_input.clear();
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::PromptAccept => {
                let Some(prompt) = self.status.as_ref().and_then(|s| s.pending_prompt.clone())
                else {
                    return Command::None;
                };
                match prompt {
                    sandbox_net::state::PendingPrompt::FriendRequest { id, name } => {
                        Command::FriendAction {
                            identity: id,
                            action: 11,
                            name,
                        }
                    }
                    sandbox_net::state::PendingPrompt::PartnerRequest { id, name } => {
                        Command::TradeBuddyAction {
                            identity: id,
                            action: 5,
                            name,
                        }
                    }
                    sandbox_net::state::PendingPrompt::TeamInvite { id, .. } => {
                        Command::TeamAction {
                            action: 3,
                            player_id: id,
                        }
                    }
                    sandbox_net::state::PendingPrompt::TeamApply { id, .. } => {
                        Command::TeamAction {
                            action: 5,
                            player_id: id,
                        }
                    }
                    sandbox_net::state::PendingPrompt::TradeRequest { id, .. } => {
                        Command::TradeAction {
                            action: 1,
                            param: id,
                        }
                    }
                }
            }
            Action::PromptDecline => Command::DismissPrompt,
            Action::TargetPickCancel => {
                self.social_ui.target_pick = None;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            _ => Command::None,
        }
    }
}
