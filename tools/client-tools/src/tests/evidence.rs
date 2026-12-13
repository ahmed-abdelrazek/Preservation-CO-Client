use super::*;
use serde_json::json;
#[test]
fn error_json_is_not_success_even_if_the_process_exited_zero() {
    for value in [
        json!({"error":"Analysis failed"}),
        json!({"code":"invalid_request"}),
        json!({"ok":false}),
        json!([]),
    ] {
        assert!(validate(&value).is_err());
    }
    assert!(validate(&json!({"evidence_id":"ev_example","normalized_result":{}})).is_ok());
}
