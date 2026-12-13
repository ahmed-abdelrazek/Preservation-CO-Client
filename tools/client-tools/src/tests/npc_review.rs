use super::*;
#[test]
fn sql_rows_keep_quoted_bytes_hex_null_and_multiple_tuples() {
    let data=b"CREATE TABLE `npc` (\n `id` int,\n `name` blob,\n `x` int\n);\nINSERT INTO `npc` VALUES (1,'a,b)\\\'c',001),(2,0xCEDE,2),(3,NULL,3);";
    let r = catalog(data, "npc").unwrap();
    assert_eq!(n(&r[0], "x").unwrap(), 1);
    assert_eq!(r[0]["name"], Value::Bytes(b"a,b)'c".to_vec()));
    assert_eq!(r[1]["name"], Value::Bytes(vec![0xce, 0xde]));
    assert_eq!(r[2]["name"], Value::Null);
    assert!(tuples(b"(1,'broken)").is_err());
    assert!(tuples(b"(1,2);ignored").is_err());
}
#[test]
fn later_relocation_cannot_override_primary_and_id_reuse_is_rejected() {
    let original = Npc {
        id: 44,
        name: "Warehouseman".into(),
        look: 87,
        map: 1036,
        x: 263,
        y: 241,
        kind: 3,
    };
    let mut primary = original.clone();
    primary.x = 182;
    primary.y = 180;
    let mut later = original.clone();
    later.x = 300;
    let row = serde_json::json!({"redux":[primary],"older":[],"later5721":[later]});
    assert_eq!(choose(&row, &original).unwrap().unwrap().0.x, 182);
    let mut reused = original.clone();
    reused.look = 417;
    let row = serde_json::json!({"redux":[reused],"older":[],"later5721":[]});
    assert!(choose(&row, &original).unwrap().is_none());
}
#[test]
fn uncorroborated_later_only_npc_is_not_imported() {
    let npc = Npc {
        id: 1550,
        name: "native".into(),
        look: 140,
        map: 1036,
        x: 263,
        y: 249,
        kind: 2,
    };
    let row = serde_json::json!({"redux":[],"older":[],"later5721":[npc]});
    assert!(choose(&row, &npc).unwrap().is_none());
    let row = serde_json::json!({"redux":[],"older":[npc],"later5721":[npc]});
    assert!(choose(&row, &npc).unwrap().is_some());
}
