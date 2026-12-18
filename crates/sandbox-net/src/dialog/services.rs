use super::Snapshot;
mod sockets;

// Map 1700 generator bounds 4687–4694, in stc(61,2) order.
const SMOKEY_ROUTE: &str = "Defeat the eight monsters in this order each round.\n1–4: (93, 552), (305, 686), (474, 599), (658, 490)\n5–8: (701, 326), (650, 987), (556, 96), (996, 693)";

#[derive(Clone, Copy)]
pub(crate) enum Service {
    Director,
    GuildOfficer,
    HillSeal,
    FlyingHead,
    RedLeaf,
    Smokey,
    Yuda,
    Trial(&'static str, &'static str),
    Lottery,
    LotteryHall,
    PrizeBox,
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
            (1002, _, 398, 392) if npc.identity == 10003 => Some(Self::Director),
            (1038, 2, 44, 60) if npc.lookface == 8160 && npc.sort == 1 => Some(Self::GuildOfficer),
            (1700, 2, 607, 637) if npc.identity == 3601 => Some(Self::FlyingHead),
            (1700, 2, 609, 633) if npc.identity == 3602 => Some(Self::RedLeaf),
            (1700, 2, 611, 638) if npc.identity == 3603 => Some(Self::Smokey),
            (1020, 2, 436, 311) if npc.identity == 3600 => Some(Self::Yuda),
            (1036, 2, 212, 188) if npc.identity == 923 => Some(Self::Lottery),
            (700, 2, 40, 50) if npc.identity == 924 => Some(Self::LotteryHall),
            (700, 2, 45 | 49 | 53 | 57, 43 | 47 | 51 | 55 | 59) if matches!(npc.identity, 925..=940 | 942..=945) => {
                Some(Self::PrizeBox)
            }
            (1700, 2, 883, 447) if npc.identity == 3606 => Some(Self::Trial(
                "Embedding hate teeth in the dent.",
                "SwiftDevil",
            )),
            (1700, 2, 920, 929) if npc.identity == 3607 => Some(Self::Trial(
                "You might be interested in the pixie pixie.",
                "Banshee",
            )),
            (1700, 2, 331, 340) if npc.identity == 3608 => Some(Self::Trial(
                "The seal is opened with a string of dragons.",
                "Puyo",
            )),
            (1700, 2, 715, 744) if npc.identity == 3609 => {
                Some(Self::Trial("Clean up the smugness.", "CleansingDevil"))
            }
            (1700, _, 444, 878) if npc.identity == 3605 => Some(Self::HillSeal),
            (1036, 2, 263, 249) if npc.identity == 1550 => Some(Self::Sockets),
            (1036, _, 298, 217) if npc.identity == 300500 => Some(Self::Rebirth),
            (1004, 2, 44, 33) if npc.identity == 10022 => Some(Self::Trojan),
            _ if npc.guild_pole(map) => Some(Self::Pole),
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
            Self::GuildOfficer => match prompt {
                "The income per week is as follows: 3000 You can receive it from the owner from Monday to Friday." =>
                {
                    labels = &[
                        ("I'm gonna get it.", "Claim 3,000 CPs"),
                        ("It's none of my business.", "Cancel"),
                    ];
                    "The winning guild's leader can claim 3,000 CPs once a week, Monday through Friday."
                }
                "The gang war is held every Saturday for two days." => {
                    labels = &[("I see.", "Close")];
                    "Your guild is not eligible for this week's reward. Guild War takes place on Saturday and Sunday."
                }
                "If you're not the boss of a gang, how can you use the capital's income?" => {
                    labels = &[("Excuse me.", "Close")];
                    "Only the winning guild's leader can claim this reward."
                }
                "You can come back next week." => {
                    labels = &[("What a shame.", "Close")];
                    "This week's reward has already been claimed."
                }
                "Only members of the general gang have the right to receive income from the general altar, from Monday to Friday next week." =>
                {
                    labels = &[("See you later.", "Close")];
                    "The winning guild's leader can claim the reward next Monday through Friday."
                }
                "It's a week's total revenue. 3000 Please put it away. The next gang war will start this weekend for two days." =>
                {
                    labels = &[("Thank you.", "Close")];
                    "You received 3,000 CPs for winning Guild War. The next battle starts this weekend."
                }
                _ => return,
            },
            Self::Director => match prompt {
                "It's inevitable to walk the streets, to have an enemy who must be in the company of the whole gang." =>
                {
                    labels = &[("Think about it.", "Cancel")];
                    "Enter the name of the guild you want to declare an enemy."
                }
                "Congratulations on your success, and I hope your gang will be on its feet in the future!" =>
                {
                    labels = &[("Huh?", "Close")];
                    "The guild was added to your enemy list."
                }
                "Well, it's not easy to get through this, and it's good for everyone. Which gang do you want to break up with?" =>
                {
                    labels = &[("Think about it.", "Cancel")];
                    "Enter the name of the guild you want to remove from your enemy list."
                }
                "Congratulate you for your success in breaking down the enemy and hope your gang will flourish in the future!" =>
                {
                    labels = &[("Huh?", "Close")];
                    "The guild was removed from your enemy list."
                }
                "A good three gang, with a coalition gang working together, will help the gang develop, but the alliance will require two gangleaders!" =>
                {
                    labels = &[("Ready.", "Form alliance"), ("Think about it.", "Cancel")];
                    "Form an alliance with the other guild leader on your team?"
                }
                "Congratulations on your alliance. I hope your gang will get on with it!" => {
                    labels = &[("Huh?", "Close")];
                    "Your guilds have formed an alliance."
                }
                "If we don't all work together, then it's no big deal. It's no shame we're dissolving the gang." =>
                {
                    labels = &[("Think about it.", "Cancel")];
                    "Enter the name of the guild you want to end your alliance with."
                }
                "Congratulate you for your success in disarming the alliance and hope your gang will flourish in the future!" =>
                {
                    labels = &[("Huh?", "Close")];
                    "The alliance has ended."
                }
                _ => return,
            },
            Self::RedLeaf => {
                if let Some(report) = prompt.strip_prefix("40,000 dead souls have collapsed. ") {
                    // 5031512 reads the server's counter into variable 6.
                    if let Some((count, _)) = report.split_once(" Joe,")
                        && let Ok(points) = count.parse::<u32>()
                        && points <= 40_000
                    {
                        page.text = format!(
                            "You have earned {points} of 40,000 points. You need {} more.",
                            40_000 - points
                        );
                    }
                    return;
                }
                if prompt.starts_with("You can't just grow up in a day's work.") {
                    labels = &[(
                        "How high is that mountain in the mirror?",
                        "Check my points",
                    )];
                    "Would you like to check your progress in the second trial?"
                } else if prompt
                    .starts_with("Yes, your patience and strength have gone beyond the human realm")
                {
                    labels = &[("Thank you for your pointers.", "Continue")];
                    "You have completed the second trial. Visit Smokey at (611, 638)."
                } else {
                    return;
                }
            }
            Self::FlyingHead
                if prompt.contains("I've told Redleaf your story,")
                    && page
                        .options
                        .iter()
                        .any(|(_, s)| s.replace('~', " ") == "Thank you very much.") =>
            {
                labels = &[("Thank you very much.", "Hand over three items")];
                "Give me the three items from CleansingDevil to finish the first trial. Then visit RedLeaf at (609, 633)."
            }
            Self::Yuda if prompt.contains("You can be reborn now.") => {
                labels = &[
                    ("I'm willing to be reborn.", "Review second rebirth"),
                    ("I still have my wish.", "Cancel"),
                ];
                "You have completed the trials. Would you like to review your second rebirth options?"
            }
            Self::Yuda
                if prompt
                    == "You've reached the highest professional title of Wushu. You're reborn. 5 Employment options:" =>
            {
                labels = &[("Think again.", "Cancel")];
                "Which class would you like to choose for your second rebirth?"
            }
            Self::Yuda
                if prompt.starts_with(
                    "Will you be willing to be reincarnated as a champion if you retain all skills",
                ) =>
            {
                labels = &[("I do.", "Choose Trojan"), ("Think again.", "Cancel")];
                "Continue as a Trojan? Retained skills become available again as you level up. You will choose your build next."
            }
            Self::Yuda
                if prompt
                    == "There is also an opportunity to change the shape of the reincarnation. What is your choice?" =>
            {
                labels = &[
                    ("Small build", "Confirm small build"),
                    ("Large build", "Confirm large build"),
                    ("Think again.", "Cancel"),
                ];
                "Choose your build to confirm your second rebirth."
            }
            Self::Smokey
                if prompt.starts_with("Breaking the spell in which they are confined,")
                    || prompt
                        .starts_with("And the curse of confinement has not yet been broken,") =>
            {
                page.text = format!("Complete nine rounds to break the curse. {SMOKEY_ROUTE}");
                return;
            }
            Self::Smokey
                if prompt.starts_with("A thousand years of snakes, the leader of the Steed,") =>
            {
                "Look for the key to Puyo's seal. DemonLord, SerpentSpirit, FiendLord, FuryApe, HadesLord, DemonBat, FurySkeleton and FearlessBeast can drop it. Take it to the seal at (331, 340)."
            }
            Self::Smokey if prompt.starts_with("The blood of the demon has been lost.") => {
                // cq_action 5031650–57 selects one of eight progress pages.
                for step in 1..=8 {
                    let remaining = (9 - step) * 2400;
                    let report = format!(
                        "The blood of the demon has been lost. {} It's all that's left. {remaining} I know him.",
                        step * 2400
                    );
                    if prompt.starts_with(&report) {
                        page.text = format!(
                            "You have completed {step} of 9 rounds. {remaining} points remain.\n{SMOKEY_ROUTE}"
                        );
                        return;
                    }
                }
                return;
            }
            Self::Smokey
                if prompt.starts_with("You've completely drained the blood of the devil") =>
            {
                labels = &[("I'll keep an eye out.", "Finish the third trial")];
                "You have completed all nine rounds. Finish this trial, then find the key to Puyo's seal."
            }
            Self::Smokey
                if prompt.starts_with(
                    "You did it! You saved us! You cleansed the abyss of despair!",
                ) =>
            {
                "Return to Yuda at (436, 311) to choose your second rebirth."
            }
            Self::Smokey | Self::FlyingHead | Self::Yuda => return,
            Self::Trial(action, boss) => {
                if let Some((_, label)) = page
                    .options
                    .iter_mut()
                    .find(|(_, s)| s.replace('~', " ").trim() == action)
                {
                    *label = format!("Summon {boss}");
                    page.text = format!("Summon {boss}? This consumes the materials listed below.");
                }
                return;
            }
            Self::PrizeBox => {
                labels = &[("Well, you're a real bitch.", "OK")];
                if prompt
                    == "Your backpack space is not enough, so if you win the prize, you may not get the prize!"
                {
                    "Free one bag slot before opening a prize box."
                } else if prompt.starts_with("Don't forget you've tried your luck once,") {
                    "You've used this entry. Return to Market to enter again."
                } else {
                    return;
                }
            }
            Self::LotteryHall => match prompt {
                "See? These are the fortune boxes, a magic box, and I can't tell you what the prize will be. Try your luck." =>
                {
                    labels = &[
                        ("Please send me out.", "Return to Market"),
                        ("I just want to know the relevant rules.", "Lottery rules"),
                        ("Well, I didn't say I was leaving.", "Stay here"),
                    ];
                    "Choose one prize box per entry. Keep one bag slot free for the prize."
                }
                "You haven't taken the prize yet, are you going out?" => {
                    labels = &[
                        ("Good thing you reminded me.", "Stay here"),
                        ("Yeah, bye.", "Leave without opening a box"),
                    ];
                    "You still have an unused entry. Return to Market?"
                }
                rules if rules.starts_with("Lucky Box is a magic box,") => {
                    "Each entry lets you open one box. To play again, return to Market."
                }
                _ => return,
            },
            Self::Lottery => {
                if page
                    .options
                    .iter()
                    .any(|(_, s)| s.replace('~', " ").trim() == "I'm going to take the lottery.")
                {
                    labels = &[
                        ("I'm going to take the lottery.", "Pay 27 CPs and enter"),
                        ("I just want to know the relevant rules.", "Lottery rules"),
                        ("I'm going somewhere else.", "Cancel"),
                    ];
                    "Entry costs 27 CPs and requires one free bag slot. Choose one prize box per entry."
                } else if prompt.starts_with("You'll follow me to the lottery,") {
                    "Choose one box per entry. After opening a box, return to Market to enter again."
                } else if prompt
                    == "The sky stone is not enough for you to enter the chalk house. Please come back with enough."
                {
                    "You need 27 CPs to enter the lottery."
                } else if prompt
                    == "Do you want to go in like this? Your backpack seems like you can't pack anything anymore."
                {
                    "Free one bag slot before entering the lottery."
                } else if prompt.starts_with("Did you ever leave the venue without a prize?")
                    && page
                        .options
                        .iter()
                        .any(|(_, s)| s.replace('~', " ").trim() == "That's great.")
                {
                    labels = &[
                        ("That's great.", "Return to the lottery"),
                        ("You're wrong.", "Cancel"),
                    ];
                    "You still have an unused entry. Return to choose your prize box?"
                } else {
                    return;
                }
            }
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
                    labels = &[
                        ("Fix the dragon pole.", "Set repair budget"),
                        ("It's okay.", "Cancel"),
                    ];
                    "How would you like to manage the guild pole?"
                }
                "Only the boss can use gang funds to repair the pillars." => {
                    labels = &[("All right.", "Close")];
                    "Only the guild leader can use guild funds to repair the pole."
                }
                "I'm sorry, but you can't fix the dragon poles now. Only the masters who took over the gang ring can use gang funds to do therepairs." =>
                {
                    labels = &[("Oh, I know.", "Close")];
                    "Only the leader of the guild that controls the pole can pay for repairs."
                }
                "How much would you like to spend in healing this pillar?" => {
                    if let Some((_, _, label)) = &mut page.input {
                        *label = "Guild silver".into();
                    }
                    return;
                }
                "How much will you pay to fix it?" => {
                    labels = &[("I'll think about it.", "Cancel")];
                    if let Some((_, _, label)) = &mut page.input {
                        *label = "Guild silver".into();
                    }
                    "How much guild silver should be used for automatic pole repairs?"
                }
                "Your Excellency has set it up successfully, and the dragon pillars will be repaired automatically." =>
                {
                    labels = &[("All right.", "Close")];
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
