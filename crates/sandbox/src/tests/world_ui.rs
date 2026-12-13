#[test]
fn proficiency_uses_native_fives_stars_and_twenty_emblem() {
    assert_eq!(super::proficiency_marks(1), vec![("Weaponlevel1", [0, 0])]);
    assert_eq!(
        super::proficiency_marks(12),
        vec![
            ("Weaponlevel5", [0, 4]),
            ("Weaponlevel5", [26, 4]),
            ("Weaponlevel1", [48, 0]),
            ("Weaponlevel1", [62, 0])
        ]
    );
    assert_eq!(
        super::proficiency_marks(4).last(),
        Some(&("Weaponlevel1", [14, 16]))
    );
    assert_eq!(
        super::proficiency_marks(20),
        vec![("Weaponlevel20", [38, 4])]
    );
    assert!(super::proficiency_marks(u16::MAX).is_empty());
}
use super::*;
#[test]
fn every_known_skill_can_be_inspected_but_only_usable_ones_activate() {
    assert_eq!(skill_click(true, true), (true, true));
    // An unusable skill shows its info and changes nothing else.
    assert_eq!(skill_click(true, false), (true, false));
    // A skill the character does not have cannot be inspected or activated.
    assert_eq!(skill_click(false, false), (false, false));
    assert_eq!(skill_click(false, true), (false, false));
}
#[test]
fn each_tab_owns_its_category_and_page() {
    let mut skills = Browse {
        category: 2,
        page: 0,
    };
    let mut weapons = Browse::default();
    assert_eq!((weapons.category, weapons.page), (0, 0));
    weapons.choose(1);
    weapons.turn(true, 20);
    assert_eq!((weapons.category, weapons.page), (1, 1));
    // The skills tab is unaffected by anything done on the weapons tab.
    assert_eq!(
        skills,
        Browse {
            category: 2,
            page: 0
        }
    );
    skills.choose(0);
    assert_eq!((skills.category, skills.page), (0, 0));
    assert_eq!((weapons.category, weapons.page), (1, 1));
}
#[test]
fn paging_is_clamped_to_the_list_and_choosing_resets_it() {
    let mut tab = Browse::default();
    tab.turn(false, 30);
    assert_eq!(tab.page, 0);
    for _ in 0..10 {
        tab.turn(true, 13);
    }
    assert_eq!(tab.page, 2); // 13 rows -> pages 0..=2
    tab.turn(true, 0);
    assert_eq!(tab.page, 0);
    tab.turn(true, 13);
    tab.choose(1);
    assert_eq!((tab.category, tab.page), (1, 0));
}
#[test]
fn only_taoists_open_the_skills_tab_on_magic() {
    for taoist in [100, 101, 112, 122, 132, 135, 142, 145] {
        assert_eq!(default_skill_category(Some(taoist)), 0, "{taoist}");
    }
    // Trojan, Warrior and Archer families, and an unknown profession.
    for other in [10, 11, 15, 20, 25, 40, 45, 99, 146, 190] {
        assert_eq!(default_skill_category(Some(other)), 2, "{other}");
    }
    assert_eq!(default_skill_category(None), 2);
}
#[test]
fn skill_and_weapon_rows_keep_the_normal_cursor() {
    assert!(keeps_normal_cursor(Action::SelectSkill(1045)));
    assert!(keeps_normal_cursor(Action::Proficiency(410)));
    assert!(keeps_normal_cursor(Action::StatusIcon(42)));
    for other in [
        Action::SkillCategory(0),
        Action::SkillPage(true),
        Action::Skills,
        Action::Proficiencies,
        Action::Status,
        Action::Close,
    ] {
        assert!(!keeps_normal_cursor(other), "{other:?}");
    }
}
#[test]
fn tooltips_without_text_are_not_drawn() {
    let line = |text: &str| crate::item_catalog::TooltipLine {
        text: text.to_owned(),
        color: [255, 255, 255],
    };
    assert!(visible_lines(vec![line("")]).is_empty());
    assert!(visible_lines(vec![line("  \t"), line("")]).is_empty());
    assert!(visible_lines(Vec::new()).is_empty());
    let kept = visible_lines(vec![line(""), line("Skills"), line(" ")]);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].text, "Skills");
}
#[test]
fn currency_labels_keep_native_grouping_and_unknown_values() {
    assert_eq!(balance_text("4994918".into()), "4,994,918");
    assert_eq!(balance_text("1000".into()), "1,000");
    assert_eq!(balance_text("0".into()), "0");
    assert_eq!(balance_text("--".into()), "--");
}
#[test]
fn native_quality_lights_keep_grade_and_family_filters_separate_from_slots() {
    assert_eq!(quality_effect(420339, 4), Some("FireLight"));
    assert_eq!(quality_effect(420338, 4), Some("RedLight"));
    assert_eq!(quality_effect(420337, 4), Some("BlueLight"));
    assert_eq!(quality_effect(420336, 4), Some("RoyalBlueLight"));
    for kind in [420335, 700009, 800000, 1_000_009, u32::MAX] {
        assert_eq!(quality_effect(kind, 4), None);
    }
    assert_eq!(quality_effect(1_000_009, 9), Some("FireLight"));
    assert_eq!(quality_effect(700009, 7), Some("FireLight"));
}
#[test]
fn panels_and_picking_share_edge_anchors_in_wide_and_odd_widths() {
    for width in [1024, 1365, 1366, 2048] {
        let left = placed_rect(
            Some(Panel::Equipment),
            true,
            width,
            Action::Item(1),
            [193.0, 134.0, 40.0, 40.0],
        );
        assert_eq!(left[0], 193.0);
        let right = placed_rect(
            Some(Panel::Status),
            true,
            width,
            Action::Item(2),
            [782.0, 28.0, 40.0, 40.0],
        );
        assert_eq!(right[0], width as f32 - 242.0);
        let hud = placed_rect(
            None,
            false,
            width,
            Action::Status,
            [502.0, 721.0, 46.0, 22.0],
        );
        assert_eq!(hud[0], 502.0 + ((width - 1024) / 2) as f32);
        assert_eq!(
            placed_rect(
                Some(Panel::Status),
                true,
                width,
                Action::CloseBattlePower,
                [412.0, 445.0, 63.0, 20.0]
            )[0],
            412.0
        );
    }
}
#[test]
fn painted_button_bounds_exclude_transparent_atlas_padding() {
    let mut selected = RgbaImage::new(50, 50);
    selection_border(&mut selected, [3.0, 4.0, 40.0, 40.0]);
    for (x, y) in [(3, 4), (42, 4), (3, 43), (42, 43), (3, 20), (42, 20)] {
        assert_eq!(selected.get_pixel(x, y)[3], 255);
    }
    assert_eq!(selected.get_pixel(20, 20)[3], 0);
}
#[test]
fn exposed_gauge_rim_cannot_copy_the_rectangular_panel_joint_or_cover_native_art() {
    let atlas = RgbaImage::from_pixel(256, 256, image::Rgba([255; 4]));
    let rim = exposed_gauge_rim(&atlas);
    assert_eq!(rim.dimensions(), (6, 100));
    assert_eq!(rim.get_pixel(5, 56)[3], 255);
    for y in 80..100 {
        for x in 0..6 {
            assert_eq!(rim.get_pixel(x, y)[3], 0);
        }
    }
    assert_eq!(rim.get_pixel(0, 0)[3], 0);
}
#[test]
fn wider_footer_continues_native_edge_rows_without_seams_or_stretching_controls() {
    let reference = RgbaImage::from_fn(1024, 768, |x, y| image::Rgba([x as u8, y as u8, 80, 255]));
    let mut image = footer_backing(&reference, 1366);
    let right = 171 + 1024;
    for y in 695..768 {
        assert_eq!(image.get_pixel(right, y), reference.get_pixel(1023, y));
        assert_eq!(
            image.get_pixel(right + 31, y),
            image.get_pixel(right + 32, y)
        );
        assert_eq!(
            image.get_pixel(right + 63, y),
            image.get_pixel(right + 64, y)
        );
    }
    for x in [0, 171, 1195, 1365] {
        assert_eq!(image.get_pixel(x, 694)[3], 0);
        assert_eq!(image.get_pixel(x, 695)[3], 255);
        assert_eq!(image.get_pixel(x, 767)[3], 255);
    }
    let foreground = RgbaImage::from_pixel(1024, 1, image::Rgba([1, 2, 3, 255]));
    image::imageops::overlay(&mut image, &foreground, 171, 740);
    assert_eq!(
        *image.get_pixel(171 + 502, 740),
        image::Rgba([1, 2, 3, 255])
    );
    for x in [0.0, 1365.0] {
        assert!(inside(
            View::point([x, 730.0], [1366.0, 768.0]),
            footer_band(1366, 768)
        ));
        assert!(!inside(
            View::point([x, 694.0], [1366.0, 768.0]),
            footer_band(1366, 768)
        ));
    }
}
#[test]
fn gauge_fraction_preserves_the_original_74_row_registration() {
    let mut image = RgbaImage::new(128, 128);
    for y in 3..74 {
        image.put_pixel(8, y, image::Rgba([255, 0, 0, 255]));
    }
    assert_eq!(gauge_crop(&image, 100, 100), Some([0, 0, 128, 74]));
    assert_eq!(gauge_crop(&image, 50, 100), Some([0, 37, 128, 37]));
    assert_eq!(gauge_crop(&image, 0, 100), None);
    assert_eq!(gauge_crop(&image, 100, 0), None);
    assert_eq!(gauge_crop(&image, 200, 100), Some([0, 0, 128, 74]));
}
#[test]
fn empty_spouse_and_left_edge_status_picking_remain_consistent() {
    for name in ["", " ", "None", "无", "無"] {
        assert_eq!(spouse_label(name), "--");
    }
    assert_eq!(spouse_label("Alice"), "Alice");
    let r = reference_rect([1366.0, 768.0]);
    let mut p = View::point([20.0, 200.0], [1366.0, 768.0]);
    p[0] += (logical_width([1366.0, 768.0]) as f32 - 1024.0) * 0.5;
    assert_eq!(p, [20.0, 200.0]);
    assert_eq!(r[0], 171.0);
}
#[test]
fn hud_is_centered_and_never_stretched_or_scene_zoomed() {
    assert_eq!(reference_rect([1366.0, 768.0]), [171.0, 0.0, 1024.0, 768.0]);
    assert_eq!(viewport_rect([800.0, 600.0]), [0.0, 0.0, 800.0, 600.0]);
    assert_eq!(
        reference_rect([1920.0, 1080.0]),
        [448.0, 0.0, 1024.0, 1080.0]
    );
    assert_eq!(
        View::point([448.0 + 502.0, 1033.0], [1920.0, 1080.0]),
        [502.0, 1033.0]
    );
    let p = View::point([171.0 + 652.0, 746.0], [1366.0, 768.0]);
    assert!(inside(p, [652.0, 746.0, 46.0, 22.0]));
    assert!(!inside([652.0, 745.0], [652.0, 746.0, 46.0, 22.0]));
}
#[test]
fn preferences_reject_nonfinite_and_out_of_range_volume() {
    let mut p = Preferences {
        music: f32::NAN,
        sound: 9.0,
        ..Default::default()
    };
    p.validate();
    assert_eq!(p.music, 1.0);
    assert_eq!(p.sound, 1.0);
}
#[test]
fn cached_shortcuts_must_be_unique_letters_and_cannot_capture_escape_or_enter() {
    let mut p = Preferences {
        bindings: *b"IIEOR",
        ..Preferences::default()
    };
    p.validate();
    assert_eq!(p.bindings, *b"ICEOR");
    p.bindings = [27, b'C', b'E', b'O', 13];
    p.validate();
    assert_eq!(p.bindings, *b"ICEOR");
    p.bindings = *b"ABCDE";
    p.validate();
    assert_eq!(p.bindings, *b"ABCDE");
}
#[test]
fn chat_segments_match_native_5065_tags_and_speaks_to_format() {
    let join = |msg: &sandbox_net::state::ChatMessage| -> String {
        super::format_chat_segments(msg)
            .into_iter()
            .map(|(s, _)| s)
            .collect()
    };
    let talk = sandbox_net::state::ChatMessage {
        id: 1,
        channel: 2000,
        color: 0,
        sender: "test1".into(),
        recipient: "ALLUSERS".into(),
        text: "hi there".into(),
    };
    assert_eq!(join(&talk), "[Talk]test1 speaks to All : hi there");
    let friend = sandbox_net::state::ChatMessage {
        channel: 2009,
        recipient: String::new(),
        ..talk.clone()
    };
    assert_eq!(join(&friend), "[Friend]test1 speaks to : hi there");
    let whisper = sandbox_net::state::ChatMessage {
        channel: 2001,
        recipient: String::new(),
        ..talk.clone()
    };
    assert_eq!(join(&whisper), "[Whisper]test1 speaks to : hi there");
    let sys_on_talk = sandbox_net::state::ChatMessage {
        channel: 2000,
        sender: "SYSTEM".into(),
        recipient: "ALLUSERS".into(),
        text: "8003401: ok".into(),
        ..talk
    };
    let sys_segs = super::format_chat_segments(&sys_on_talk);
    assert_eq!(sys_segs[0], ("[System]".into(), [255, 0, 255]));
    assert_eq!(sys_segs[1].0, "8003401: ok");
}
#[test]
fn broadcast_button_stays_above_slider_and_chat_stays_below_it() {
    let bottom = 768.0_f32 - 148.0;
    for lines in 1..=20 {
        let top = bottom - (lines - 1) as f32 * 16.0;
        let knob_y = (top - 24.0).max(52.0);
        let bc_y = (knob_y - 24.0).max(28.0);
        assert!(bc_y + 22.0 <= knob_y, "lines={lines}");
        assert!(top >= knob_y + 24.0, "lines={lines}");
    }
}

#[test]
fn progress47_scales_32x32_bonus_stamina_into_8x35_slot() {
    let src = image::RgbaImage::from_pixel(32, 32, image::Rgba([240, 252, 80, 255]));
    assert!(super::vertical_slice(&src, [8, 35], (0, 50), true).is_none());
    let (full, y_full) =
        super::vertical_slice(&src, [8, 35], (50, 50), true).expect("full bonus slice");
    assert_eq!((full.width(), full.height(), y_full), (8, 35, 0));
    let (half, y_half) =
        super::vertical_slice(&src, [8, 35], (25, 50), true).expect("half bonus slice");
    assert_eq!((half.width(), half.height(), y_half), (8, 17, 0));
    assert_eq!(half.get_pixel(0, 0).0, [240, 252, 80, 255]);

    let base = image::RgbaImage::from_pixel(8, 70, image::Rgba([0, 128, 255, 255]));
    let (base_half, y_base_half) =
        super::vertical_slice(&base, [8, 70], (50, 100), false).expect("half base slice");
    assert_eq!(
        (base_half.width(), base_half.height(), y_base_half),
        (8, 35, 35)
    );
}

#[test]
fn above_footer_hit_does_not_block_open_ground_next_to_item_lock() {
    assert!(!super::above_footer_hit([400.0, 670.0], 0.0));
    assert!(super::above_footer_hit([50.0, 670.0], 0.0));
    assert!(super::above_footer_hit([240.0, 670.0], 0.0));
    assert!(super::inside([400.0, 720.0], super::footer_band(1024, 768)));
}

#[test]
fn skill_tray_slot_resolves_tooltip_only_when_skill_is_selected() {
    assert_eq!(
        super::tooltip_skill_id(super::Action::SkillTray, None),
        None
    );
    assert_eq!(
        super::tooltip_skill_id(super::Action::SkillTray, Some(1046)),
        Some(1046)
    );
    assert_eq!(
        super::tooltip_skill_id(super::Action::TraySkill(1045), None),
        Some(1045)
    );
}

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
    assert!(help_notice(Some(Panel::Warehouse(8))).contains("warehouse"));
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
}
