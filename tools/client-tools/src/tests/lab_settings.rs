use super::*;

#[test]
fn weapon_skill_exp_scales_by_divisor_and_preserves_zero_and_minimum() {
    let scaled = scaled_weapon_skill_exp(&ORIGINAL_WEAPON_SKILL_EXP, 10);
    assert_eq!(scaled[0], 0);
    assert_eq!(scaled[1], 120);
    assert_eq!(scaled[2], 6800);
    assert_eq!(scaled[19], 210_000_000);

    let scaled_100 = scaled_weapon_skill_exp(&ORIGINAL_WEAPON_SKILL_EXP, 100);
    assert_eq!(scaled_100[0], 0);
    assert_eq!(scaled_100[1], 12);
    assert_eq!(scaled_100[2], 680);
    assert_eq!(scaled_100[19], 21_000_000);

    let mut tiny = [0u32; 20];
    tiny[1] = 5;
    let tiny_scaled = scaled_weapon_skill_exp(&tiny, 10);
    assert_eq!(tiny_scaled[0], 0);
    assert_eq!(tiny_scaled[1], 1);
}

#[test]
fn parse_weapon_exp_divisor_handles_defaults_and_bounds() {
    assert_eq!(parse_weapon_exp_divisor("").unwrap(), 10);
    assert_eq!(parse_weapon_exp_divisor("   \r\n").unwrap(), 10);
    assert_eq!(parse_weapon_exp_divisor("10\r\n").unwrap(), 10);
    assert_eq!(parse_weapon_exp_divisor("100\n").unwrap(), 100);
    assert!(parse_weapon_exp_divisor("0").is_err());
    assert!(parse_weapon_exp_divisor("10001").is_err());
    assert!(parse_weapon_exp_divisor("abc").is_err());
}
