use super::*;
const SAMPLE: &[u8] = b"//c\n[Place]\nRow=4\nCol=6\nPannelOffsetX=12\n\n[19]\nType=1\nName=Double~EXP\nNum=Remaining~time:~%02uHr\nPriorityLevel=3\nNote=Hi~there\nEffect=DblExpFlag\n\n[36]\nType=4\nName=~\nNum=~\nPriorityLevel=1\nNote=~\nIcon=KnightIcon_pm\n[bad]\nType=1\n[40]\nType=9\n";
#[test]
fn reads_layout_entries_and_tilde_spaces() {
    let t = StatusTips::parse(SAMPLE);
    assert_eq!((t.place.rows, t.place.columns), (4, 6));
    assert_eq!(t.place.offset, [12, 95]);
    assert_eq!(t.place.icon_width, 30);
    let tip = &t.tips[&19];
    assert_eq!(tip.name, "Double EXP");
    assert_eq!(tip.format, "Remaining time: %02uHr");
    assert_eq!(tip.note, "Hi there");
    assert_eq!(tip.effect.as_deref(), Some("DblExpFlag"));
    assert_eq!(tip.priority, 3);
    let knight = &t.tips[&36];
    assert_eq!(knight.kind, Kind::Clickable);
    assert!(knight.name.is_empty() && knight.note.is_empty());
    assert_eq!(knight.icon.as_deref(), Some("KnightIcon_pm"));
    assert_eq!(
        t.tips.len(),
        2,
        "non-numeric sections and bad types are skipped"
    );
}
#[test]
fn malformed_input_falls_back_to_defaults() {
    let t = StatusTips::parse(b"[Place]\nRow=999999\nCol=abc\n\xff\xfe=\n");
    assert_eq!(t.place, Place::default());
    assert!(StatusTips::parse(&[]).tips.is_empty());
}

#[test]
fn parses_supplied_online_training_and_nobility_entries() {
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/5065/ini/StatusTips.ini"
    ))
    .unwrap();
    let t = StatusTips::parse(&bytes);
    assert_eq!(t.place.bare, 5);
    assert_eq!(t.place.offset, [30, 95]);
    assert_eq!(t.tips[&32].name, "Online Training");
    assert_eq!(t.tips[&32].effect.as_deref(), Some("BlessFlag-green"));
    assert_eq!(t.tips[&42].icon.as_deref(), Some("KnightIcon_w"));
    assert_eq!(t.tips[&43].icon.as_deref(), Some("KnightIcon_vw"));
}
