use super::*;

#[test]
fn creature_bar_truncates_before_scaling_and_stays_inside_track() {
    for (health, maximum, width) in [
        (0, 799, 0),
        (1, 799, 0),
        (2, 3, 33),
        (2579, 5000, 25),
        (5000, 799, 50),
        (5000, 0, 50),
        (u64::MAX, 1, 50),
    ] {
        for scale in [1, 2] {
            let mut image = RgbaImage::new(256 * scale, 34 * scale);
            creature_bar(&mut image, health, maximum, scale as f32);
            for (x, y, pixel) in image.enumerate_pixels() {
                let expected = if health == 0
                    || !(103..153).contains(&(x / scale))
                    || !(21..25).contains(&(y / scale))
                {
                    [0; 4]
                } else if x / scale < 103 + width {
                    [184, 3, 3, 255]
                } else {
                    [127, 127, 127, 85]
                };
                assert_eq!(pixel.0, expected, "{health}/{maximum} at {x},{y}");
            }
        }
    }
}

#[test]
fn living_actor_bar_is_red_and_dead_actor_has_no_empty_black_bar() {
    let mut alive = RgbaImage::new(256, 34);
    actor_bar(&mut alive, 33, 33, 1.0);
    assert_eq!(alive.get_pixel(103, 21).0, [230, 0, 0, 255]);
    let mut dead = RgbaImage::new(256, 34);
    actor_bar(&mut dead, 0, 33, 1.0);
    assert_eq!(dead.get_pixel(103, 21).0, [0, 0, 0, 0]);
    let mut unknown = RgbaImage::new(256, 34);
    actor_bar(&mut unknown, 50000, 0, 1.0);
    assert_eq!(unknown.get_pixel(103, 21).0, [230, 0, 0, 255]);
}

#[test]
fn unavailable_fonts_are_not_rescanned_for_every_new_label() {
    let cache = OnceLock::new();
    assert!(cached_font(&cache, || Err("Unavailable test font".into())).is_err());
    assert!(cached_font(&cache, || panic!("font scan repeated")).is_err());
}

#[test]
fn translucent_text_preserves_the_shadow_under_it() {
    let mut pixel = Rgba([0_u8, 0, 0, 255]);
    pixel.blend(&Rgba([255, 255, 255, 128]));
    assert!(pixel[3] >= 254);
    assert!((127..=129).contains(&pixel[0]));
}

#[test]
fn guild_and_rank_use_different_client_colours() {
    assert_eq!(GUILD_COLOUR, [255, 255, 0]);
    assert_eq!(RANK_COLOUR, [145, 185, 255]);
}

#[test]
fn guild_rank_waits_for_a_name_and_hides_on_hover() {
    let label =
        |name, hover| with_guild(RgbaImage::new(256, 27), name, "Guild Leader", hover, 1.).unwrap();
    let pending = label("", None);
    assert!(pending.pixels().all(|p| p[3] == 0));
    let contains = |image: &RgbaImage, rgb: [u8; 3]| image.pixels().any(|p| p.0[..3] == rgb);
    let resolved = label("Dragons", None);
    assert!(contains(&resolved, GUILD_COLOUR));
    assert!(contains(&resolved, RANK_COLOUR));
    let hovered = label("Dragons", Some("Hero"));
    assert!(contains(&hovered, GUILD_COLOUR));
    assert!(!contains(&hovered, RANK_COLOUR));
}
#[test]
fn monster_and_player_name_colors_match_native_tiers() {
    assert_eq!(actor_name_color(400_001, 45, 0, 50, false), [0, 255, 0]);
    assert_eq!(actor_name_color(400_001, 46, 0, 50, false), [255, 255, 255]);
    assert_eq!(actor_name_color(400_001, 50, 0, 50, false), [255, 255, 255]);
    assert_eq!(actor_name_color(400_001, 51, 0, 50, false), [255, 0, 0]);
    assert_eq!(actor_name_color(400_001, 54, 0, 50, false), [255, 0, 0]);
    assert_eq!(actor_name_color(400_001, 55, 0, 50, false), [0, 0, 0]);
    assert_eq!(
        actor_name_color(1_000_001, 100, 0x8000, 50, false),
        [0, 0, 0]
    );
    assert_eq!(
        actor_name_color(1_000_001, 100, 0x4000, 50, false),
        [255, 0, 0]
    );
    assert_eq!(actor_name_color(1_000_001, 100, 0x1, 50, true), [0, 0, 255]);
    assert_eq!(
        actor_name_color(1_000_001, 100, 0x1, 50, false),
        [255, 255, 255]
    );
}
#[test]
fn flashing_blue_temporarily_overrides_each_player_pk_color() {
    for (flags, base) in [
        (0, [255; 3]),
        (0x4000, [255, 0, 0]),
        (0x8000, [0; 3]),
        (0xc000, [0; 3]),
    ] {
        for (time, expected) in [(0.199, base), (0.2, [0, 0, 255]), (0.4, base)] {
            let blink = name_blink_on(time);
            assert_eq!(player_name_color(flags, blink), base);
            assert_eq!(player_name_color(flags | 1, blink), expected);
            assert_eq!(
                actor_name_color(1_000_000, 1, flags | 1, 130, blink),
                expected
            );
            assert_eq!(
                actor_name_color(400_001, 1, flags | 1, 130, blink),
                [0, 255, 0]
            );
        }
    }
}

#[test]
fn black_actor_names_use_light_gray_shadow() {
    if let Ok(img) = actor_name_scaled("Boss", 10, 10, [0, 0, 0], 1.0, true) {
        let has_gray = img
            .pixels()
            .any(|p| p.0[3] > 0 && p.0[0] >= 100 && p.0[0] == p.0[1] && p.0[1] == p.0[2]);
        assert!(has_gray);
    }
}
