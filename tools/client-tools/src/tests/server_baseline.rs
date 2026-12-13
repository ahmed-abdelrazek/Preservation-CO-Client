use super::*;
#[test]
fn refresh_retains_only_matching_live_map_and_npc_metadata() {
    let fingerprint = (5, "rows".into(), "schema".into());
    let previous = serde_json::json!({"tables":{"cq_npc":fingerprint},"assets":[{"path":"map/map/street.DMap","bytes":12,"sha256":"verified"}]});
    let mut snapshot = serde_json::json!({"assets":previous["assets"]});
    verify_refresh_metadata(&previous, &snapshot, &fingerprint).unwrap();
    snapshot["assets"][0]["sha256"] = "changed".into();
    assert!(verify_refresh_metadata(&previous, &snapshot, &fingerprint).is_err());
    snapshot["assets"] = previous["assets"].clone();
    assert!(
        verify_refresh_metadata(&previous, &snapshot, &(6, "rows".into(), "schema".into()))
            .is_err()
    );
    snapshot["assets"] = serde_json::Value::Null;
    assert!(verify_refresh_metadata(&previous, &snapshot, &fingerprint).is_err());
}
#[test]
fn native_string_bytes_survive_ascii_sql_conversion() {
    let bytes = b"-- it's a comment\nINSERT INTO t VALUES ('English', '\xCE\xDE\\n\\\'\\\\');\n";
    assert_eq!(
        ascii_sql(bytes).unwrap(),
        b"-- it's a comment\nINSERT INTO t VALUES ('English', 0xCEDE0A275C);\n"
    );
    assert!(ascii_sql(b"INSERT INTO t VALUES ('unfinished").is_err());
}
#[test]
fn ddl_defaults_and_ascii_escapes_are_preserved() {
    assert_eq!(
        ascii_sql(b"CREATE TABLE t (mate CHAR(15) DEFAULT '\xCE\xDE');").unwrap(),
        b"CREATE TABLE t (mate CHAR(15) DEFAULT 0xCEDE);"
    );
    let text = b"INSERT INTO t VALUES ('King\\'sGuard','A\\\\B','line\\nnext');";
    assert_eq!(ascii_sql(text).unwrap(), text);
}
