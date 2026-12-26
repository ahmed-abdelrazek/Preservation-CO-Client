#[test]
fn local_and_online_notices_share_three_slots_and_expire_independently() {
    use sandbox_net::state::SystemNotice;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let at = |seconds| start + Duration::from_secs(seconds);
    let notice = |text: &str, seconds| SystemNotice {
        id: 1,
        text: text.into(),
        created: at(seconds),
        personal: false,
        color: 0xff0000,
        flash_until: None,
    };
    let mut hud = super::NoticeState::default();
    let session = [notice("old", 0), notice("blessing", 2), notice("PK", 1)];
    hud.local.push(notice("screenshot saved", 3));
    let rows = hud.active(&session, at(3));
    assert_eq!(
        rows.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
        ["PK", "blessing", "screenshot saved"]
    );
    hud.local.push(notice("PK", 4));
    let rows = hud.active(&session, at(4));
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[2].created, at(4));
    assert_eq!(hud.active(&session, at(17)).len(), 2);
    assert_eq!(hud.active(&session, at(18)).len(), 1);
    assert!(hud.active(&session, at(19)).is_empty());
    assert_eq!(hud.active(&[], at(4)).len(), 2);
}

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
    for taoist in [100, 101, 112, 122, 132, 135, 142, 145, 152, 155] {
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
    for kind in [700001, 700012, 700013, 700063] {
        assert_eq!(quality_effect(kind, 0), Some("GoldenLight"));
    }
    for kind in [700000, 700064, 700073, 1088003, 1100004] {
        assert_eq!(quality_effect(kind, 0), None);
    }
    for kind in [1088000, 1088001, 1088002, 1100003, 1100006, 1100009] {
        assert_eq!(quality_effect(kind, 0), Some("YellowLight"));
    }
    for kind in [700001, 700012, 700063, 1088000, 1100009] {
        assert!(quality_effect(kind, 0).is_some());
        assert_eq!(booth_quality_effect(kind), None);
    }
    for kind in 420336..=420339 {
        assert_eq!(booth_quality_effect(kind), quality_effect(kind, 0));
    }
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
fn conceal_arrow_press_has_no_yellow_border_and_flashes_when_unread() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets, std::env::temp_dir().join("conceal_test.ini")).unwrap();
    let character = Character::load(&mut assets, 1).unwrap();
    view.pressed = Some(Action::Communication(communication::Control::Conceal));
    let (img, _) = view.render(&character);
    // The Conceal button sits at (610, 653, 18, 27); its bottom-right pixel must not have the yellow down border.
    assert_ne!(img.get_pixel(610 + 17, 653 + 26).0, [245, 208, 120, 255]);

    view.pressed = None;
    assert!(!view.social_ui.comm.strip.conceal_flashing());
    view.communication_action(communication::Control::Conceal);
    assert!(view.social_ui.comm.strip.conceal_flashing());
    view.communication_action(communication::Control::Conceal);
    assert!(!view.social_ui.comm.strip.conceal_flashing());
}

pub(super) fn test_snapshot() -> sandbox_net::state::Snapshot {
    sandbox_net::state::Snapshot {
        xp_started: None,
        status_icons: Vec::new(),
        xp_active_started: None,
        xp_active_since: None,
        skills: Vec::new(),
        proficiencies: Vec::new(),
        guild: None,
        ground: Vec::new(),
        drops: Vec::new(),
        cues: Vec::new(),
        messages: Vec::new(),
        warehouse: None,
        nobility: None,
        revision: 1,
        appearance_revision: 1,
        character: sandbox_net::packet::UserInfo {
            identity: 1,
            name: "Fixture".into(),
            mate: String::new(),
            lookface: 1003,
            level: 130,
            profession: 15,
            hair: 0,
            health: 0,
            raw: vec![0; 71],
        },
        attributes: std::collections::BTreeMap::new(),
        items: Vec::new(),
        attribute_trailer: Vec::new(),
        online_training_points: 0,
        system_notices: Vec::new(),
        gm_notice: None,
        xp_ko_count: 0,
        xp_ko_bonus: None,
        normal_ko_count: 0,
        form_cast: None,
        form_observed: None,
        revive_started: None,
        broadcasts: Vec::new(),
        unlocking: Default::default(),
        inspected_equipment: None,
        weather: None,
        weather_packets: 0,
        social: Default::default(),
        team: Default::default(),
        trade: Default::default(),
        booth: Default::default(),
        pk_mode: 3,
        board: Default::default(),
        queue: Vec::new(),
        whispers: Vec::new(),
        broadcast_rank: None,
        blacklist: Vec::new(),
        pending_prompt: None,
    }
}

#[test]
fn equipment_tab_draws_nobility_crest_title_and_native_portrait_anchor() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view =
        View::load(&mut assets, std::env::temp_dir().join("equip_nob_test.ini")).unwrap();
    let character = Character::load(&mut assets, 1).unwrap();
    let mut snap = test_snapshot();
    snap.nobility = Some(sandbox_net::battle_power::Nobility {
        identity: 1,
        donation: 0,
        bonus: 12,
        ranking: 1,
        raw: Vec::new(),
    });
    view.update(snap);
    view.panel = Some(Panel::Equipment);
    let (img, _) = view.render(&character);
    // [135-1566] nob_Infante64 at (45, 145) and [135-1619] nob_InfanteFont64 at (92, 124).
    assert!(img.get_pixel(45 + 20, 145 + 25)[3] > 0);
    assert!(img.get_pixel(92 + 30, 124 + 15)[3] > 0);
    // Rank 0 uses White crest and WhiteFont64.
    assert_eq!(View::equip_rank_art(0, false), "White");
    assert_eq!(View::equip_rank_art(12, true), "Infanta");
    assert_eq!(
        view.portrait_rect([1024., 768.]),
        Some([40.0, 120.0, 200.0, 260.0])
    );
}

#[test]
fn carrying_a_weapon_through_status_and_equipment_keeps_the_drop_target() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets, std::env::temp_dir().join("carry_test.ini")).unwrap();
    let mut snap = test_snapshot();
    let mut raw = [0; 44];
    raw[..4].copy_from_slice(&[44, 0, 0xf0, 3]);
    raw[4] = 55;
    snap.character.level = 130;
    snap.attributes.extend([(16, 200), (17, 100)]);
    raw[8..12].copy_from_slice(&410003_u32.to_le_bytes());
    raw[16] = 1;
    snap.items
        .push(sandbox_net::packet::ItemInfo::decode(&raw).unwrap());
    view.update(snap);
    let viewport = [1024., 768.];
    view.set_viewport(viewport);
    view.inventory = true;
    for action in [Action::Item(55), Action::Status, Action::Equipment] {
        let (_, r, _) = view.buttons().into_iter().find(|b| b.0 == action).unwrap();
        let [x, y, w, h] = placed_rect(view.panel, true, view.width, action, r);
        view.press([x + w / 2., y + h / 2.], viewport);
        assert_eq!(view.hover, Some(action));
        assert!(matches!(view.release_at(false), Command::None));
        assert!(view.carrying());
    }
    assert_eq!(view.panel, Some(Panel::Equipment));
    let [x, y, w, h] = view.rect("135-1677");
    view.press([40. + x + w / 2., 120. + y + h / 2.], viewport);
    assert!(matches!(
        view.release_at(false),
        Command::Item {
            identity: 55,
            kind: 4,
            parameter: 4,
            ..
        }
    ));
    assert!(!view.carrying());
}

#[test]
fn full_hp_and_mp_potions_play_item_use_animation_and_refuse_sound() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets, std::env::temp_dir().join("full_pot_test.ini")).unwrap();
    let mut snap = test_snapshot();
    snap.attributes
        .extend([(0, 100), (1, 100), (2, 50), (3, 50)]);
    let mut raw = [0_u8; 44];
    raw[0] = 44;
    raw[2..4].copy_from_slice(&1008_u16.to_le_bytes());
    raw[4..8].copy_from_slice(&1001_u32.to_le_bytes());
    raw[8..12].copy_from_slice(&1_000_000_u32.to_le_bytes()); // Vanilla (+HP)
    raw[16] = 1;
    snap.items
        .push(sandbox_net::packet::ItemInfo::decode(&raw).unwrap());
    raw[4..8].copy_from_slice(&1002_u32.to_le_bytes());
    raw[8..12].copy_from_slice(&1_001_000_u32.to_le_bytes()); // Agrypnotic (+MP)
    snap.items
        .push(sandbox_net::packet::ItemInfo::decode(&raw).unwrap());
    view.update(snap);
    view.hotbar.slots[0] = Some(crate::hotbar::Binding::Consumable(1_000_000));
    view.hotbar.slots[1] = Some(crate::hotbar::Binding::Consumable(1_001_000));

    view.take_refusal();
    let cmd_hp = view.activate_hotbar(0);
    assert!(matches!(cmd_hp, Command::Notice(ref msg) if msg == "Your HP is full."));
    assert!(view.take_refusal());
    assert!(matches!(view.activation, Some((0, _))));

    let cmd_mp = view.activate_hotbar(1);
    assert!(matches!(cmd_mp, Command::Notice(ref msg) if msg == "Your MP is full."));
    assert!(view.take_refusal());
    assert!(matches!(view.activation, Some((1, _))));
    view.activation = None;
    view.status.as_mut().unwrap().attributes.insert(26, 0x20);
    for index in 0..2 {
        assert!(matches!(view.activate_hotbar(index), Command::None));
        assert!(!view.take_refusal());
        assert!(view.activation.is_none());
    }
}

#[test]
fn drop_confirmation_buttons_keep_centered_rect_in_widescreen() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view =
        View::load(&mut assets, std::env::temp_dir().join("drop_rect_test.ini")).unwrap();
    view.set_viewport([1366.0, 768.0]);
    view.drop_confirmation = Some((42, 1));
    for (action, rect, _) in view.buttons() {
        if matches!(action, Action::ConfirmDrop | Action::CancelDrop) {
            assert_eq!(
                placed_rect(view.panel, view.inventory, view.width, action, rect),
                rect
            );
        }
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
fn display_options_restore_slider_positions_and_validate_saved_values() {
    let frames = Preferences::default().frames;
    assert!(frames.vsync && frames.limit().is_none());
    for fps in [30, 60, 70, 90, 120, 144, 165, 240] {
        let frames = FrameSettings::load(&serde_json::json!({"fps_limit":fps, "unlimited":false}));
        assert_eq!(frames.limit(), Some(fps));
        let mut slider = Preferences::default().frames;
        slider.select(frames.thumb() + 6.);
        assert_eq!(slider, frames);
    }
    for invalid in [
        serde_json::json!(0),
        serde_json::json!(u64::MAX),
        serde_json::json!("90"),
    ] {
        let saved = serde_json::json!({"fps_limit":invalid, "unlimited":false});
        assert_eq!(FrameSettings::load(&saved).limit(), Some(144));
    }
}

#[test]
fn settings_shield_the_footer_from_chat_and_alt_clicks() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets, std::path::PathBuf::new()).unwrap();
    let mut state = test_snapshot();
    state.messages = (1..=6)
        .map(|id| sandbox_net::state::ChatMessage {
            sender_lookface: 0,
            id,
            channel: 2000,
            color: 0xffff00,
            sender: "Visitor".into(),
            recipient: String::new(),
            text: "Welcome ".repeat(20),
        })
        .collect();
    view.status = Some(state);
    view.chat_lines = 6;
    view.panel = Some(Panel::Settings);
    for viewport in [[800., 600.], [1024., 768.], [1366., 768.], [1920., 1080.]] {
        view.set_viewport(viewport);
        let [x, y, w, h] = view.panel_bounds(view.width, view.height).unwrap();
        let mut image = RgbaImage::new(view.width, view.height);
        view.draw_chat(&mut image);
        assert!(image.pixels().any(|p| p[3] != 0));
        let panel = image::imageops::crop_imm(&image, x as u32, y as u32, w as u32, h as u32);
        assert!(panel.to_image().pixels().all(|p| p[3] == 0));
        let row_y = view.chat_bottom_y() - 52.;
        view.cursor = [80., row_y];
        view.highlight_chat(true);
        assert!(view.social_ui.highlighted_row.is_some());
        if row_y < y + h {
            view.cursor = [x + 80., row_y];
            assert!(!view.chat_row_click(true));
            view.highlight_chat(true);
            assert!(view.social_ui.highlighted_row.is_none());
        }
    }
}

#[test]
fn options_drag_and_checkboxes_round_trip_on_wide_and_scaled_views() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let path = std::env::temp_dir().join(format!("display-options-{}.json", std::process::id()));
    std::fs::write(&path, b"{}").unwrap();
    let mut view = View::load(&mut assets, path.clone()).unwrap();
    view.panel = Some(Panel::Settings);
    for viewport in [[800., 600.], [1366., 768.], [1920., 1080.]] {
        view.set_viewport(viewport);
        let point = |view: &View, action, dx| {
            let (_, r, _) = view.buttons().into_iter().find(|b| b.0 == action).unwrap();
            let [x, y, _, h] = placed_rect(view.panel, false, view.width, action, r);
            let screen = viewport_rect(viewport);
            [
                screen[0] + (x + dx) * screen[2] / view.width as f32,
                screen[1] + (y + h * 0.5) * screen[3] / view.height as f32,
            ]
        };
        view.press(point(&view, Action::FpsLimit, 1.), viewport);
        assert_eq!(view.preferences.frames.limit(), Some(30));
        view.pointer(point(&view, Action::FpsLimit, 179.), viewport);
        view.release_at(false);
        assert_eq!(view.preferences.frames.limit(), Some(240));
        for action in [Action::Vsync, Action::Unlimited] {
            view.press(point(&view, action, 8.), viewport);
            view.release_at(false);
        }
        assert_eq!(view.preferences.frames.limit(), None);
    }
    assert!(!view.preferences.frames.vsync);
    view.save().unwrap();
    let saved = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    assert_eq!(FrameSettings::load(&saved), view.preferences.frames);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn music_switch_keeps_the_slider_and_effects_independent() {
    let mut p = Preferences {
        music: 0.75,
        sound: 0.25,
        ..Default::default()
    };
    assert_eq!(p.music_level(), 0.75);
    p.music_enabled = false;
    p.validate();
    assert_eq!(p.music_level(), 0.0);
    assert_eq!((p.music, p.sound), (0.75, 0.25));
    p.music_enabled = true;
    assert_eq!(p.music_level(), 0.75);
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
        sender_lookface: 0,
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
fn arrow_counter_reads_only_the_equipped_pack_and_tracks_server_amounts() {
    use super::render_compose::equipped_arrows;
    let mut snap = test_snapshot();
    snap.items = vec![sandbox_net::packet::ItemInfo {
        identity: 7,
        kind: 1_050_001,
        mode: 1,
        slot: 0,
        color: 3,
        raw: [0; 44],
    }];
    snap.items[0].raw[12..14].copy_from_slice(&300u16.to_le_bytes());
    assert_eq!(equipped_arrows(&snap), None);
    snap.items[0].slot = 5;
    assert_eq!(equipped_arrows(&snap), None);
    snap.items.push(sandbox_net::packet::ItemInfo {
        identity: 8,
        kind: 500_209,
        mode: 1,
        slot: 4,
        color: 3,
        raw: [0; 44],
    });
    assert_eq!(equipped_arrows(&snap), Some(300));
    snap.items[0].raw[12..14].copy_from_slice(&20u16.to_le_bytes());
    assert_eq!(equipped_arrows(&snap), Some(20));
    snap.items[0].slot = 0;
    assert_eq!(equipped_arrows(&snap), Some(0));
    snap.items[0].slot = 5;
    snap.items[0].kind = 900_003;
    assert_eq!(equipped_arrows(&snap), Some(0));
    snap.items.clear();
    assert_eq!(equipped_arrows(&snap), None);
}

#[test]
fn arrow_counter_redraws_after_item_lock_with_inventory_closed() {
    use super::{Assets, Character, View};
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets, std::env::temp_dir().join("arrow_hud.ini")).unwrap();
    let character = Character::load(&mut assets, 3).unwrap();
    let mut snap = test_snapshot();
    view.update(snap.clone());
    let capture = |view: &mut View| {
        let (img, _) = view.render(&character);
        image::imageops::crop_imm(img, 276, img.height() - 122, 48, 48).to_image()
    };
    let empty = capture(&mut view);
    let quiver = &view.art["NoArrow"][0];
    assert!(quiver.pixels().any(|p| p[3] != 0));
    snap.items.push(sandbox_net::packet::ItemInfo {
        identity: 76,
        kind: 500_209,
        mode: 1,
        slot: 4,
        color: 3,
        raw: [0; 44],
    });
    view.update(snap.clone());
    let unloaded = capture(&mut view);
    assert!(unloaded != empty);
    snap.items.push(sandbox_net::packet::ItemInfo {
        identity: 77,
        kind: 1_050_001,
        mode: 1,
        slot: 5,
        color: 3,
        raw: [0; 44],
    });
    snap.items.last_mut().unwrap().raw[12] = 20;
    view.update(snap.clone());
    let twenty = capture(&mut view);
    assert!(twenty != unloaded);
    snap.items.last_mut().unwrap().raw[12] = 19;
    view.update(snap.clone());
    assert!(capture(&mut view) != twenty);
    snap.items.pop();
    view.update(snap.clone());
    assert!(capture(&mut view) == unloaded);
    snap.items.pop();
    view.update(snap);
    assert!(capture(&mut view) == empty);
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

#[path = "world_ui/progression.rs"]
mod progression;
#[path = "world_ui/services.rs"]
mod services;

#[test]
fn the_broadcast_bird_starts_twenty_pixels_above_the_ticker_text() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let path = std::env::temp_dir().join(format!("pigeon-anchor-{}.json", std::process::id()));
    let mut view = View::load(&mut assets, path).unwrap();
    let viewport = [1024., 768.];
    view.set_viewport(viewport);
    view.social_ui.comm.pigeon = Some((1, std::time::Instant::now()));
    // Conquer.exe 0x455d84: (text left, text top - 20), then the effect's offset.
    let (_, anchor) = view.pigeon_effect(viewport).unwrap();
    let [x, y, _, height] = viewport_rect(viewport);
    let top = y + (view.broadcast_row_y() - 20.) * height / view.height as f32;
    assert_eq!(anchor, [x, top]);
}

#[test]
fn footer_items_button_shows_no_inventory_tooltip_when_inventory_is_open() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let path = std::env::temp_dir().join(format!("inv-tooltip-{}.json", std::process::id()));
    let mut view = View::load(&mut assets, path).unwrap();
    let viewport = [1024., 768.];
    view.set_viewport(viewport);
    view.inventory = true;

    assert!(!view.tooltip_allowed(Action::Inventory));
    assert!(view.tooltip_allowed(Action::CloseInventory));

    let (_, close_rect, _) = view
        .buttons()
        .into_iter()
        .find(|(action, _, _)| *action == Action::CloseInventory)
        .unwrap();
    view.press([close_rect[0] + 4., close_rect[1] + 4.], viewport);
    view.release_at(false);
    assert!(!view.inventory);
}
