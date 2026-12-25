use super::*;
#[test]
fn path_finding_menu_cascades_on_hover_and_routes_direct_and_sub_targets() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let controls = SectionCatalog::parse(&assets.read("ani/Control.Ani").expect("Control.Ani"));
    for name in [
        "path_auto",
        "path_title",
        "path_menutitle",
        "path_bottom",
        "path_target",
    ] {
        let section = controls
            .section(name)
            .unwrap_or_else(|| panic!("missing {name}"));
        let count: usize = section
            .first("FrameAmount")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        assert!(count > 0, "{name} should have frames");
        for i in 0..count {
            let path = section
                .first(&format!("Frame{i}"))
                .unwrap_or_else(|| panic!("{name} Frame{i}"));
            assets
                .image(path)
                .unwrap_or_else(|e| panic!("failed to load {name} Frame{i}: {e}"));
        }
    }

    let catalog = sandbox_data::map_destination::Catalog::parse(
        &assets
            .read("ini/MapDestination.dat")
            .expect("MapDestination.dat"),
    )
    .expect("MapDestination catalog");
    let categories = catalog.categories_for_map(1002);
    assert!(!categories.is_empty());
    let first_kids = catalog.children(categories[0].id);
    assert!(!first_kids.is_empty());
    assert!(!first_kids[0].mark.is_empty());
    assert!(
        categories
            .iter()
            .any(|c| catalog.children(c.id).is_empty() && c.position.is_some()),
        "Twin City should have direct-destination categories"
    );

    let main = [
        1024.0 - 174.0,
        166.0,
        170.0,
        32.0 + categories.len() as f32 * 32.0 + 17.0,
    ];
    let sub = path_sub_menu_rect_for(main, 0, first_kids.len(), 768);
    assert!(sub[0] < main[0]);
    assert!(sub[1] + sub[3] <= 768.0 - 92.0);
    let sub_clamped = path_sub_menu_rect_for(main, 8, 8, 600);
    assert!(sub_clamped[1] + sub_clamped[3] <= 600.0 - 92.0);

    let tip_origin = path_tooltip_origin([120, 40], [sub[0], sub[1] + 17.0, 170.0, 32.0], 768);
    assert!(tip_origin[0] < sub[0] as u32);
}

#[test]
fn warehouse_includes_native_bottom_help_and_close_buttons() {
    let buttons = warehouse_base_buttons();
    assert!(
        buttons.iter().any(|(a, r, art)| *a == Action::WithdrawMoney
            && *r == [46.0, 119.0, 58.0, 20.0]
            && *art == "Button181"),
        "Warehouse must expose Withdraw on the left [161-1619]"
    );
    assert!(
        buttons.iter().any(|(a, r, art)| *a == Action::DepositMoney
            && *r == [150.0, 119.0, 58.0, 20.0]
            && *art == "Button180"),
        "Warehouse must expose Deposit on the right [161-1621]"
    );
    assert!(
        buttons.iter().any(|(a, r, art)| *a == Action::Help
            && *r == [44.0, 413.0, 46.0, 24.0]
            && *art == "Button4"),
        "Warehouse must expose bottom Help button [161-1667]"
    );
    assert!(
        buttons.iter().any(|(a, r, art)| *a == Action::Close
            && *r == [156.0, 413.0, 62.0, 20.0]
            && *art == "Button3"),
        "Warehouse must expose bottom Close button [161-1624]"
    );
    assert_eq!(View::panel_topic(Some(Panel::Warehouse(8))), 17);
}

#[test]
fn exp_bar_toggles_green_inline_readout_on_click_without_hover_tooltip() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view =
        View::load(&mut assets, std::env::temp_dir().join("exp_click_test.ini")).unwrap();
    let mut state = sandbox_net::state::State::default();
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Test".into(),
            mate: "None".into(),
            lookface: 1003,
            hair: 0,
            health: 100,
            level: 10,
            profession: 15,
            raw: vec![0; 71],
        })
        .unwrap();
    let mut b = vec![0_u8; 24];
    b[..2].copy_from_slice(&24_u16.to_le_bytes());
    b[2..4].copy_from_slice(&1017_u16.to_le_bytes());
    b[4..8].copy_from_slice(&1_u32.to_le_bytes());
    b[8..12].copy_from_slice(&1_u32.to_le_bytes());
    b[12..16].copy_from_slice(&5_u32.to_le_bytes());
    b[16..24].copy_from_slice(&4200_u64.to_le_bytes());
    state.receive(&b).unwrap();
    view.update(state.snapshot().unwrap());

    assert!(!view.tooltip_allowed(Action::Experience));
    assert!(!view.exp_visible);
    view.press([150.0, 728.0], [1024.0, 768.0]);
    view.release();
    assert!(view.exp_visible);

    let character = Character::load(&mut assets, 1).unwrap();
    let (img, _) = view.render(&character);
    let has_green = (275..360).any(|x| {
        (675..695).any(|y| {
            let p = img.get_pixel(x, y).0;
            p[1] > 200 && p[0] < 40 && p[2] < 100
        })
    });
    assert!(
        has_green,
        "Expected bright green #01F546 EXP readout above footer"
    );

    view.press([150.0, 728.0], [1024.0, 768.0]);
    view.release();
    assert!(!view.exp_visible);
}

#[test]
fn skill_text_formats_exp_percentage_and_updates_revision_on_flush_exp() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let magic = sandbox_data::magic::Catalog::parse(
        &assets.read("ini/MagicType.dat").expect("MagicType.dat"),
    )
    .expect("MagicType catalog");
    let need_exp = magic
        .records
        .get(&(1045, 2))
        .expect("FastBlade lvl 2")
        .number(80);
    assert_eq!(need_exp, 741_000);

    let mut skill_pkt = [0_u8; 12];
    skill_pkt[..2].copy_from_slice(&12_u16.to_le_bytes());
    skill_pkt[2..4].copy_from_slice(&1103_u16.to_le_bytes());
    skill_pkt[4..8].copy_from_slice(&0_u32.to_le_bytes());
    skill_pkt[8..10].copy_from_slice(&1045_u16.to_le_bytes());
    skill_pkt[10..12].copy_from_slice(&2_u16.to_le_bytes());

    let mut state = sandbox_net::state::State::default();
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Test".into(),
            mate: "None".into(),
            lookface: 1003,
            hair: 0,
            health: 100,
            level: 130,
            profession: 15,
            raw: vec![0; 71],
        })
        .unwrap();
    state
        .skill(sandbox_net::combat::Skill::decode(&skill_pkt).unwrap())
        .unwrap();
    let snap1 = state.snapshot().expect("snapshot after skill");
    assert_eq!(
        format_skill_exp_line(snap1.skills[0].experience, need_exp),
        "EXP: 0.000%"
    );

    let mut flush_pkt = [0_u8; 12];
    flush_pkt[..2].copy_from_slice(&12_u16.to_le_bytes());
    flush_pkt[2..4].copy_from_slice(&1104_u16.to_le_bytes());
    // FastBlade level 2 need_exp = 741_000 -> 370_500 = 50.000%
    flush_pkt[4..8].copy_from_slice(&370_500_u32.to_le_bytes());
    flush_pkt[8..10].copy_from_slice(&1045_u16.to_le_bytes());
    flush_pkt[10] = 1;
    state.flush_exp(sandbox_net::combat::FlushExp::decode(&flush_pkt).unwrap());
    let snap2 = state.snapshot().expect("snapshot after flush_exp");
    assert!(snap2.revision > snap1.revision);
    assert_eq!(snap2.skills[0].experience, 370_500);
    assert_eq!(
        format_skill_exp_line(snap2.skills[0].experience, need_exp),
        "EXP: 50.000%"
    );
}

#[test]
fn level_exp_updates_from_1017_and_matches_levexp_dat() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let table =
        sandbox_data::experience::Table::parse(&assets.read("ini/LevExp.dat").expect("LevExp.dat"))
            .expect("LevExp table");
    assert_eq!(table.maximum(10), Some(8400));
    assert_eq!(table.maximum(11), Some(12000));
    assert_eq!(table.maximum(137), Some(0));

    let mut state = sandbox_net::state::State::default();
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Test".into(),
            mate: "None".into(),
            lookface: 1003,
            hair: 0,
            health: 100,
            level: 10,
            profession: 15,
            raw: vec![0; 71],
        })
        .unwrap();

    let encode_1017 = |entries: &[(u32, u64)]| -> Vec<u8> {
        let mut b = vec![0_u8; 12];
        b[2..4].copy_from_slice(&1017_u16.to_le_bytes());
        b[4..8].copy_from_slice(&1_u32.to_le_bytes());
        b[8..12].copy_from_slice(&(entries.len() as u32).to_le_bytes());
        for (k, v) in entries {
            b.extend_from_slice(&k.to_le_bytes());
            b.extend_from_slice(&v.to_le_bytes());
        }
        let len = b.len() as u16;
        b[..2].copy_from_slice(&len.to_le_bytes());
        b
    };

    state.receive(&encode_1017(&[(5, 4200)])).unwrap();
    let snap1 = state.snapshot().unwrap();
    assert_eq!(
        format_level_exp_tooltip(
            *snap1.attributes.get(&5).unwrap(),
            table.maximum(snap1.character.level).unwrap()
        ),
        "EXP: 50.000% (4200 / 8400)"
    );

    state.receive(&encode_1017(&[(13, 11), (5, 0)])).unwrap();
    assert!(state.take_level_up());
    let snap2 = state.snapshot().unwrap();
    assert_eq!(snap2.character.level, 11);
    assert_eq!(
        format_level_exp_tooltip(
            *snap2.attributes.get(&5).unwrap(),
            table.maximum(snap2.character.level).unwrap()
        ),
        "EXP: 0.000% (0 / 12000)"
    );
    assert_eq!(
        format_level_exp_tooltip(0, table.maximum(137).unwrap()),
        "EXP: 0 (maximum level)"
    );
}

#[test]
fn proficiency_hints_follow_level_boundaries_and_fit_the_panel() {
    let font = crate::labels::italic_font().unwrap();
    for (level, hero, expected) in [
        (0, 1, "Weapon proficiency can be increased."),
        (11, 109, "You can increase it after level 100."),
        (11, 110, "Weapon proficiency can be increased."),
        (12, 119, "Attack +0%"),
        (12, 120, "Weapon proficiency can be increased."),
        (20, 130, "Attack +8%"),
    ] {
        let hint = proficiency_hint(level, hero);
        assert_eq!(hint, expected);
        let size = proficiency_hint_size(&font, &hint);
        assert!((9.0..=12.0).contains(&size));
        let mut row = RgbaImage::new(256, 18);
        crate::labels::write_sized(&mut row, &font, &hint, [0., 0.], size, [255; 3]);
        assert!(row.pixels().any(|p| p[3] != 0));
        assert!(row.enumerate_pixels().all(|(x, _, p)| x < 174 || p[3] == 0));
    }
}

#[test]
fn weapon_proficiency_exp_formats_from_1025_and_1104() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let mut assets = crate::assets::Assets::open(&root).expect("5065 assets");
    let proficiency_exp: std::collections::HashMap<u16, u32> = String::from_utf8_lossy(
        &assets
            .read("ini/WeaponSkillLevelExp.ini")
            .expect("WeaponSkillLevelExp.ini"),
    )
    .lines()
    .filter_map(|l| {
        let (a, b) = l.split_once(',')?;
        Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
    })
    .collect();
    assert_eq!(proficiency_exp.get(&2).copied(), Some(1200));
    assert_eq!(proficiency_exp.get(&4).copied(), Some(250_000));
    assert_eq!(proficiency_exp.get(&21).copied(), None);

    let mut prof_pkt = [0_u8; 16];
    prof_pkt[..2].copy_from_slice(&16_u16.to_le_bytes());
    prof_pkt[2..4].copy_from_slice(&1025_u16.to_le_bytes());
    prof_pkt[4..8].copy_from_slice(&410_u32.to_le_bytes());
    prof_pkt[8..12].copy_from_slice(&3_u32.to_le_bytes());
    prof_pkt[12..16].copy_from_slice(&0_u32.to_le_bytes());

    let mut state = sandbox_net::state::State::default();
    state
        .initialize(sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Test".into(),
            mate: "None".into(),
            lookface: 1003,
            hair: 0,
            health: 100,
            level: 10,
            profession: 15,
            raw: vec![0; 71],
        })
        .unwrap();
    state
        .proficiency(sandbox_net::combat::Proficiency::decode(&prof_pkt).unwrap())
        .unwrap();
    let snap1 = state.snapshot().unwrap();
    assert_eq!(
        format_proficiency_exp_line(
            snap1.proficiencies[0].experience,
            proficiency_exp.get(&4).copied()
        ),
        "EXP: 0.000%"
    );

    let mut flush_pkt = [0_u8; 12];
    flush_pkt[..2].copy_from_slice(&12_u16.to_le_bytes());
    flush_pkt[2..4].copy_from_slice(&1104_u16.to_le_bytes());
    flush_pkt[4..8].copy_from_slice(&125_000_u32.to_le_bytes());
    flush_pkt[8..10].copy_from_slice(&410_u16.to_le_bytes());
    flush_pkt[10] = 0;
    state.flush_exp(sandbox_net::combat::FlushExp::decode(&flush_pkt).unwrap());
    let snap2 = state.snapshot().unwrap();
    assert!(snap2.revision > snap1.revision);
    assert_eq!(
        format_proficiency_exp_line(
            snap2.proficiencies[0].experience,
            proficiency_exp.get(&4).copied()
        ),
        "EXP: 50.000%"
    );
    assert_eq!(
        format_proficiency_exp_line(0, proficiency_exp.get(&21).copied()),
        "EXP: --"
    );

    prof_pkt[8..10].copy_from_slice(&4_u16.to_le_bytes());
    state
        .proficiency(sandbox_net::combat::Proficiency::decode(&prof_pkt).unwrap())
        .unwrap();
    let promoted = state.snapshot().unwrap();
    assert!(promoted.revision > snap2.revision);
    assert_eq!(promoted.proficiencies.len(), 1);
    let weapon = &promoted.proficiencies[0];
    assert_eq!((weapon.level, weapon.experience), (4, 0));
}
