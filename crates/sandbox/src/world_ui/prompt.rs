use super::social_panels::SocialTextField;
use super::*;
#[derive(Default, Clone)]
pub(super) struct Digits(pub String);
impl std::fmt::Debug for Digits {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("[private]")
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Silver,
    Drop(u32),
    Credit,
    Delete,
    Donation(u32),
    Remove(u32),
    LeaveGuild(u32),
    Repair(u32, u32, u64),
    Socket(u32, sandbox_net::items::Socket),
    Kick(u32),
    Give(u32, u32),
    Password(u32),
}
use Kind::*;
impl Kind {
    pub(super) fn input(self) -> bool {
        matches!(self, Silver | Password(_) | Donation(_))
    }
}
impl View {
    pub(crate) fn furniture_target(&mut self, id: u32) -> Command {
        self.open_prompt(Remove(id))
    }
    pub(super) fn open_prompt(&mut self, k: Kind) -> Command {
        self.social_ui.prompt = Some(k);
        self.social_ui.digits.0.clear();
        self.social_ui.active_input = k.input().then_some(SocialTextField::Prompt);
        self.revision = self.revision.wrapping_add(1);
        Command::None
    }
    pub(super) fn shop_repair(
        &mut self,
        npc: u32,
        id: u32,
        revision: u64,
        confirmed: bool,
    ) -> Command {
        let Some(s) = self.status.as_ref().filter(|s| s.revision == revision) else {
            return Command::Notice("Inventory changed. Select the item again.".into());
        };
        let Some(item) = s.items.iter().find(|i| i.identity == id && i.slot == 0) else {
            return Command::None;
        };
        let broken = item.broken_equipment();
        if broken {
            if !(1..=8).contains(&crate::item_catalog::slot(item.kind)) {
                return Command::Notice("Select damaged equipment in your inventory".into());
            }
            if !sandbox_net::items::has_repair_meteors(&s.items) {
                return Command::Notice(
                    "You don’t have 5 meteors to repair the damaged item.".into(),
                );
            }
            if !confirmed {
                return self.open_prompt(Repair(npc, id, revision));
            }
        } else if confirmed {
            return Command::None;
        }
        Command::Repair {
            revision,
            npc,
            item: id,
            meteors: broken,
        }
    }
    pub(super) fn accept_prompt(&mut self, k: Kind) -> Command {
        let raw = std::mem::take(&mut self.social_ui.digits.0);
        self.cancel_market_dialog();
        self.revision = self.revision.wrapping_add(1);
        match k {
            Repair(npc, id, revision) if self.repair && self.panel == Some(Panel::Shop(npc)) => {
                self.shop_repair(npc, id, revision, true)
            }
            Socket(npc, request) if self.panel == Some(Panel::Embed(npc)) => {
                Command::Socket(npc, vec![request])
            }
            Donation(g) => {
                let amount = raw.parse::<u32>().unwrap_or(0);
                if amount == 0
                    || amount > i32::MAX as u32
                    || self
                        .status
                        .as_ref()
                        .and_then(|s| s.attributes.get(&4))
                        .is_none_or(|n| *n < u64::from(amount))
                {
                    return Command::Notice(
                        "Enter a positive donation within your silver balance.".into(),
                    );
                }
                self.open_prompt(Give(g, amount))
            }
            LeaveGuild(g) | Kick(g) | Give(g, _)
                if self
                    .status
                    .as_ref()
                    .and_then(|s| s.guild.as_ref())
                    .is_some_and(|guild| guild.identity == g) =>
            {
                let (action, param, name) = match k {
                    Give(_, n) => (11, n, None),
                    Kick(_) => (4, 0, self.social_ui.guild_selected.clone()),
                    _ => (3, 0, None),
                };
                self.change_guild_tab(guild_panel::Tab::Status);
                Command::GuildAction {
                    action,
                    param,
                    name,
                }
            }
            Remove(id) => Command::RemoveFurniture(id),
            Delete if self.panel == Some(Panel::Settings) => {
                let Some(id) = self.status.as_ref().map(|s| s.character.identity) else {
                    return Command::None;
                };
                self.open_prompt(Password(id))
            }
            Password(id)
                if self.panel == Some(Panel::Settings)
                    && self
                        .status
                        .as_ref()
                        .is_some_and(|s| s.character.identity == id) =>
            {
                match raw.parse::<u32>() {
                    Ok(value) if value <= i32::MAX as u32 => Command::DeleteCharacter(id, value),
                    _ => Command::Notice("Enter your numeric warehouse password.".into()),
                }
            }
            Credit if self.inventory => Command::CreditPage,
            Silver | Drop(_) if self.inventory => {
                let amount = if let Drop(n) = k {
                    n
                } else {
                    raw.parse::<u32>().unwrap_or(0)
                };
                let Some(s) = &self.status else {
                    return Command::None;
                };
                if amount < 100 {
                    return Command::Notice("You should drop at least 100 silver.".into());
                }
                if amount > i32::MAX as u32
                    || u64::from(amount) > s.attributes.get(&4).copied().unwrap_or_default()
                {
                    return Command::Notice("You do not have enough silver.".into());
                }
                if k == Silver {
                    return self.open_prompt(Drop(amount));
                }
                Command::DropSilver(s.revision, amount)
            }
            _ => Command::None,
        }
    }
    pub(super) fn draw_prompt(&self, img: &mut RgbaImage, k: Kind, x: f32, y: f32) {
        let (title, line) = match k {
            Repair(..) => ("Pay 5 meteors to repair".into(), "this damaged item?"),
            Socket(_, r) => (
                format!("Remove gem from socket {}?", r.slot()),
                "The gem will disappear if removed.",
            ),

            Donation(_) => ("Donate Silver".into(), ""),
            LeaveGuild(_) => ("Leave your guild?".into(), ""),
            Kick(_) => (
                format!(
                    "Remove {} from your guild?",
                    self.social_ui.guild_selected.as_deref().unwrap_or_default()
                ),
                "",
            ),
            Give(_, n) => (
                format!("Donate {} silver to your guild?", crate::currency::text(n)),
                "",
            ),
            Remove(_) => (
                "Delete this furniture?".into(),
                "This action cannot be undone.",
            ),
            Delete => {
                self.market_label(
                    img,
                    "This also deletes items, silver and friends.",
                    x + 12.,
                    y + 56.,
                    [255, 172, 107],
                );
                (
                    "Permanently delete this character?".into(),
                    "All character progress will be lost.",
                )
            }
            Password(_) => ("Warehouse password (0 if none)".into(), ""),
            Silver => ("Drop Silver".into(), ""),
            Drop(n) => (
                format!("Drop {} silver on the ground?", crate::currency::text(n)),
                "Other players may pick it up.",
            ),
            Credit => (
                "Open the old CP website at us.91.com?".into(),
                "HTTP only. No passwords or payments.",
            ),
        };
        self.market_label(img, &title, x + 12., y + 13., [255, 230, 75]);
        if k.input() {
            social_panels::draw_panel_box(
                img,
                [x + 12., y + 40., 262., 21.],
                [33, 62, 79, 255],
                [7, 25, 36, 255],
            );
            let value = if matches!(k, Password(_)) {
                "*".repeat(self.social_ui.digits.0.len())
            } else {
                crate::currency::text(&self.social_ui.digits.0)
            };
            self.market_label(img, &format!("{value}|"), x + 16., y + 42., [255; 3]);
        } else {
            self.market_label(img, line, x + 12., y + 36., [255; 3]);
        }
    }
}
// Frozen Common.ini [Emoney] URL. Never pass arbitrary asset text to a shell.
pub(crate) fn open_credit() -> std::io::Result<()> {
    #[cfg(windows)]
    let mut cmd = std::process::Command::new("explorer.exe");
    #[cfg(not(windows))]
    let mut cmd = std::process::Command::new("xdg-open");
    let mut child = cmd.arg("http://us.91.com/tq/tqcard.htm").spawn()?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}
