use super::*;

#[test]
fn hit_and_blocked_pairs_and_native_keys() {
    let catalog = Catalog::parse(
        b"[000]\nHitEffect=zf2-e325\nHitSound=sound\\boxing_h01.wav\nBlkEffect=none\nBlkSound=NULL\n\
          [420]\nHitEffect=m-b03\nHitSound=sound/../x.wav\n[bad]\nHitEffect=x\n",
    );
    assert_eq!(catalog.len(), 2);
    let bare = catalog.get(0, 0).unwrap();
    assert_eq!(bare.hit.sound.as_deref(), Some("sound/boxing_h01.wav"));
    assert_eq!(bare.blocked, Pair::default());
    let sword = catalog.get(420, 0).unwrap();
    assert_eq!(sword.hit.effect.as_deref(), Some("m-b03"));
    assert_eq!(sword.hit.sound, None, "traversal paths are rejected");
    assert!(catalog.get(420, 1).is_none(), "a BodyType shifts the key");
    assert!(catalog.get(1, u32::MAX).is_none());
    assert!(Catalog::parse(&vec![b'x'; MAXIMUM_BYTES + 1]).is_empty());
}

#[test]
fn the_supplied_table_loads_every_weapon() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../assets/5065/ini/WeaponEffect.ini");
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    let catalog = Catalog::parse(&bytes);
    assert!(catalog.len() > 90, "{}", catalog.len());
    for weapon in [0, 410, 420, 500, 580, 741] {
        let record = catalog.get(weapon, 0).unwrap();
        assert!(record.hit.sound.is_some() && record.hit.effect.is_some());
    }
}
