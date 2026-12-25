use super::*;
impl View {
    pub(super) fn add_panel_buttons(&self, b: &mut Vec<(Action, [f32; 4], &'static str)>) {
        match self.panel {
            Some(Panel::Proficiencies) => {
                for (category, art) in [(0, "Button90"), (1, "Button91"), (2, "Button92")] {
                    b.push((
                        Action::SkillCategory(category),
                        [44. + f32::from(category) * 66., 417., 64., 21.],
                        art,
                    ));
                }
                b.push((
                    Action::SkillPage(false),
                    [223., 350., 17., 17.],
                    "Button203",
                ));
                b.push((Action::SkillPage(true), [223., 384., 17., 17.], "Button204"));
                for (i, p) in self
                    .proficiency_group()
                    .into_iter()
                    .skip(self.weapons.page * 6)
                    .take(6)
                    .enumerate()
                {
                    b.push((
                        Action::Proficiency(p.identity),
                        [57., 187. + i as f32 * 38., 160., 37.],
                        "",
                    ));
                }
            }
            Some(Panel::Skills) => {
                for (category, art) in [(2, "Button200"), (0, "Button201"), (1, "Button202")] {
                    let column = if category == 2 {
                        0
                    } else if category == 0 {
                        1
                    } else {
                        2
                    };
                    b.push((
                        Action::SkillCategory(category),
                        [44. + column as f32 * 66., 417., 64., 21.],
                        art,
                    ));
                }
                b.push((
                    Action::SkillPage(false),
                    [223., 350., 17., 17.],
                    "Button203",
                ));
                b.push((Action::SkillPage(true), [223., 384., 17., 17.], "Button204"));
                for (i, skill) in self
                    .skill_group(self.skills.category)
                    .into_iter()
                    .skip(self.skills.page * 6)
                    .take(6)
                    .enumerate()
                {
                    b.push((
                        Action::SelectSkill(skill.identity),
                        [57., 187. + i as f32 * 38., 37., 37.],
                        "",
                    ));
                }
            }
            Some(Panel::Status) => {
                for (action, key, art) in [
                    (Action::Base, "132-1150", "Button71"),
                    (Action::Details, "132-1151", "Button72"),
                ] {
                    let mut r = self.rect(key);
                    r[0] += 40.0;
                    r[1] += 120.0;
                    b.push((action, r, art));
                }
                if !self.details && self.available_points() > 0 {
                    for (index, key) in [
                        (0, "132-1565"),
                        (1, "132-1562"),
                        (2, "132-1563"),
                        (3, "132-1564"),
                    ] {
                        let mut r = self.rect(key);
                        r[0] += 40.0;
                        r[1] += 120.0;
                        b.push((Action::Allocate(index), r, "Button70"));
                    }
                }
            }
            Some(Panel::Settings) => {
                for (action, key, art) in [
                    (Action::CloseTop, "138-1535", "Button5"),
                    (Action::Close, "138-1531", "Button3"),
                    (Action::Help, "138-1667", "Button4"),
                    (Action::Exit, "138-1070", "Button103"),
                    (Action::FullShadow, "138-1072", "Button104"),
                    (Action::SimpleShadow, "138-1077", "Button105"),
                    (Action::Window800, "138-1076", "Button100"),
                    (Action::Window1024, "138-1079", "Button100"),
                    (Action::Fullscreen, "138-1078", "Button101"),
                    (Action::FullscreenAlt, "138-1080", "Button101"),
                    (Action::DeleteCharacter, "138-1532", "Button102"),
                    (Action::Shortcuts, "138-1081", "Button107"),
                    (Action::Furniture, "138-1082", "Button108"),
                    (Action::Name, "138-1083", "Check100"),
                    (Action::Counter, "138-1087", "Check101"),
                    (Action::MusicSwitch, "138-1566", "MusicSwitch"),
                ] {
                    let mut r = self.rect(key);
                    r[0] += 327.0;
                    r[1] += 237.0 + (self.height - 768) as f32 * 0.5;
                    if matches!(action, Action::Help | Action::Close) {
                        r[1] += DISPLAY_ROWS as f32;
                    }
                    b.push((action, r, art));
                }
                let y = 265.0 + (self.height - 768) as f32 * 0.5;
                b.push((Action::Music, [407.0, y, 92.0, 36.0], ""));
                b.push((Action::Sound, [563.0, y, 92.0, 36.0], ""));
                b.push((Action::Vsync, [361., y + 207., 83., 18.], "MusicSwitch"));
                b.push((
                    Action::Unlimited,
                    [563., y + 207., 100., 18.],
                    "MusicSwitch",
                ));
                b.push((
                    Action::FpsLimit,
                    [FPS_TRACK_X, y + 225., FPS_TRAVEL + 12., 36.],
                    "",
                ));
            }
            Some(Panel::Shortcuts) => {
                let y = (self.height - 768) as f32 * 0.5;
                b.push((Action::CloseTop, [683.0, 262.0 + y, 15.0, 13.0], "Button5"));
                b.push((Action::Help, [369.0, 494.0 + y, 62.0, 20.0], "Button4"));
                b.push((Action::Close, [601.0, 494.0 + y, 62.0, 20.0], "Button3"));
                b.push((
                    Action::ResetBindings,
                    [588.0, 455.0 + y, 58.0, 20.0],
                    "Button321",
                ));
                for i in 0..5 {
                    b.push((
                        Action::Binding(i),
                        [454.0, 313.0 + y + i as f32 * 30.0, 86.0, 24.0],
                        "",
                    ));
                }
            }
            Some(Panel::Warehouse(id)) => {
                let sash = self.sash_rows(id);
                let w = self
                    .status
                    .as_ref()
                    .and_then(|s| s.warehouse.as_ref())
                    .filter(|w| w.npc == id);
                if sash.is_some() {
                    b.push((Action::CloseTop, [135., 87., 14., 13.], "Button5"));
                } else {
                    b.extend(warehouse_base_buttons());
                    if w.is_some_and(|w| w.items.len() > 20) || self.shop_page > 0 {
                        b.push((
                            Action::ShopPrevious,
                            [232.0, 352.0, 17.0, 17.0],
                            "Button203",
                        ));
                        b.push((Action::ShopNext, [232.0, 386.0, 17.0, 17.0], "Button204"));
                    }
                }
                if let Some(w) = w {
                    for (i, item) in w
                        .items
                        .iter()
                        .skip(self.shop_page * 20)
                        .take(sash.map_or(20, |rows| rows * 3))
                        .enumerate()
                    {
                        b.push((
                            Action::Stored(item.identity),
                            if sash.is_some() {
                                [
                                    16. + (i % 3) as f32 * 42.,
                                    103. + (i / 3) as f32 * 42.,
                                    40.,
                                    40.,
                                ]
                            } else {
                                [
                                    20.0 + (i % 5) as f32 * 43.0,
                                    233.0 + (i / 5) as f32 * 43.0,
                                    40.0,
                                    40.0,
                                ]
                            },
                            "",
                        ));
                    }
                }
            }
            Some(Panel::Shop(npc)) => {
                if self
                    .catalog
                    .shops
                    .get(&npc)
                    .is_some_and(|s| s.currency == 0)
                {
                    b.push((Action::ShopRepair, [33., 289., 62., 20.], "Button110"));
                }
                b.push((Action::Close, [200.0, 289.0, 43.0, 16.0], "Button121"));
                b.push((Action::ShopHelp, [143.0, 289.0, 43.0, 20.0], "Button444"));
                b.push((
                    Action::ShopPrevious,
                    [243.0, 220.0, 16.0, 16.0],
                    "Button203",
                ));
                b.push((Action::ShopNext, [243.0, 255.0, 16.0, 16.0], "Button204"));
                if let Some(shop) = self.catalog.shops.get(&npc) {
                    for (i, id) in shop
                        .items
                        .iter()
                        .skip(self.shop_page * 20)
                        .take(20)
                        .enumerate()
                    {
                        b.push((
                            Action::Offer(*id),
                            [
                                24.0 + (i % 5) as f32 * 43.0,
                                103.0 + (i / 5) as f32 * 43.0,
                                40.0,
                                40.0,
                            ],
                            "",
                        ));
                    }
                }
            }
            Some(Panel::Embed(_)) => b.extend([
                (Action::CraftMainSlot, [30., 123., 65., 65.], ""),
                (Action::CraftGridSlot(0), [112., 117., 38., 38.], ""),
                (Action::CraftGridSlot(1), [112., 171., 38., 38.], ""),
                (Action::CraftPreview, [20., 231., 64., 21.], "Button291"),
                (Action::CraftSubmit, [95., 231., 64., 21.], "Button290"),
                (Action::Help, [28., 252., 62., 17.], "Button4"),
                (Action::Close, [98., 252., 62., 17.], "Button3"),
                (Action::Close, [149., 87., 14., 13.], "Button5"),
            ]),
            Some(Panel::Improve) => {
                b.push((Action::CraftMainSlot, [32.0, 65.0 + 56.0, 64.0, 64.0], ""));
                b.push((Action::CraftMatSlot, [112.0, 65.0 + 66.0, 42.0, 42.0], ""));
                b.push((
                    Action::CraftSubmit,
                    [61.0, 65.0 + 139.0, 62.0, 20.0],
                    "Button260",
                ));
                b.push((Action::Close, [159.0, 65.0 + 22.0, 14.0, 12.0], "Button5"));
                b.push((Action::Help, [25.0, 65.0 + 165.0, 48.0, 15.0], "Button4"));
                b.push((Action::Close, [117.0, 65.0 + 165.0, 48.0, 15.0], "Button3"));
            }
            Some(Panel::Enchant) => {
                b.push((Action::CraftMainSlot, [26.0, 65.0 + 54.0, 74.0, 62.0], ""));
                b.push((Action::CraftMatSlot, [112.0, 65.0 + 66.0, 42.0, 42.0], ""));
                b.push((
                    Action::CraftSubmit,
                    [61.0, 65.0 + 139.0, 62.0, 20.0],
                    "Button542",
                ));
                b.push((Action::Close, [159.0, 65.0 + 22.0, 14.0, 12.0], "Button5"));
                b.push((Action::Help, [25.0, 65.0 + 165.0, 48.0, 15.0], "Button4"));
                b.push((Action::Close, [117.0, 65.0 + 165.0, 48.0, 15.0], "Button3"));
            }
            Some(Panel::CraftItems) => {
                for i in 0..20 {
                    b.push((
                        Action::CraftGridSlot(i),
                        [
                            20.0 + (i % 5) as f32 * 43.0,
                            65.0 + 84.0 + (i / 5) as f32 * 43.0,
                            40.0,
                            40.0,
                        ],
                        "",
                    ));
                }
                b.push((
                    Action::CraftPreview,
                    [52.0, 65.0 + 257.0, 61.0, 19.0],
                    "Button541",
                ));
                b.push((
                    Action::CraftSubmit,
                    [139.0, 65.0 + 258.0, 61.0, 19.0],
                    "Button540",
                ));
                b.push((Action::Close, [230.0, 65.0 + 20.0, 14.0, 13.0], "Button5"));
                b.push((Action::Help, [56.0, 65.0 + 276.0, 56.0, 16.0], "Button4"));
                b.push((Action::Close, [152.0, 65.0 + 276.0, 56.0, 16.0], "Button3"));
            }
            Some(Panel::Compose) => {
                b.push((
                    Action::CraftComposeSlot(0),
                    [31.0, 65.0 + 48.0, 66.0, 64.0],
                    "",
                ));
                b.push((
                    Action::CraftComposeSlot(1),
                    [136.0, 65.0 + 50.0, 38.0, 38.0],
                    "",
                ));
                b.push((
                    Action::CraftComposeSlot(2),
                    [136.0, 65.0 + 96.0, 38.0, 38.0],
                    "",
                ));
                for i in 0..self.compose_gem_slots() {
                    b.push((
                        Action::CraftComposeSlot(3 + i),
                        [44. + 48. * i as f32, 65. + 134., 38., 38.],
                        "",
                    ));
                }
                b.push((
                    Action::CraftSubmit,
                    [67.0, 65.0 + 188.0, 34.0, 17.0],
                    "Button555",
                ));
                b.push((Action::Close, [170.0, 65.0 + 22.0, 14.0, 13.0], "Button5"));
                b.push((Action::Help, [34.0, 65.0 + 212.0, 56.0, 16.0], "Button4"));
                b.push((Action::Close, [108.0, 65.0 + 212.0, 56.0, 16.0], "Button3"));
            }
            Some(Panel::Equipment) => {
                for (slot, key) in [
                    (1, 1672),
                    (2, 1674),
                    (3, 1678),
                    (4, 1677),
                    (5, 1675),
                    (6, 1673),
                    (7, 1679),
                    (8, 1676),
                    (9, 1680),
                ] {
                    let mut r = self.rect(&format!("135-{key}"));
                    r[0] += 40.0;
                    r[1] += 120.0;
                    if let Some(item) = self
                        .status
                        .as_ref()
                        .and_then(|s| s.items.iter().find(|i| i.slot == slot))
                    {
                        b.push((Action::Item(item.identity), r, ""));
                    }
                }
            }
            Some(
                Panel::Friends
                | Panel::Furniture
                | Panel::MentorRewards
                | Panel::Guild
                | Panel::Team
                | Panel::Trade
                | Panel::Contribution
                | Panel::Messages
                | Panel::ItemLock
                | Panel::Booth,
            ) => {}
            None => {}
        }
    }
}
