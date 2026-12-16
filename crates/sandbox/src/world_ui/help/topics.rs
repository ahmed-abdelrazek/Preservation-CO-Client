// Reserve 0 for More and retain the native panel IDs. Local keys above
// 60 expose additional guide chapters without truncating 3-digit file IDs.
pub(super) const CHAPTERS: &[(u16, &str)] = &[
    (0, "Login Interface"),
    (170, "Merchant NPCs (Armorer)"),
    (190, "Chat Controls"),
    (200, "Chat Channels"),
    (240, "Change Head Portrait"),
    (250, "Mining"),
    (260, "Promotion Requirements"),
    (270, "Create New Account"),
    (290, "Log In"),
    (300, "Character Stats"),
    (310, "Detailed Stats"),
    (320, "Character Name"),
    (330, "Professions (Warrior)"),
    (340, "Professions (Taoist)"),
    (350, "Professions (Fire Taoist)"),
    (360, "Get Promoted"),
    (110, "Options guide"),
    (130, "Warehouse controls"),
    (150, "Warehouse guide"),
    (220, "Team guide"),
];
pub(super) fn local_topic(tag: &str) -> Option<u8> {
    let href = tag.split_once("href=")?.1;
    let quote = href.chars().next()?;
    if !matches!(quote, '\'' | '"') {
        return None;
    }
    let file = href[1..].split_once(quote)?.0;
    let id = file
        .strip_prefix("help")?
        .strip_suffix(".htm")?
        .parse::<u16>()
        .ok()?;
    match id {
        1..=60 => Some(id as u8),
        80 | 100 | 120 | 140 | 160 | 180 | 210 | 230 => Some((id / 10) as u8),
        // The shipped 280 page contains only Back / Next navigation.
        _ => CHAPTERS
            .iter()
            .position(|(n, _)| *n == id)
            .map(|i| 61 + i as u8),
    }
}
#[test]
fn links_are_local_only() {
    assert_eq!(local_topic("a href='help310.htm'"), Some(71));
    assert_ne!(local_topic("a href='help220.htm'"), Some(6));
    assert_eq!(local_topic("a href='https://host/help8.htm'"), None);
    assert_eq!(local_topic("a href='../help8.htm'"), None);
    let p = super::Page::parse(
        16,
        "<body><a href='help17.htm'>Next Page</a> text</body>",
        None,
    );
    assert_eq!(p.lines[0].link, Some(17));
    assert_eq!(p.lines[1].link, None);
}
