use super::Snapshot;

#[derive(Clone, Copy)]
pub(crate) enum Service {
    Trojan,
    Pole,
    Training,
    House,
}
impl Service {
    pub(crate) fn at(map: u32, npc: &crate::packet::NpcInfo) -> Option<Self> {
        match (map, npc.kind, npc.x, npc.y) {
            (1004, 2, 44, 33) if npc.identity == 10022 => Some(Self::Trojan),
            (1038, 10, 84, 99) if npc.sort == 17 => Some(Self::Pole),
            (1002, 2, 350, 335) => Some(Self::Training),
            (1036, _, _, _) if npc.identity == 30156 => Some(Self::House),
            _ => None,
        }
    }

    // Rewrite only known labels on a completed page. Never infer a link
    // number from a task ID or add actions that the server withheld.
    pub(super) fn describe(self, page: &mut Snapshot) {
        let prompt = page.text.replace('~', " ");
        let prompt = prompt.trim();
        let mut labels: &[(&str, &str)] = &[];
        let text = match self {
            Self::Trojan => match prompt {
                // 10751–54 branch to 730100. The unused 10759 lists a different threshold.
                "The promotion to the battle warrior requires strength. 60 Above, smart. 25 Above, physical. 25 You have to do more than that ifyou don't meet your demands." => {
                    "Promotion to VeteranTrojan requires level 40, 60 Strength, 25 Agility and 25 Vitality."
                }
                _ => return,
            },
            Self::Pole => match prompt {
                "What can I do for you?"
                    if page
                        .options
                        .iter()
                        .any(|(_, s)| s.replace('~', " ") == "Fix the dragon pole.") =>
                {
                    labels = &[("Fix the dragon pole.", "Set repair budget")];
                    "How would you like to manage the guild pole?"
                }
                "Only the boss can use gang funds to repair the pillars." => {
                    "Only the guild leader can use guild funds to repair the pole."
                }
                "How much will you pay to fix it?" => {
                    if let Some((_, _, label)) = &mut page.input {
                        *label = "Guild silver".into();
                    }
                    "How much guild silver should be used for automatic pole repairs?"
                }
                "Your Excellency has set it up successfully, and the dragon pillars will be repaired automatically." => {
                    "The repair budget is set. The guild pole will be repaired automatically."
                }
                _ => return,
            },
            Self::Training => match prompt {
                "Do you want to go to the club's practice fields? I'll charge you for free, the rest of them. 1000 Two." =>
                {
                    labels = &[
                        ("Okay, I'm going.", "Training details"),
                        ("No, I'll do it myself.", "Cancel"),
                    ];
                    "Would you like to enter the Training Ground? Entry costs 1,000 silver."
                }
                "The practice of working in it can be done without the use of weapons and equipment, not even the use of power." =>
                {
                    labels = &[
                        ("So good, I went.", "Pay 1,000 silver and enter"),
                        ("Forget it, I like to practice.", "Cancel"),
                    ];
                    "Choose a stake or magic target below your level. Enter the Training Ground for 1,000 silver?"
                }
                _ => return,
            },
            Self::House => match prompt {
                "What can I do for you?" => {
                    labels = &[
                        ("I'm going home.", "Enter my house"),
                        ("Upgrade to Level 2.", "Review house upgrade"),
                    ];
                    "How can I help with your house?"
                }
                "To buy a house, you have to be prepared, in addition to a permit. 30 Ten thousandaires." => {
                    "You need a House Permit and 300,000 silver to buy a house."
                }
                "Do you want to buy a house? Just spend it again. 30 It's all right to have a home of its own." =>
                {
                    labels = &[
                        ("I'll buy.", "Buy house"),
                        ("It's expensive, I don't want it.", "Cancel"),
                    ];
                    "Spend your House Permit and 300,000 silver to buy a house?"
                }
                "The upgrade to a level II house requires an upgrade certificate for a level II house and pays half a million taels." =>
                {
                    labels = &[
                        ("I'm ready.", "Upgrade house"),
                        ("I'll get ready.", "Cancel"),
                    ];
                    "Spend your upgrade certificate and 500,000 silver to upgrade your house to level 2?"
                }
                "You don't have half a million taels on you. Please get the money back." => {
                    "You need 500,000 silver for this upgrade."
                }
                "Your house has reached its second level, and you don't have to upgrade." => {
                    "Your house is already level 2."
                }
                _ => return,
            },
        };
        page.text = text.into();
        for (_, option) in &mut page.options {
            let source = option.replace('~', " ");
            if let Some((_, label)) = labels.iter().find(|(old, _)| *old == source.trim()) {
                *option = (*label).into();
            }
        }
    }
}
