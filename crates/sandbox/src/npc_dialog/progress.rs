//! Read-only bag counts for exchanges identified in the supplied cq_action rows.
use super::*;
use sandbox_net::packet::ItemInfo;
use std::borrow::Cow;

#[derive(Clone, Copy)]
struct Exchange {
    first: u32,
    last: u32,
    need: usize,
    reward: u32,
}
const fn exchange(first: u32, last: u32, need: usize, reward: u32) -> Exchange {
    Exchange {
        first,
        last,
        need,
        reward,
    }
}

fn offers(npc: u32) -> &'static [Exchange] {
    const CRAFT: &[Exchange] = &[exchange(1072010, 1072059, 5, 721171)];
    const WOOD: &[Exchange] = &[
        exchange(721171, 721171, 10, 721172),
        exchange(721172, 721172, 10, 721173),
    ];
    const STONE: &[Exchange] = &[
        exchange(1072020, 1072029, 12, 721175),
        exchange(721175, 721175, 10, 721176),
    ];
    const DEEDS: &[Exchange] = &[
        exchange(721173, 721173, 5, 721170),
        exchange(721176, 721176, 10, 721174),
    ];
    const QUARTZ: &[Exchange] = &[exchange(721132, 721132, 5, 900006)];
    const WORMS: &[Exchange] = &[exchange(721262, 721262, 5, 721261)];
    const FLYING_HEAD: &[Exchange] = &[
        exchange(722722, 722722, 3, 722721),
        exchange(722726, 722726, 3, 722728),
        exchange(722729, 722729, 3, 722730),
    ];
    const FLOWERS: &[Exchange] = &[
        exchange(722732, 722732, 1, 722740),
        exchange(722736, 722736, 1, 722740),
    ];
    match npc {
        30120 => const { &[exchange(721152, 721152, 1, 721153)] },
        30122 => const { &[exchange(721155, 721155, 1, 721156)] },
        30124 => const { &[exchange(721153, 721153, 1, 721150)] },
        30112 => const { &[exchange(721133, 721133, 1, 410057)] },
        30113 => const { &[exchange(721134, 721134, 1, 721135)] },
        30114 => const { &[exchange(721134, 721134, 1, 721133)] },
        3610 => FLOWERS,
        30111 => QUARTZ,
        421 => WORMS,
        3601 => FLYING_HEAD,
        30157 => DEEDS,
        30158 => CRAFT,
        30159 => WOOD,
        30160 => STONE,
        _ => &[],
    }
}
fn count(items: &[ItemInfo], stage: Exchange) -> usize {
    items
        .iter()
        .filter(|item| item.slot == 0 && (stage.first..=stage.last).contains(&item.kind))
        .count()
}

// Work backwards from one deed until the next single exchange can be
// made. The two routes are alternatives because copper also counts as ore.
fn housing_step(items: &[ItemInfo], upgrade: bool, name: &impl Fn(u32) -> String) -> String {
    let route: &[(u32, usize, &str)] = if upgrade {
        &[
            (30157, 1, "ChiefOfHousing"),
            (30160, 1, "Stonesmith"),
            (30160, 0, "Stonesmith"),
        ]
    } else {
        &[
            (30157, 0, "ChiefOfHousing"),
            (30159, 1, "Carpenter"),
            (30159, 0, "Carpenter"),
            (30158, 0, "MarketCraftsmen"),
        ]
    };
    let goal = offers(30157)[usize::from(upgrade)].reward;
    if items.iter().any(|i| i.slot == 0 && i.kind == goal) {
        return format!("Take {} to Housekeeper in Market.", name(goal));
    }
    for &(npc, index, who) in route {
        let recipe = offers(npc)[index];
        if count(items, recipe) >= recipe.need {
            return format!("Visit {who} for {}.", name(recipe.reward));
        }
    }
    let (ore, label) = if upgrade {
        (offers(30160)[0], "Copper Ore")
    } else {
        (offers(30158)[0], "ore")
    };
    format!(
        "Collect {} more {label} for one exchange.",
        ore.need - count(items, ore)
    )
}

mod requirements;
mod trials;
impl View {
    pub(super) fn display_page(&self) -> Cow<'_, Snapshot> {
        if self.progress.is_empty() {
            return Cow::Borrowed(&self.page);
        }
        let mut page = self.page.clone();
        page.text.push_str(&self.progress);
        Cow::Owned(page)
    }
    pub(crate) fn update_progress(&mut self, ui: &crate::world_ui::View) {
        if self.page.awaiting || !self.page.visible {
            return;
        }
        if matches!(
            self.page.npc,
            400 | 10000 | 10001 | 10022 | 30156 | 300500 | 3600 | 390 | 600055 | 1550
        ) {
            let text = ui
                .status
                .as_ref()
                .map(|s| requirements::describe(self.page.npc, s, |id| ui.catalog.name(id)))
                .unwrap_or_default();
            if text != self.progress {
                self.progress = text;
                self.rebuild();
            }
        } else if (!offers(self.page.npc).is_empty() || trials::supports(self.page.npc))
            && let Some(status) = &ui.status
        {
            self.materials(&status.items, |id| ui.catalog.name(id));
        }
    }
    fn describe(npc: u32, items: &[ItemInfo], name: impl Fn(u32) -> String) -> String {
        let mut progress = trials::describe(npc, items, &name);
        if matches!(npc, 30157..=30159) {
            progress.push_str(&format!(
                "\nHouse permit — {}",
                housing_step(items, false, &name)
            ));
        }
        if matches!(npc, 30157 | 30160) {
            progress.push_str(&format!("\nUpgrade — {}", housing_step(items, true, &name)));
        }
        if npc == 30112 {
            let blades = count(items, exchange(410302, 410302, 1, 0));
            progress.push_str(&format!(
                "\nLevels 15–20: {} {blades}/1 for 32,000 EXP.",
                name(410302)
            ));
        }
        if matches!(npc, 30112..=30114) {
            let carries = |kind| items.iter().any(|i| i.slot == 0 && i.kind == kind);
            if carries(721133) {
                progress.push_str("\nReturn to GeneralChan in Twin City (480, 351).");
            } else if carries(721134) {
                progress.push_str(if carries(721135) {
                    "\nTake both letters to ChiefWu in Phoenix Castle (800, 471)."
                } else {
                    "\nFind Private in Phoenix Castle (259, 272)."
                });
            }
        }
        for stage in offers(npc) {
            let have = count(items, *stage);
            if matches!(npc, 30120 | 30122 | 30124) && have == 0 {
                continue;
            }
            if npc == 30113 || npc == 30114 {
                let other = count(items, exchange(721135, 721135, 1, 721133));
                progress.push_str(&format!(
                    "\nIn bag: {} {have}/1, {} {other}/1",
                    name(721134),
                    name(721135)
                ));
                if npc == 30114 {
                    progress.push_str(&format!("\nBoth for {}", name(stage.reward)));
                }
                continue;
            }
            if npc == 3610 {
                let flower = stage.first;
                progress.push_str(&format!("\n{} {have}/1", name(flower)));
                if have == 0 {
                    let parts = [flower + 1, flower + 2, flower + 3];
                    let [petals, core, stem] =
                        parts.map(|id| count(items, exchange(id, id, 1, flower)));
                    progress.push_str(&format!(
                        " — {} {petals}/6, {} {core}/1, {} {stem}/1",
                        name(parts[0]),
                        name(parts[1]),
                        name(parts[2])
                    ));
                    if petals >= 6 && core >= 1 && stem >= 1 {
                        progress.push_str(&format!(
                            "\nUse {} to make {}.",
                            name(parts[2]),
                            name(flower)
                        ));
                    }
                }
                if flower == 722736 {
                    progress.push_str(&format!("\nBoth flowers for {}", name(stage.reward)));
                }
                continue;
            }
            // Show the relevant refinements without listing unrelated empty stages.
            if npc == 3601 && have == 0 {
                continue;
            }
            let material = match stage.first {
                1072010 => "Ore".to_string(),
                1072020 => "Copper Ore".to_string(),
                id => name(id),
            };
            if npc == 421 {
                let token = count(items, exchange(721263, 721263, 1, 721261));
                progress.push_str(&format!(
                    "\n{material} {have}/5 + {} {token}/1 for {}",
                    name(721263),
                    name(stage.reward)
                ));
                continue;
            }
            progress.push_str(&format!(
                "\n{material} in bag {have}/{} for {}",
                stage.need,
                name(stage.reward)
            ));
        }
        progress
    }
    fn materials(&mut self, items: &[ItemInfo], name: impl Fn(u32) -> String) {
        let progress = Self::describe(self.page.npc, items, name);
        if progress != self.progress {
            self.progress = progress;
            self.rebuild();
        }
    }

    #[cfg(any(test, feature = "dev-checks"))]
    pub(super) fn export_progress(
        &mut self,
        assets: &mut Assets,
        directory: &std::path::Path,
    ) -> Result<()> {
        self.replace(
            assets,
            Snapshot {
                revision: 5,
                npc: 30160,
                visible: true,
                text: "Which certificate do you need?".into(),
                options: vec![
                    (3, "Copper certificate".into()),
                    (4, "Ore certificate".into()),
                ],
                ..Default::default()
            },
        );
        self.materials(&[], |id| {
            if id == 721175 {
                "Copper certificate".into()
            } else {
                "Ore certificate".into()
            }
        });
        if self.page.text.contains("in bag")
            || !self.progress.contains("0/12")
            || self.activate(Hit::Choice(3)) != Some(3)
        {
            return Err("Material display changed the NPC page or answer.".into());
        }
        self.image
            .save(directory.join("synthetic-npc-exchange.png"))?;
        Ok(())
    }
}

#[test]
fn counts_only_eligible_bag_items() {
    let items = [
        (1072019, 0),
        (1072020, 0),
        (1072029, 0),
        (1072030, 0),
        (1072023, 4),
        (721175, 0),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (kind, slot))| ItemInfo {
        identity: i as u32 + 1,
        kind,
        slot,
        color: 3,
        raw: [0; 44],
        mode: 1,
    })
    .collect::<Vec<_>>();
    assert_eq!(count(&items, offers(30160)[0]), 2);
    assert_eq!(count(&items, offers(30160)[1]), 1);
    assert_eq!(count(&items, offers(30158)[0]), 4);
    assert!(offers(30156).is_empty());
    let chief = View::describe(30157, &items, |id| id.to_string());
    assert!(chief.contains("1 more ore"));
    assert!(chief.contains("10 more Copper Ore"));
    let mut route = vec![items[0].clone(); 10];
    for (index, item) in route.iter_mut().enumerate() {
        item.identity = index as u32 + 1;
    }
    for (kind, upgrade, next) in [
        (1072019, false, "MarketCraftsmen"),
        (721171, false, "Carpenter"),
        (721172, false, "Carpenter"),
        (721173, false, "ChiefOfHousing"),
        (721175, true, "Stonesmith"),
        (721176, true, "ChiefOfHousing"),
        (721174, true, "Housekeeper"),
        (721170, false, "Housekeeper"),
    ] {
        for item in &mut route {
            item.kind = kind;
        }
        assert!(housing_step(&route, upgrade, &|id| id.to_string()).contains(next));
    }

    let mut bag = items;
    for i in &mut bag {
        i.kind = 721262;
    }
    bag[0].kind = 721263;
    let describe = |id, items: &[ItemInfo]| View::describe(id, items, |id| id.to_string());
    assert!(describe(421, &bag).contains("721262 4/5 + 721263 1/1 for 721261"));
    bag[1].kind = 722726;
    let text = describe(3601, &bag);
    assert!(text.contains("722726 in bag 1/3 for 722728"));
    assert!(!text.contains("722729"));
    assert!(describe(30111, &bag).contains("721132 in bag 0/5 for 900006"));
    bag[0].kind = 410302;
    assert!(describe(30112, &bag).contains("410302 1/1 for 32,000 EXP"));
    bag[0].slot = 4;
    assert!(describe(30112, &bag).contains("410302 0/1"));
    bag[0].slot = 0;
    bag[0].kind = 721134;
    bag[1].kind = 721135;
    bag[1].slot = 4;
    assert!(describe(30112, &bag).contains("Private"));
    assert!(describe(30113, &bag).contains("721134 1/1, 721135 0/1"));
    bag[1].slot = 0;
    assert!(describe(30113, &bag).contains("ChiefWu"));
    assert!(describe(30114, &bag).contains("721135 1/1\nBoth for 721133"));
    bag[0].kind = 721133;
    assert!(describe(30114, &bag).contains("GeneralChan"));
    assert!(describe(30112, &bag).contains("721133 in bag 1/1 for 410057"));
    for (npc, material, reward) in [
        (30120, 721152, 721153),
        (30122, 721155, 721156),
        (30124, 721153, 721150),
    ] {
        bag[0].kind = material;
        assert!(describe(npc, &bag).contains(&format!("{material} in bag 1/1 for {reward}")));
        bag[0].slot = 1;
        assert!(describe(npc, &bag).is_empty());
        bag[0].slot = 0;
    }
}
#[test]
fn flower_recipe_tracks_parts_and_replaces_them_after_the_server_grants_a_flower() {
    let mut items: Vec<_> = [
        722733, 722733, 722733, 722733, 722733, 722733, 722734, 722735, 722736,
    ]
    .into_iter()
    .enumerate()
    .map(|(id, kind)| ItemInfo {
        identity: id as u32 + 1,
        kind,
        slot: 0,
        mode: 1,
        color: 3,
        raw: [0; 44],
    })
    .collect();
    let show = |items: &[ItemInfo]| View::describe(3610, items, |id| id.to_string());
    assert!(show(&items).contains("Use 722735 to make 722732"));
    assert!(!show(&items).contains("722737"));
    items[0].slot = 4;
    assert!(!show(&items).contains("Use "));
    items[1].kind = 722732;
    let text = show(&items);
    assert!(!text.contains("722733"));
    assert!(text.contains("Both flowers for 722740"));
}
