use super::*;
const DATA:&[u8]=b"[Header]\nGroupAmount=2\nGroup1=Second.swf\nGroup2=First.swf\n[Group1]\nServerAmount=1\nServer1=Only\nServerName1=Wire\nIp1=192.0.2.1\nPort1=9958\n[Group2]\nServerAmount=0\n";
#[test]
fn game_override_is_explicit_and_requires_both_fields() {
    let text = String::from_utf8(DATA.to_vec()).unwrap();
    let add = |value: &str| text.replace("Port1=9958", &format!("Port1=9958\n{value}"));
    assert!(ServerCatalog::parse(add("GameIp1=127.0.0.1").as_bytes()).is_err());
    assert!(ServerCatalog::parse(add("GameIp1=127.0.0.1\nGamePort1=0").as_bytes()).is_err());
    let catalog =
        ServerCatalog::parse(add("GameIp1=127.0.0.1\nGamePort1=5816").as_bytes()).unwrap();
    assert_eq!(
        catalog.groups[0].servers[0].game_endpoint,
        Some(("127.0.0.1".into(), 5816))
    );
    assert_eq!(
        ServerCatalog::parse(DATA).unwrap().groups[0].servers[0].game_endpoint,
        None
    );
}
#[test]
fn catalog_keeps_authored_order_and_empty_groups() {
    let data = ServerCatalog::parse(DATA).unwrap();
    assert_eq!(data.groups[0].movie, "Second.swf");
    assert_eq!(data.groups[0].servers[0].wire_name, "Wire");
    assert!(data.groups[1].servers.is_empty());
}
#[test]
fn invalid_counts_duplicates_and_paths_fail_closed() {
    let original = String::from_utf8(DATA.to_vec()).unwrap();
    for bad in [
        original.replace("GroupAmount=2", "GroupAmount=129"),
        original.replace("Port1=9958", "Port1=0"),
        original.replace("Second.swf", "../Second.swf"),
        original.replace("ServerAmount=1", "ServerAmount=1\nServerAmount=2"),
    ] {
        assert!(ServerCatalog::parse(bad.as_bytes()).is_err());
    }
}
#[test]
fn display_names_decode_native_gbk_without_reordering_entries() {
    let source = String::from_utf8(DATA.to_vec())
        .unwrap()
        .replace("Server1=Only", "Server1=月光");
    let (bytes, _, errors) = encoding_rs::GBK.encode(&source);
    assert!(!errors);
    let catalog = ServerCatalog::parse(&bytes).unwrap();
    assert_eq!(catalog.groups[0].servers[0].name, "月光");
}
