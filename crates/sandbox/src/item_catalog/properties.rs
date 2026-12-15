pub(super) fn gem_name(gem: u8) -> String {
    if gem == 0 {
        return "None".into();
    }
    if gem == 255 {
        return "Empty".into();
    }
    let family = match gem / 10 {
        0 => "Phoenix",
        1 => "Dragon",
        2 => "Fury",
        3 => "Rainbow",
        4 => "Kylin",
        5 => "Violet",
        6 => "Moon",
        7 => "Tortoise",
        _ => return format!("Gem {gem}"),
    };
    let quality = match gem % 10 {
        1 => "Normal",
        2 => "Refined",
        3 => "Super",
        _ => return format!("Gem {gem}"),
    };
    format!("{quality} {family}")
}
pub(super) fn upgrade_key(kind: u32) -> u32 {
    let key = match kind / 1000 {
        421 | 500 => kind,
        _ => match kind / 100000 {
            4 => 444000 + kind % 1000,
            5 => 555000 + kind % 1000,
            _ => kind,
        },
    };
    key / 10 * 10
}
