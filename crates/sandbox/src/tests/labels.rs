use super::*;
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
fn black_actor_names_use_light_gray_shadow() {
    if let Ok(img) = actor_name_scaled("Boss", 10, 10, [0, 0, 0], 1.0) {
        let has_gray = img
            .pixels()
            .any(|p| p.0[3] > 0 && p.0[0] >= 100 && p.0[0] == p.0[1] && p.0[1] == p.0[2]);
        assert!(has_gray);
    }
}
