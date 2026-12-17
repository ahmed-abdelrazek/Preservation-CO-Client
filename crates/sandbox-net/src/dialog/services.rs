use super::Snapshot;
mod sockets;

#[derive(Clone, Copy)]
pub(crate) enum Service {
    HillSeal,
    Sockets,
    Rebirth,
    Trojan,
    Pole,
    Training,
    House,
}
impl Service {
    pub(crate) fn at(map: u32, npc: &crate::packet::NpcInfo) -> Option<Self> {
        match (map, npc.kind, npc.x, npc.y) {
            (1700, _, 444, 878) if npc.identity == 3605 => Some(Self::HillSeal),
            (1036, 2, 263, 249) if npc.identity == 1550 => Some(Self::Sockets),
            (1036, _, 298, 217) if npc.identity == 300500 => Some(Self::Rebirth),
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
            Self::HillSeal
                if prompt
                    == "Are you sure you want to open the seal and call the mountain boy?" =>
            {
                labels = &[
                    ("Yeah.", "Summon HillSpirit"),
                    ("The seal will not be opened for the time being.", "Cancel"),
                ];
                "Open the seal and summon HillSpirit? This consumes the three materials listed below."
            }
            Self::HillSeal => return,
            Self::Sockets => return sockets::describe(page),
            Self::Rebirth => {
                labels = &[
                    ("Let's hear it.", "Explain rebirth"),
                    ("I want to be reborn immediately.", "Show rebirth options"),
                    ("Think again.", "Cancel"),
                    ("I do.", "Choose Warrior"),
                    ("Let me think about it for a moment.", "Cancel"),
                ];
                match prompt {
                    "I spent my whole life studying the changes in the universe, and I finally got involved in the mystery of the return of thehuman being." => {
                        "I can help you start a new life. Would you like to learn about rebirth?"
                    }
                    "As long as you have reached a certain level in this life and have received the highest professional title,It can lead to a return to life, and then to a freer distribution of personality attributes, andLearn more martial arts skills. But rebirth requires a Neo-Silk to succeed." => {
                        "First rebirth requires your final promotion, the required level and a Celestial Stone. You can choose a new class and redistribute your attribute points."
                    }
                    "You may choose the following two options for re-naming." => {
                        "Choose blessed or ordinary rebirth."
                    }
                    "God's salvation is to use the spirit of the heavens and the earth to bind the magical energy of Nebraska.In a piece of equipment that you were wearing when you were reborn, it's possible to reduce the amount of equipment with thedivine attributes.His Excellency has suffered harm, but the Neo-Site will disappear when it succeeds in rebirth." => {
                        "Blessed rebirth consumes a Celestial Stone and can add damage reduction to a piece of equipped gear. You need two free inventory slots."
                    }
                    "After God's rebirth, the essence of the Nebraska will be transformed into a random attachment to God's divine attributes.On the weapons or equipment that you are wearing, you will no longer have access to high-quality stones, the attic.Are you sure that God will come back?" => {
                        "The server chooses a piece of equipped gear for the blessing. You give up the ordinary rebirth gem. Continue to class selection?"
                    }
                    "You've reached the highest professional title of Wushu. You're reborn. 5 Employment options:" => {
                        "Choose your class after rebirth."
                    }
                    "Will you be willing to be reborn as a soldier, with cyclones and blood and new XP-skilled iron cloths?" => {
                        "Do you want to become a Warrior?"
                    }
                    "There is also an opportunity to change the shape of the reincarnation. What is your choice?" => {
                        "Choose your new build."
                    }
                    "Everything is born and the seven jewels are converted into eternal gods, with a lack of capacity to refine them." => {
                        "Confirm blessed rebirth? This consumes your Celestial Stone. The blessing applies to eligible equipped gear."
                    }
                    _ => return,
                }
            }
            Self::Trojan => match prompt {
                "The career of warriors is a battle warrior, and the advantages of life are more obvious. What, promotion? If you have notlearned the xp skills, you can now study." =>
                {
                    labels = &[
                        ("Promotion", "Promote to VeteranTrojan"),
                        ("Learning skills.", "Learn skills"),
                        ("Learning xp skills", "Learn XP skills"),
                        ("Think about it.", "Maybe later"),
                    ];
                    "You can become a VeteranTrojan or learn skills. What would you like to do?"
                }
                "Congratulations, Your Excellency, who is now a warrior of all ages, and as long as you continue to work, you will achieve agreat deal." => {
                    "Congratulations! You are now a VeteranTrojan."
                }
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
