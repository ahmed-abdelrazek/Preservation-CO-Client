use super::*;
#[test]
fn double_clicking_equipped_item_cancels_latched_drag_and_unequips() {
    let mut b = [0_u8; 44];
    b[0] = 44;
    b[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    b[4..8].copy_from_slice(&77_u32.to_le_bytes());
    b[8..12].copy_from_slice(&410_339_u32.to_le_bytes());
    b[12] = 1;
    b[16] = 1;
    b[18] = 4; // Right-hand equipped
    let equipped = sandbox_net::packet::ItemInfo::decode(&b).unwrap();
    let mut bag_raw = b;
    bag_raw[4..8].copy_from_slice(&78_u32.to_le_bytes());
    bag_raw[18] = 0; // Bag item
    let bag_item = sandbox_net::packet::ItemInfo::decode(&bag_raw).unwrap();

    let now = std::time::Instant::now();
    // Same equipped item clicked twice within 400 ms -> triggers unequip target.
    assert_eq!(
        super::input::double_click_equipped_target(
            &DragSource::Owned(equipped.clone()),
            Some(Action::Item(77)),
            Some((77, now)),
            now + std::time::Duration::from_millis(120),
        ),
        Some(77)
    );
    // Slow second click (>= 400 ms) or bag item does not trigger equipped unequip.
    assert_eq!(
        super::input::double_click_equipped_target(
            &DragSource::Owned(equipped),
            Some(Action::Item(77)),
            Some((77, now)),
            now + std::time::Duration::from_millis(500),
        ),
        None
    );
    assert_eq!(
        super::input::double_click_equipped_target(
            &DragSource::Owned(bag_item),
            Some(Action::Item(78)),
            Some((78, now)),
            now + std::time::Duration::from_millis(100),
        ),
        None
    );
}
#[test]
fn revive_buttons_keep_normal_cursor() {
    assert!(super::keeps_normal_cursor(Action::Revive));
    assert!(super::keeps_normal_cursor(Action::ReviveHere));
}

fn service_snapshot(health: u16) -> sandbox_net::state::Snapshot {
    let mut state = sandbox_net::state::State::default();
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1_000_001,
            name: "Hero".into(),
            mate: String::new(),
            lookface: 1003,
            hair: 0,
            health,
            level: 1,
            profession: 10,
            raw: vec![0; 71],
        })
        .unwrap();
    state.snapshot().unwrap()
}

#[test]
fn mall_cancel_discards_quantity_and_confirmation_without_buying() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("data.wdf").is_file() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut view = View::load(
        &mut assets,
        std::env::temp_dir().join("test-mall-cancel.json"),
    )
    .unwrap();
    let mut hero = service_snapshot(700);
    hero.attributes.insert(30, 50);
    view.update(hero);
    let viewport = [1366., 768.];
    view.set_viewport(viewport);
    assert!(view.shop(2888, &mut assets));
    let point = |view: &View, action| {
        let (_, rect, _) = view
            .buttons()
            .into_iter()
            .find(|(a, _, _)| *a == action)
            .unwrap();
        let [x, y, w, h] = placed_rect(view.panel, view.inventory, view.width, action, rect);
        [x + w * 0.5, y + h * 0.5]
    };
    let click = |view: &mut View, action| {
        let cursor = point(view, action);
        view.pointer(cursor, viewport);
        view.press(cursor, viewport);
        view.release_at(false)
    };
    for confirm in [false, true] {
        let offer = point(&view, Action::Offer(1088001));
        assert!(matches!(view.right_click(offer, viewport), Command::None));
        assert_eq!(view.purchase.as_ref().unwrap().amount(), Some(1));
        assert!(matches!(
            click(&mut view, Action::PurchaseMore(2)),
            Command::None
        ));
        if confirm {
            assert!(matches!(
                click(&mut view, Action::PurchaseConfirm),
                Command::None
            ));
        }
        let purchase = view.purchase.as_ref().unwrap();
        assert_eq!(purchase.amount(), Some(2));
        assert_eq!(purchase.confirm, confirm);
        assert!(matches!(
            click(&mut view, Action::PurchaseCancel),
            Command::None
        ));
        assert!(view.purchase.is_none());
    }
}

#[test]
fn transformed_skills_wait_for_the_server_and_restore_uses_native_art() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(
        &mut assets,
        std::env::temp_dir().join("test-restore-form.json"),
    )
    .unwrap();
    let mut hero = service_snapshot(100);
    hero.attributes.insert(0, 100);
    hero.skills.push(sandbox_net::combat::Skill {
        identity: 1000,
        level: 0,
        experience: 0,
        raw: [0; 12],
    });
    assert!(view.skill_selectable_for(&hero, 1000));
    let viewport = [1366., 768.];
    view.set_viewport(viewport);
    hero.character.lookface = 2_070_001_003;
    let now = std::time::Instant::now();
    view.update(hero.clone());
    assert!(!view.skill_selectable_for(&hero, 1000));
    hero.skills.push(sandbox_net::combat::Skill {
        identity: 1350,
        level: 0,
        experience: 0,
        raw: [0; 12],
    });
    assert!(view.skill_selectable_for(&hero, 1350));
    assert!(view.form_countdown().is_none());
    let forms: Vec<_> = view
        .magic
        .records
        .values()
        .filter(|d| d.sort() == 19)
        .map(|d| (d.identity as u16, d.level as u16, d.number(60)))
        .collect();
    for expected in [
        (1270, 0, 35),
        (1270, 7, 70),
        (1280, 0, 30),
        (1350, 4, 80),
        (1360, 0, 60),
    ] {
        assert!(forms.contains(&expected));
    }
    for (id, level, seconds) in forms {
        hero.form_cast = Some((id, level, now));
        view.update(hero.clone());
        assert_eq!(
            view.form_countdown().map(|(_, d)| d.as_secs()),
            (1..=65535).contains(&seconds).then_some(u64::from(seconds))
        );
    }
    hero.form_cast = Some((1270, 0, now));
    view.update(hero.clone());
    assert!(view.tray_buttons().is_empty());
    hero.form_cast = Some((1270, 0, now - std::time::Duration::from_secs(30)));
    view.update(hero.clone());
    assert!(!view.skill_enabled(1000));
    assert!(view.art["@skill/restore"][0].pixels().any(|p| p[3] > 0));
    view.press([1341., 620.], viewport);
    assert!(matches!(
        view.release_at(false),
        Command::RestoreAppearance(207)
    ));
    hero.character.lookface = 1003;
    view.update(hero.clone());
    assert!(view.form_countdown().is_none());
    assert!(view.skill_selectable_for(&hero, 1000));
    assert!(view.tray_buttons().is_empty());
}

#[test]
fn revive_here_press_survives_status_refresh_but_not_pointer_cancellation() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(
        &mut assets,
        std::env::temp_dir().join("test-revive-pointer.json"),
    )
    .unwrap();
    let mut ghost = service_snapshot(0);
    ghost.attributes.insert(26, 0x420);
    ghost.attributes.insert(18, 60);
    ghost.revive_started = Some(std::time::Instant::now() - std::time::Duration::from_secs(21));
    let viewport = [1366., 768.];
    let here = [1341., 620.];
    view.set_viewport(viewport);
    view.update(ghost.clone());
    assert!(view.contains(here, viewport));
    view.press(here, viewport);
    ghost.revision += 1;
    ghost.attributes.insert(18, 59);
    view.update(ghost);
    assert!(matches!(
        view.release_at(false),
        Command::Revive { here: true }
    ));
    view.press(here, viewport);
    view.cancel_pointer();
    assert!(matches!(view.release_at(false), Command::None));
    view.press(here, viewport);
    view.pointer([1291., 620.], viewport);
    assert!(matches!(view.release_at(false), Command::None));
}

#[test]
fn shop_repair_keeps_hammer_cursor_active_everywhere_until_cancelled() {
    assert!(View::repair_cursor_active(true, Some(Panel::Shop(2))));
    assert!(!View::repair_cursor_active(false, Some(Panel::Shop(2))));
    assert!(!View::repair_cursor_active(true, None));

    let Some(mut assets) = Assets::test_installation() else {
        return;
    };
    if let Ok(mut view) = View::load(
        &mut assets,
        std::env::temp_dir().join("test-repair-prefs.json"),
    ) {
        let shop = view
            .catalog
            .shops
            .iter()
            .find_map(|(&id, shop)| (shop.currency == 0).then_some(id))
            .expect("silver shop in the original catalog");
        assert!(view.shop(shop, &mut assets));
        assert!(!view.repair_cursor());
        view.repair = true;
        view.hover = None;
        assert!(view.repair_cursor());
        view.hover = Some(Action::ShopHelp);
        assert!(view.repair_cursor());
        let _ = view.right_click([0.0, 0.0], [1024.0, 768.0]);
        assert!(!view.repair_cursor());
    }
}

#[test]
fn crafting_fuse_score_and_panels_match_native_assets() {
    let Some(mut assets) = Assets::test_installation() else {
        return;
    };
    let fuse_bytes = assets.read("ini/fuse.ini").unwrap();
    let fuse_table = super::crafting::parse_fuse_ini(&fuse_bytes);
    assert_eq!(super::crafting::fuse_score(1_088_000, &fuse_table), 2000);
    assert_eq!(super::crafting::fuse_score(1_088_001, &fuse_table), 300);
    assert!(super::crafting::fuse_score(111_045, &fuse_table) > 0);

    let control_ani = SectionCatalog::parse(&assets.read("ani/Control.Ani").unwrap());
    for key in [
        "Dialog26",
        "Dialog55",
        "Dialog54",
        "Dialog51",
        "Image510",
        "Image511",
        "Button260",
        "Button540",
        "Button541",
        "Button542",
        "Button555",
    ] {
        assert!(
            control_ani.section(key).is_some(),
            "Control.Ani missing {key}"
        );
    }

    let mut craft_ui = super::crafting::CraftUiState {
        fuse_table,
        ..Default::default()
    };
    let mut raw = [0u8; 44];
    raw[12..14].copy_from_slice(&100_u16.to_le_bytes());
    raw[14..16].copy_from_slice(&100_u16.to_le_bytes());
    let db = sandbox_net::packet::ItemInfo {
        identity: 501,
        kind: 1_088_000,
        slot: 0,
        mode: 1,
        color: 3,
        raw,
    };
    assert_eq!(
        craft_ui.right_click_assign(Panel::CraftItems, &db, &[]),
        Ok(true)
    );
    assert_eq!(craft_ui.fuse_items, vec![501]);
    assert!((craft_ui.fuse_probability(std::slice::from_ref(&db)) - 20.0).abs() < 1e-3);
    let mut other = db.clone();
    other.identity = 502;
    for offset in [28, 36] {
        craft_ui.fuse_items.push(502);
        craft_ui.fuse_preview = true;
        craft_ui.prune(&[db.clone(), other.clone()]);
        assert!(craft_ui.fuse_preview);
        other.raw[offset] = 1;
        craft_ui.prune(&[db.clone(), other.clone()]);
        assert_eq!(craft_ui.fuse_items, [501]);
        assert!(!craft_ui.fuse_preview);
        other.raw[offset] = 0;
    }
    craft_ui.prune(&[]);
    assert!(craft_ui.fuse_items.is_empty());

    if let Ok(mut view) = View::load(
        &mut assets,
        std::env::temp_dir().join("test-craft-prefs.json"),
    ) {
        view.open_improve();
        assert_eq!(view.panel, Some(Panel::Improve));
        assert!(view.inventory);

        view.open_enchant();
        assert_eq!(view.panel, Some(Panel::Enchant));

        view.open_craft_items(35016);
        assert_eq!(view.panel, Some(Panel::CraftItems));
        assert_eq!(view.craft_ui.fuse_npc, 35016);
    }
}

#[test]
fn improve_warns_and_blocks_equipment_needing_repair() {
    let make_gear = |id: u32, cur: u16, max: u16| {
        let mut raw = [0u8; 44];
        raw[12..14].copy_from_slice(&cur.to_le_bytes());
        raw[14..16].copy_from_slice(&max.to_le_bytes());
        sandbox_net::packet::ItemInfo {
            identity: id,
            kind: 111_045,
            slot: 0,
            mode: 1,
            color: 3,
            raw,
        }
    };
    let damaged_950 = make_gear(1, 950, 1000);
    let damaged_999 = make_gear(2, 999, 1000);
    let full = make_gear(3, 1000, 1000);
    let zero = make_gear(4, 0, 0);
    assert!(super::crafting::needs_repair(&damaged_950));
    assert!(super::crafting::needs_repair(&damaged_999));
    assert!(!super::crafting::needs_repair(&full));
    assert!(!super::crafting::needs_repair(&zero));

    let mut craft_ui = super::crafting::CraftUiState::default();
    assert_eq!(
        craft_ui.right_click_assign(Panel::Improve, &damaged_999, &[]),
        Err(super::crafting::IMPROVE_REPAIR_NOTICE)
    );
    assert_eq!(craft_ui.improve_main, None);
    assert_eq!(
        craft_ui.assign_drop(Panel::Improve, Action::CraftMainSlot, &damaged_950, &[]),
        Err(super::crafting::IMPROVE_REPAIR_NOTICE)
    );
    assert_eq!(craft_ui.improve_main, None);
    assert_eq!(
        craft_ui.right_click_assign(Panel::Improve, &full, &[]),
        Ok(true)
    );
    assert_eq!(craft_ui.improve_main, Some(3));
}

#[test]
fn compose_extra_gem_slots_only_unlock_above_plus_four() {
    let make_item = |identity: u32, kind: u32, plus: u8| {
        let mut raw = [0u8; 44];
        raw[28] = plus;
        sandbox_net::packet::ItemInfo {
            identity,
            kind,
            slot: 0,
            mode: 1,
            color: 3,
            raw,
        }
    };
    let armor_p4 = make_item(1, 130_005, 4);
    let armor_p5 = make_item(2, 130_005, 5);
    let weak = make_item(9, 730_001, 1);
    let stone1 = make_item(10, 730_005, 5);
    let stone2 = make_item(11, 730_005, 5);
    let stone3 = make_item(12, 730_005, 5);
    let gem1 = make_item(20, 700_001, 0);
    let gem2 = make_item(21, 700_011, 0);
    let owned_p4 = vec![
        armor_p4.clone(),
        weak.clone(),
        stone1.clone(),
        stone2.clone(),
        stone3.clone(),
        gem1.clone(),
        gem2.clone(),
    ];

    let mut craft_ui = super::crafting::CraftUiState::default();
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &armor_p4, &owned_p4),
        Ok(true)
    );
    assert!(
        craft_ui
            .right_click_assign(Panel::Compose, &weak, &owned_p4)
            .is_err()
    );
    assert!(
        craft_ui
            .assign_drop(
                Panel::Compose,
                Action::CraftComposeSlot(1),
                &weak,
                &owned_p4
            )
            .is_err()
    );
    assert_eq!(craft_ui.compose_slots[1], None);
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &stone1, &owned_p4),
        Ok(true)
    );
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &stone2, &owned_p4),
        Ok(true)
    );
    // +4 item only has 2 minor slots; 3rd stone must not spill into slot 3.
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &stone3, &owned_p4),
        Ok(false)
    );
    assert_eq!(craft_ui.compose_slots[3], None);
    assert_eq!(craft_ui.compose_slots[4], None);
    // Gems and stones cannot be dropped into extra slots while main is +4.
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(3),
            &stone3,
            &owned_p4
        ),
        Ok(false)
    );
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(3),
            &gem1,
            &owned_p4
        ),
        Ok(false)
    );

    // +5 armor takes one gem. A +5 weapon takes two.
    let weapon = make_item(3, 420239, 5);
    let owned_p5 = vec![
        weapon.clone(),
        armor_p5.clone(),
        stone1.clone(),
        stone2.clone(),
        stone3.clone(),
        gem1.clone(),
        gem2.clone(),
    ];
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(0),
            &armor_p5,
            &owned_p5
        ),
        Ok(true)
    );
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &stone3, &owned_p5),
        Ok(false)
    );
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &gem1, &owned_p5),
        Ok(true)
    );
    assert_eq!(craft_ui.compose_gems(&owned_p5), 1);
    assert_eq!(
        craft_ui.right_click_assign(Panel::Compose, &gem2, &owned_p5),
        Ok(false)
    );
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(4),
            &gem2,
            &owned_p5
        ),
        Ok(false)
    );
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(0),
            &weapon,
            &owned_p5
        ),
        Ok(true)
    );
    assert_eq!(craft_ui.compose_gems(&owned_p5), 2);
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(4),
            &gem2,
            &owned_p5
        ),
        Ok(true)
    );
    assert_eq!(craft_ui.compose_slots[3], Some(20));
    assert_eq!(craft_ui.compose_slots[4], Some(21));
    let mut changed = owned_p5.clone();
    changed.iter_mut().find(|i| i.identity == 21).unwrap().raw[38] = 3;
    craft_ui.prune(&changed);
    assert_eq!(&craft_ui.compose_slots[3..], &[Some(20), None]);

    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(0),
            &armor_p5,
            &owned_p5
        ),
        Ok(true)
    );
    assert_eq!(&craft_ui.compose_slots[3..], &[Some(20), None]);
    // Replacing slot 0 with a +4 item clears gem slots 3 & 4.
    assert_eq!(
        craft_ui.assign_drop(
            Panel::Compose,
            Action::CraftComposeSlot(0),
            &armor_p4,
            &owned_p4
        ),
        Ok(true)
    );
    assert_eq!(craft_ui.compose_slots[3], None);
    assert_eq!(craft_ui.compose_slots[4], None);
}

#[test]
fn pk_mode_popup_and_action_panel_match_native_controls() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let Ok(mut view) = View::load(
        &mut assets,
        std::env::temp_dir().join("test-pk-action-prefs.json"),
    ) else {
        return;
    };
    assert_eq!(view.pk_mode(), 3);
    assert_eq!(view.pk_mode_art(), "Button412");

    view.set_inspect_mode(true);
    let revision = view.revision;
    assert!(view.cancel_inspect());
    assert!(!view.inspect_mode);
    assert_ne!(view.revision, revision);
    assert!(!view.cancel_inspect());

    let viewport = [1024., 768.];
    let (action, rect, _) = view
        .buttons()
        .into_iter()
        .find(|(a, _, _)| *a == Action::SkillTray)
        .unwrap();
    let [x, y, w, h] = placed_rect(view.panel, view.inventory, view.width, action, rect);
    let slot = [x + w * 0.5, y + h * 0.5];
    view.selected_skill = Some(1000);
    view.press(slot, viewport);
    view.pointer([slot[0] + 2., slot[1]], viewport);
    view.release_at(false);
    assert!(view.skills_open);
    assert_eq!(view.selected_skill, Some(1000));
    view.skills_open = false;
    for floor in [false, true] {
        view.press(slot, viewport);
        view.pointer([500., 300.], viewport);
        assert!(view.dragging_footer_skill());
        assert!(view.pointer_captured());
        assert!(matches!(view.release_at(floor), Command::None));
        assert_eq!(view.selected_skill, (!floor).then_some(1000));
        assert!(!view.pointer_captured());
        assert!(!view.skills_open);
    }

    // Action panel must not contain a floating Vend/BoothOpen button.
    view.actions_open = true;
    assert!(
        !view
            .buttons()
            .iter()
            .any(|(action, _, _)| *action == Action::BoothOpen)
    );
    view.actions_open = false;

    // Clicking the PK footer button opens Dialog 191 with all 4 modes.
    let toggle_rect = view
        .buttons()
        .iter()
        .find(|(a, _, _)| *a == Action::PkModeToggle)
        .map(|(_, r, _)| *r)
        .expect("PkModeToggle footer button");
    let center = |r: [f32; 4]| [r[0] + r[2] * 0.5, r[1] + r[3] * 0.5];
    view.pointer(center(toggle_rect), [1024.0, 768.0]);
    view.press(center(toggle_rect), [1024.0, 768.0]);
    assert!(matches!(view.release(), Command::None));
    assert!(view.pk_menu_open);

    let peace_rect = view
        .buttons()
        .iter()
        .find(|(a, _, _)| *a == Action::SetPkMode(1))
        .map(|(_, r, _)| *r)
        .expect("Peace mode choice");
    assert!(view.contains(center(peace_rect), [1024.0, 768.0]));
    view.pointer(center(peace_rect), [1024.0, 768.0]);
    assert!(view.hand_cursor());
    view.press(center(peace_rect), [1024.0, 768.0]);
    assert!(matches!(view.release(), Command::SetPkMode(1)));
    assert!(!view.pk_menu_open);
}

#[test]
fn sound_cues_follow_the_pressed_button_and_a_refused_potion() {
    use crate::audio::Ui;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("data.wdf").is_file() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let mut view = View::load(&mut assets, std::env::temp_dir().join("test-cues.json")).unwrap();
    view.pressed = Some(Action::Allocate(0));
    assert_eq!(view.release_cue(), Ui::AddPoint);
    view.pressed = Some(Action::ShopNext);
    assert_eq!(view.release_cue(), Ui::Click, "not in the shop");
    view.panel = Some(Panel::Shop(2888));
    assert_eq!(view.release_cue(), Ui::ChangePage);

    let mut raw = [0; 44];
    raw[0] = 44;
    raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&9_u32.to_le_bytes());
    raw[8..12].copy_from_slice(&1_000_000_u32.to_le_bytes());
    raw[16] = 1;
    let mut hero = service_snapshot(0);
    hero.items
        .push(sandbox_net::packet::ItemInfo::decode(&raw).unwrap());
    hero.attributes
        .extend([(0, 100), (1, 100), (2, 10), (3, 10)]);
    view.update(hero);
    assert!(matches!(
        view.item_command(9, None),
        Command::Notice(ref msg) if msg == "Your HP is full."
    ));
    assert!(view.take_refusal());
    assert!(!view.take_refusal(), "one refusal, one sound");
}
