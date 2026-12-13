use super::*;

#[test]
fn virtual_paths_are_platform_independent() {
    let path = VirtualPath::try_from("data\\Map\\map\\map1002.DMap").unwrap();
    assert_eq!(path.as_str(), "data/Map/map/map1002.DMap");
}

#[test]
fn virtual_paths_cannot_escape_the_content_root() {
    assert!(VirtualPath::try_from("../Server.dat").is_err());
    assert!(VirtualPath::try_from("data//map.dmap").is_err());
    assert!(VirtualPath::try_from("/data/map.dmap").is_err());
}
