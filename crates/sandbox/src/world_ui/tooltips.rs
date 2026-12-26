use super::*;
impl View {
    pub(super) fn hover_tooltip(&self, character: &Character) -> Option<(RgbaImage, [f32; 4])> {
        if let Some(action) = self
            .hover
            .filter(|_| !self.drag.as_ref().is_some_and(|d| d.active))
            .filter(|action| self.tooltip_allowed(*action))
        {
            let skill_tip = match action {
                Action::Hotbar(index) => match self.hotbar.slots[usize::from(index)] {
                    Some(crate::hotbar::Binding::Skill(id)) => Some(id),
                    _ => None,
                },
                _ => tooltip_skill_id(action, self.selected_skill),
            };
            let xp_text = format!("XP: {} / 100", self.value(28));
            let stamina = self.value(9);
            let stamina_num = self
                .status
                .as_ref()
                .and_then(|s| s.attributes.get(&9).copied())
                .unwrap_or(0);
            let blessed = self
                .status
                .as_ref()
                .is_some_and(sandbox_net::state::Snapshot::has_heaven_blessing);
            let stamina_max = if blessed || stamina_num > 100 {
                150
            } else {
                100
            };
            let stamina_text = format!("Stamina: {stamina} / {stamina_max}");
            let gauge_text = if matches!(action, Action::Health | Action::Mana) {
                let index = usize::from(action == Action::Mana);
                let current = self
                    .status
                    .as_ref()
                    .and_then(|s| s.attributes.get(&[0, 2][index]))
                    .copied()
                    .unwrap_or(if index == 0 {
                        u64::from(character.health)
                    } else {
                        0
                    });
                Some(format!(
                    "{}: {} / {}",
                    if index == 0 { "Health" } else { "Mana" },
                    current,
                    self.display_capacities()[index].map_or_else(|| "?".into(), |v| v.to_string())
                ))
            } else {
                None
            };
            let mut item_lines = if let Action::Hotbar(index) = action {
                self.bound_item(usize::from(index)).map(|i| {
                    let count = self.status.as_ref().map_or(0, |s| {
                        s.items
                            .iter()
                            .filter(|owned| owned.slot == 0 && owned.kind == i.kind)
                            .count()
                    });
                    self.catalog
                        .tooltip_options(i, self.status.as_ref(), true, Some(count))
                })
            } else if let Action::Stored(id) = action {
                self.status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .and_then(|w| w.items.iter().find(|i| i.identity == id))
                    .map(|i| {
                        self.catalog.tooltip_options(
                            &i.preview(),
                            self.status.as_ref(),
                            false,
                            None,
                        )
                    })
            } else if let Action::Item(id) | Action::UnlockItem(id) = action {
                self.status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id))
                    .map(|i| self.catalog.tooltip(i, self.status.as_ref()))
            } else if let Action::TradeItem(own, id) = action {
                self.trade_item(own, id)
                    .map(|i| self.catalog.tooltip(i, self.status.as_ref()))
            } else if let Action::BoothListing(id) = action {
                self.status
                    .as_ref()?
                    .booth
                    .items
                    .iter()
                    .find(|i| i.item_id == id)
                    .map(|i| self.catalog.tooltip(&i.preview(), self.status.as_ref()))
            } else if let Action::InspectedItem(id) = action {
                self.status
                    .as_ref()
                    .and_then(|s| s.inspected_equipment.as_ref())
                    .and_then(|e| e.items.iter().find(|i| i.slot == id))
                    .map(|i| self.catalog.tooltip(i, self.status.as_ref()))
            } else if let Some(panel) = self.panel
                && let Some(item_id) = self.craft_ui.slot_item_id(panel, action)
            {
                self.status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == item_id))
                    .map(|i| self.catalog.tooltip(i, self.status.as_ref()))
            } else if let Some(kind) = self.embedded_kind(action) {
                Some(self.catalog.embedded_tooltip(kind, self.status.as_ref()))
            } else if let Action::Offer(kind) = action {
                let currency = if let Some(Panel::Shop(id)) = self.panel {
                    self.catalog.shops.get(&id).map_or(0, |s| s.currency)
                } else {
                    0
                };
                Some(
                    self.catalog
                        .offer_tooltip(kind, currency, self.status.as_ref()),
                )
            } else {
                None
            };
            if let Action::Item(id) = action
                && matches!(self.panel,Some(Panel::Shop(npc)) if self.catalog.shops.get(&npc).is_some_and(|s|s.currency==0))
                && let Some(item) = self
                    .status
                    .as_ref()
                    .and_then(|s| s.items.iter().find(|i| i.identity == id && i.slot == 0))
                && let Some(price) = self.catalog.sell_price(item)
                && let Some(lines) = &mut item_lines
            {
                lines.push(crate::item_catalog::TooltipLine {
                    text: format!("Sell at: {}", crate::currency::text(price)),
                    color: [255, 255, 0],
                });
            }
            let item_text = item_lines
                .as_ref()
                .and_then(|l| l.first())
                .map(|l| l.text.clone());
            let offer_text = if let Action::Offer(id) = action {
                self.catalog
                        .items
                        .get(&id)
                        .map(|i| {
                            let cp=matches!(self.panel,Some(Panel::Shop(shop)) if self.catalog.shops.get(&shop).is_some_and(|s|s.currency==1));
                            format!("{} - {} {}",i.name,crate::currency::text(if cp {i.cp_price}else{i.price}),if cp {"CPs"}else{"silver"})
                        })
            } else {
                None
            };
            let stored_text = if let Action::Stored(id) = action {
                self.status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .and_then(|w| w.items.iter().find(|i| i.identity == id))
                    .map(|i| self.catalog.name(i.kind))
            } else {
                None
            };
            let allocation_text = match action {
                Action::Allocate(index) => Some(format!(
                    "Allocate one {} point. {} available",
                    ["Strength", "Agility", "Vitality", "Spirit"][usize::from(index.min(3))],
                    self.available_points(),
                )),
                _ => None,
            };
            let remaining = if let Action::PartnerTimer(id) = action {
                let p = self.status.as_ref()?.social.partners.get(&id)?;
                let m = p.minutes_left;
                if m == 0 {
                    "Trade partner".to_owned()
                } else {
                    format!(
                        "Remaining trial time: {}h {}m. When the trial is over, you will be formal trade partners.",
                        m / 60,
                        m % 60
                    )
                }
            } else {
                String::new()
            };
            let text = match action {
                Action::PartnerTimer(_) => &remaining,
                // Original English string table (StrRes.ini): 10318 and 10324.
                Action::Proficiencies => "Proficiency",
                Action::Skills => "Skills",
                Action::Proficiency(_)
                | Action::SelectSkill(_)
                | Action::SkillPage(_)
                | Action::SkillTray
                | Action::SkillCategory(_)
                | Action::TrayPage(_)
                | Action::TraySkill(_) => "",
                Action::PurchaseAmount
                | Action::PurchaseMore(_)
                | Action::PurchaseConfirm
                | Action::PurchaseCancel => "",
                Action::Entry(entry) => entry.name(),
                Action::ShopRepair => "Repair",
                Action::ShopHelp => "Help",
                Action::Actions => "Actions",
                Action::CloseActions => "Close",
                Action::Social(social) => social.name(),
                Action::Hotbar(_) => item_text.as_deref().unwrap_or("Shortcut"),
                Action::Stored(_) => stored_text.as_deref().unwrap_or("Stored item"),
                Action::BankAmount => "Silver amount",
                Action::DepositMoney => "Deposit silver",
                Action::WithdrawMoney => "Withdraw silver",
                Action::ClearChat => "Clear received messages",
                Action::Shortcuts => "Keyboard shortcuts",
                Action::Binding(_) => "Click, then press a letter to change this shortcut",
                Action::ResetBindings => "Restore default shortcuts",
                Action::Offer(_) => offer_text.as_deref().unwrap_or("Unknown offer"),
                Action::ShopPrevious => "Previous page",
                Action::ShopNext => "Next page",
                Action::ConfirmDrop => "Drop this item on the ground",
                Action::CancelDrop => "Keep this item",
                Action::Inventory => "Inventory",
                Action::Equipment => "Equipment",
                Action::Item(_)
                | Action::UnlockItem(_)
                | Action::TradeItem(..)
                | Action::BoothListing(_)
                | Action::CraftMainSlot
                | Action::CraftMatSlot
                | Action::CraftGridSlot(_)
                | Action::CraftComposeSlot(_) => item_text.as_deref().unwrap_or("Item unavailable"),
                Action::CraftSubmit => match self.panel {
                    Some(Panel::Embed(_)) => "Embed",
                    Some(Panel::Improve) => "Improve",
                    Some(Panel::Enchant) => "Enchant",
                    Some(Panel::CraftItems) => "Craft",
                    Some(Panel::Compose) => "Compose",
                    _ => "OK",
                },
                Action::CraftPreview if matches!(self.panel, Some(Panel::Embed(_))) => "Remove Gem",
                Action::CraftPreview => "Preview",
                Action::Allocate(_) => allocation_text.as_deref().unwrap_or("Allocate one point"),
                Action::BattlePower => "Battle power evaluation",
                Action::BattleHelp => "Battle power help",
                Action::Health | Action::Mana => gauge_text.as_deref().unwrap_or(""),
                Action::Xp => xp_text.as_str(),
                Action::Stamina => stamina_text.as_str(),
                Action::Status => "Character status",
                Action::Settings => "Options",
                Action::Close
                | Action::CloseTop
                | Action::CloseBattlePower
                | Action::CloseInventory => "Close",
                Action::RoleTab => "Character information",
                Action::Details => "Detailed information",
                Action::Base => "Basic information",
                Action::Exit => "Exit game",
                Action::Name => "Show character names",
                Action::Counter => "Kill counter",
                Action::Music => "Music volume",
                Action::Vsync => "Synchronize frames with the display to prevent tearing.",
                Action::Unlimited => "Remove the FPS limit. V-Sync can still limit frames.",
                Action::FpsLimit => "Drag to set the FPS limit and turn off Unlimited.",
                Action::Sound => "Sound volume",
                Action::Window800 => "800 x 600 window",
                Action::Window1024 => "1024 x 768 window",
                Action::Fullscreen | Action::FullscreenAlt => "Full screen",
                Action::FullShadow => "Full shadows",
                Action::SimpleShadow => "Simple shadows",
                Action::Help => "Help",
                Action::Communication(communication::Control::Heart) => {
                    self.peer_spouse().unwrap_or_default()
                }
                Action::StatusIcon(_) => "",
                Action::WalkRunToggle => "Switch between Walk and Run",
                Action::MinimapToggle => "Show / Hide Minimap",
                Action::InspectEquipment => "Inspect Equipment",
                Action::ScreenMoveToggle => "Screen Movement (hold Alt near an edge)",
                Action::ChatSlider => "Adjust visible chat lines",
                Action::CheckBroadcast => "Check Broadcast messages.",
                Action::CloseInspect => "Close",
                Action::PathFinding | Action::PathCategory(_) | Action::PathSub(_) => "",
                Action::InspectedItem(_) => "Inspected equipment",
                Action::RestoreAppearance(_) => "Restore Appearance",
                Action::Revive => "Revive",
                Action::ReviveHere => "Revive Here",
                Action::ChatChannel => "Chat channel",
                Action::ChatLog => "Chat",
                Action::SendChat => "Send chat",
                Action::ChatRecipients => "Chat recipients",
                Action::Silver => "Drop Silver",
                Action::Credit => "How to get CPs",
                _ => "",
            };
            'tooltip: {
                let Some((_, rect, _)) = self
                    .buttons()
                    .into_iter()
                    .rev()
                    .find(|(a, _, _)| *a == action)
                else {
                    break 'tooltip;
                };
                let item_tip = item_lines.is_some();
                let lines = item_lines.unwrap_or_else(|| {
                    if let Action::StatusIcon(id) = action {
                        return self.status_icon_lines(id);
                    }
                    if let Some(id) = skill_tip {
                        return self
                            .skill_text(id)
                            .into_iter()
                            .map(|text| crate::item_catalog::TooltipLine {
                                text,
                                color: [255, 255, 255],
                            })
                            .collect();
                    }
                    if let Some(mark) = self.path_mark_text(action) {
                        return mark
                            .lines()
                            .map(|line| crate::item_catalog::TooltipLine {
                                text: line.to_owned(),
                                color: [255, 255, 255],
                            })
                            .collect();
                    }
                    vec![crate::item_catalog::TooltipLine {
                        text: text.to_owned(),
                        color: [255, 255, 220],
                    }]
                });
                // A control without text has no tooltip, not an empty box.
                let lines = visible_lines(lines);
                if lines.is_empty() {
                    break 'tooltip;
                }
                let font = if item_tip || skill_tip.is_some() {
                    &self.number_font
                } else {
                    &self.font
                };
                // Status notes are long paragraphs; give them a wider box.
                let wrap_width = if matches!(action, Action::StatusIcon(_)) {
                    300.0
                } else {
                    240.0
                };
                let row_height = if matches!(action, Action::StatusIcon(_)) {
                    15u32
                } else {
                    18
                };
                let mut wrapped = Vec::new();
                for line in lines {
                    if let Some(rows) = crate::unicode_text::wrap(
                        &line.text,
                        wrap_width,
                        12.,
                        crate::unicode_text::Style::Sans,
                    ) {
                        wrapped.extend(rows.into_iter().map(|row| (row, line.color)));
                        continue;
                    }
                    let mut row = String::new();
                    for word in line.text.split_whitespace() {
                        let next = if row.is_empty() {
                            word.to_owned()
                        } else {
                            format!("{row} {word}")
                        };
                        let width = next
                            .chars()
                            .map(|c| font.metrics(c, 12.0).advance_width)
                            .sum::<f32>();
                        if width > wrap_width && !row.is_empty() {
                            wrapped.push((std::mem::take(&mut row), line.color));
                        }
                        if !row.is_empty() {
                            row.push(' ');
                        }
                        row.push_str(word);
                    }
                    if !row.is_empty() {
                        wrapped.push((row, line.color));
                    }
                }
                let text_x = if item_tip {
                    super::render::ITEM_TEXT_X as f32
                } else {
                    5.0
                };
                let width = (wrapped
                    .iter()
                    .map(|(l, _)| {
                        crate::unicode_text::width(l, 12., crate::unicode_text::Style::Sans)
                            .unwrap_or_else(|| {
                                l.chars()
                                    .map(|c| font.metrics(c, 12.0).advance_width)
                                    .sum::<f32>()
                            })
                    })
                    .fold(0.0, f32::max)
                    + text_x
                    + 6.0)
                    .ceil() as u32;
                let width = width.min(self.width).max(if item_tip { 160 } else { 1 });
                let height = (wrapped.len() as u32 * row_height + 8)
                    .max(if item_tip { 72 } else { 1 })
                    .min(self.height - 8);
                let rect = placed_rect(self.panel, self.inventory, self.width, action, rect);
                let status_tip = matches!(action, Action::StatusIcon(_));
                let mut tip = RgbaImage::from_pixel(
                    width,
                    height,
                    if status_tip {
                        image::Rgba([18, 18, 12, 185])
                    } else {
                        image::Rgba([28, 28, 28, 176])
                    },
                );
                if item_tip {
                    border_rgba(
                        &mut tip,
                        [0., 0., width as f32, height as f32],
                        image::Rgba([204, 204, 204, 255]),
                    );
                } else if status_tip {
                    border_rgba(
                        &mut tip,
                        [0., 0., width as f32, height as f32],
                        image::Rgba([205, 205, 205, 255]),
                    );
                }
                let tip_item = match action {
                    Action::Item(id) | Action::UnlockItem(id) => self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == id)),
                    Action::TradeItem(own, id) => self.trade_item(own, id),
                    Action::InspectedItem(id) => self
                        .status
                        .as_ref()
                        .and_then(|s| s.inspected_equipment.as_ref())
                        .and_then(|e| e.items.iter().find(|i| i.slot == id)),
                    Action::Hotbar(index) => self.bound_item(usize::from(index)),
                    _ => None,
                };
                if let Some(item) = tip_item {
                    self.item_icon(&mut tip, item.kind, item.color, [4.0, 5.0, 64.0, 64.0]);
                } else if let Some(panel) = self.panel
                    && let Some(item_id) = self.craft_ui.slot_item_id(panel, action)
                    && let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.identity == item_id))
                {
                    self.item_icon(&mut tip, item.kind, item.color, [4.0, 5.0, 64.0, 64.0]);
                } else if let Some(kind) = self.embedded_kind(action) {
                    self.item_icon(&mut tip, kind, 3, [4., 5., 64., 64.]);
                } else if let Action::BoothListing(id) = action
                    && let Some(i) = self
                        .status
                        .as_ref()?
                        .booth
                        .items
                        .iter()
                        .find(|i| i.item_id == id)
                {
                    self.item_icon(
                        &mut tip,
                        i.item_type,
                        u16::from(i.color),
                        [4., 5., 64., 64.],
                    );
                } else if let Action::Stored(id) = action
                    && let Some(i) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.warehouse.as_ref())
                        .and_then(|w| w.items.iter().find(|i| i.identity == id))
                {
                    self.item_icon(&mut tip, i.kind, i.color(), [4., 5., 64., 64.]);
                } else if let Action::Offer(kind) = action {
                    self.item_icon(&mut tip, kind, 3, [4., 5., 64., 64.]);
                }
                for (i, (line, color)) in wrapped.iter().enumerate() {
                    if 4 + i as u32 * row_height + 14 > height {
                        break;
                    }
                    crate::labels::write_sized(
                        &mut tip,
                        font,
                        line,
                        [
                            crate::unicode_text::right_aligned_x(
                                line,
                                12.,
                                crate::unicode_text::Style::Sans,
                                text_x,
                                width as f32 - text_x - 6.,
                            ),
                            4.0 + (i as u32 * row_height) as f32,
                        ],
                        12.0,
                        *color,
                    );
                }
                return Some((tip, rect));
            }
        }
        None
    }
}
