use super::{social_panels::SocialTextField, *};
impl View {
    pub(super) fn trade_amount_editable(&self, action: Action) -> bool {
        self.status.as_ref().is_some_and(|s| {
            s.trade.open
                && !s.trade.own_accepted
                && match action {
                    Action::TradeSilverFocus => s.trade.own_silver == 0,
                    Action::TradeEmoneyFocus => s.trade.own_emoney == 0,
                    _ => false,
                }
        })
    }
    pub(super) fn trade_and_message_action(&mut self, action: Action) -> Command {
        match action {
            Action::TradeSilverFocus => {
                if !self.trade_amount_editable(action) {
                    return Command::None;
                }
                self.social_ui.active_input = Some(SocialTextField::TradeSilver);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::TradeEmoneyFocus => {
                if !self.trade_amount_editable(action) {
                    return Command::None;
                }
                self.social_ui.active_input = Some(SocialTextField::TradeEmoney);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::TradeAccept => {
                let Some(s) = &self.status else {
                    return Command::None;
                };
                if (!self.social_ui.trade_silver_input.is_empty() && s.trade.own_silver == 0)
                    || (!self.social_ui.trade_emoney_input.is_empty() && s.trade.own_emoney == 0)
                {
                    return Command::Notice("Confirm your amounts before agreeing.".into());
                }
                Command::AcceptOffer(Box::new(s.trade.clone()))
            }
            Action::TradeConfirm => {
                let Some(s) = &self.status else {
                    return Command::None;
                };
                let parse = |input: &str, current: u32| {
                    if current != 0 || input.is_empty() {
                        Ok(0)
                    } else {
                        input.parse::<u32>()
                    }
                };
                match (
                    parse(&self.social_ui.trade_silver_input, s.trade.own_silver),
                    parse(&self.social_ui.trade_emoney_input, s.trade.own_emoney),
                ) {
                    (Ok(silver), Ok(cp)) if silver != 0 || cp != 0 => {
                        Command::ConfirmFunds(silver, cp)
                    }
                    _ => Command::Notice("Enter a valid amount.".into()),
                }
            }
            Action::TradeScroll(own, delta) => {
                if let Some(s) = &self.status {
                    let count = if own {
                        s.trade.own_items.len()
                    } else {
                        s.trade.partner_items.len()
                    };
                    let row = &mut self.social_ui.rows[usize::from(own)];
                    *row = row
                        .saturating_add_signed(isize::from(delta))
                        .min(count.div_ceil(3).saturating_sub(2));
                }
                Command::None
            }
            Action::BoothScroll(delta) => {
                if let Some(s) = &self.status {
                    self.social_ui.booth_page = self
                        .social_ui
                        .booth_page
                        .saturating_add_signed(isize::from(delta))
                        .min(s.booth.items.len().saturating_sub(1) / 6);
                }
                Command::None
            }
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
                self.revision = self.revision.wrapping_add(1);
                self.social_ui
                    .opening_booth
                    .take()
                    .map_or(Command::None, Command::BoothOpen)
            }
            Action::BoothHide => {
                self.panel = None;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::BoothClose => {
                if self.panel == Some(Panel::Booth) {
                    self.panel = None;
                }
                self.social_ui.booth_price_item = None;
                self.revision = self.revision.wrapping_add(1);
                Command::BoothClose
            }
            Action::BoothBuy(id) => {
                self.social_ui.buying = self
                    .status
                    .as_ref()
                    .and_then(|s| s.booth.items.iter().find(|i| i.item_id == id))
                    .cloned();
                Command::None
            }
            Action::BoothAgree => self.market_agree(),
            Action::BoothHawk => {
                self.social_ui.hawking = true;
                self.handle_social_action(Action::BoothHawkFocus)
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
                if let Err(e) = sandbox_net::booth::validate_hawk_with(&text, self.text_encoding) {
                    self.social_ui.active_input = Some(SocialTextField::BoothHawk);
                    return Command::Notice(e.to_string());
                }
                self.social_ui.hawking = false;
                self.revision = self.revision.wrapping_add(1);
                Command::SendChat {
                    channel: 2104,
                    recipient: "大家".into(),
                    message: text,
                }
            }
            Action::BoothPriceMode(emoney) => {
                if self.social_ui.booth_price_emoney != emoney {
                    self.social_ui.booth_price_input.clear();
                }
                self.social_ui.booth_price_emoney = emoney;
                self.social_ui.active_input = Some(SocialTextField::BoothPrice);
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::BoothPriceConfirm => {
                let Some(item_id) = self.social_ui.booth_price_item else {
                    return Command::None;
                };
                let Some(price) = self
                    .social_ui
                    .booth_price_input
                    .parse::<u32>()
                    .ok()
                    .filter(|p| (1..=i32::MAX as u32).contains(p))
                else {
                    self.social_ui.active_input = Some(SocialTextField::BoothPrice);
                    self.social_ui.booth_price_input.clear();
                    self.revision = self.revision.wrapping_add(1);
                    return Command::Notice("Enter a price from 1 to 2,147,483,647.".into());
                };
                self.social_ui.booth_price_item = None;
                self.social_ui.booth_price_input.clear();
                self.revision = self.revision.wrapping_add(1);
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
                self.cancel_market_dialog();
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            Action::PromptAccept => {
                let Some(prompt) = self.status.as_ref().and_then(|s| s.pending_prompt.clone())
                else {
                    return Command::None;
                };
                match prompt {
                    sandbox_net::state::PendingPrompt::Proposal { id, .. } => {
                        Command::AcceptProposal(id)
                    }
                    sandbox_net::state::PendingPrompt::Guild { id, invite, .. } => {
                        Command::GuildAction {
                            action: if invite { 1 } else { 2 },
                            param: id,
                            name: None,
                        }
                    }
                    sandbox_net::state::PendingPrompt::Mentor { id, action, .. } => {
                        Command::Guide(sandbox_net::state::mentor::Request::Reply(id, action, true))
                    }
                    sandbox_net::state::PendingPrompt::FriendRequest { id, name } => {
                        Command::FriendAction {
                            identity: id,
                            action: 10,
                            name,
                        }
                    }
                    sandbox_net::state::PendingPrompt::PartnerRequest { id, name } => {
                        Command::TradeBuddyAction {
                            identity: id,
                            action: 0,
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
            Action::PromptDecline => {
                match self.status.as_ref().and_then(|s| s.pending_prompt.clone()) {
                    Some(sandbox_net::state::PendingPrompt::Mentor { id, action, .. }) => {
                        Command::Guide(sandbox_net::state::mentor::Request::Reply(
                            id, action, false,
                        ))
                    }
                    Some(sandbox_net::state::PendingPrompt::PartnerRequest { id, name }) => {
                        Command::TradeBuddyAction {
                            identity: id,
                            action: 1,
                            name,
                        }
                    }
                    _ => Command::DismissPrompt,
                }
            }
            Action::TargetPickCancel => {
                self.social_ui.target_pick = None;
                self.revision = self.revision.wrapping_add(1);
                Command::None
            }
            _ => Command::None,
        }
    }
}
