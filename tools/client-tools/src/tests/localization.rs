use super::*;
#[test]
fn strict_gbk() {
    assert_eq!(
        decode(&unhex("D4D3BBF5B5EAC0CFB0E5").unwrap()).unwrap(),
        "杂货店老板"
    );
    assert!(decode(&[0x81]).is_err());
    assert!(unhex("A").is_err());
}
#[test]
fn protects_codes() {
    let input = "你好%user_name，获得%d件，坐标86,78，\\t奖励";
    let spans = pieces(input);
    assert_eq!(
        spans.iter().map(|p| p.0.as_str()).collect::<String>(),
        input
    );
    assert_eq!(
        spans
            .iter()
            .filter(|p| p.1)
            .map(|p| p.0.as_str())
            .collect::<Vec<_>>(),
        ["%user_name", "%d", "86,78", "\\t"]
    );
}
#[test]
fn format_validation_distinguishes_punctuation_and_variables() {
    assert_eq!(
        format_codes("%s defeated %s. %I64d %04u %d.%d %user_name %%"),
        ["%s", "%s", "%I64d", "%04u", "%d", "%d", "%user_name", "%%"]
    );
    assert_eq!(format_codes("50%% durability"), ["%%"]);
    assert_ne!(format_codes("%s %d"), format_codes("%d %s"));
    assert_ne!(format_codes("plain"), format_codes("plain %s"));
}
#[test]
fn links_and_input() {
    let row = Row {
        table: "cq_action".into(),
        id: 1,
        hex: String::new(),
        text: "知道了。 1510".into(),
        fields: vec![0, 0, 102, 0],
    };
    assert_eq!(body(&row).unwrap().2, " 1510");
    let invalid = Row {
        text: "知道了。 execute".into(),
        ..row
    };
    assert!(body(&invalid).is_err());
}
#[test]
fn split_without_losing_words() {
    let text = "A long sentence with %user_name and words.";
    assert_eq!(chunks(text, 18).unwrap().join(" "), text);
    assert!(chunks("%averylongprotectedtoken", 5).is_err());
}
#[test]
fn missing_translation_is_fatal() {
    assert!(translate("中文", &BTreeMap::new()).is_err());
    assert!(ascii("未翻译").is_err());
    assert!(short_name("The Warehouse Supervisor").len() <= 15);
}
#[test]
fn patch_preserves_quest_flow_and_rejects_modified_plan() {
    let root = std::env::temp_dir().join(format!(
        "english-fixture-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(root.join("assets/5065/ini")).unwrap();
    fs::create_dir_all(root.join("tools/localization")).unwrap();
    fs::create_dir_all(root.join("plan")).unwrap();
    let mut monster = b"[WrongSharedModelName]\r\nTypeID=104,105\r\n".to_vec();
    sandbox_data::dat::encrypt(&mut monster, 0);
    fs::write(root.join("assets/5065/ini/Monster.dat"), monster).unwrap();
    fs::write(root.join("assets/5065/ini/StrRes.ini"), "1=English\r\n").unwrap();
    fs::write(
        root.join("tools/localization/system-english.ini"),
        "STR_TEST=Hello %s\n",
    )
    .unwrap();
    let make_row = |id, text: &str, fields| Row {
        table: "cq_action".into(),
        id,
        hex: hex(&GBK.encode(text).0),
        text: text.into(),
        fields,
    };
    let mut plan = Plan {
        schema: 1,
        rows: vec![
            make_row(10, "中文", vec![20, 30, 101, 123]),
            make_row(20, "知道了。 0", vec![0, 0, 102, 0]),
        ],
        resources: vec![
            Resource {
                name: "Cn_Res.ini".into(),
                sha256: "0".repeat(64),
                text: "STR_TEST=你好%s\r\n".into(),
            },
            Resource {
                name: "StrRes.ini".into(),
                sha256: "0".repeat(64),
                text: "1=English\r\n".into(),
            },
        ],
    };
    plan.rows.push(Row {
        table: "cq_monstertype".into(),
        id: 99,
        hex: hex(&GBK.encode("雉鸡").0),
        text: "雉鸡".into(),
        fields: vec![105],
    });
    fs::write(root.join("tools/localization/monster-names.json"),serde_json::to_vec(&serde_json::json!([{
            "id":99,"original_name":"雉鸡","name":"Pheasant","score":150,"evidence":"Same map and region",
            "reference_ids":[1],"maps":[1002],"exact_regions":1,"overlapping_regions":1,"lookface":105,"level":1,"life":33
        }])).unwrap()).unwrap();
    fs::write(
        root.join("plan/plan.json"),
        serde_json::to_vec(&plan).unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("plan/translations.json"),
        serde_json::to_vec(&BTreeMap::from([
            ("中文", "A complete sentence. ".repeat(12)),
            ("知道了。", "Understood.".into()),
        ]))
        .unwrap(),
    )
    .unwrap();
    let args = |name: &str| {
        vec![
            root.clone().into_os_string(),
            root.join("plan").into_os_string(),
            root.join(name).into_os_string(),
        ]
    };
    build(&args("patch")).unwrap();
    let sql = fs::read_to_string(root.join("patch/patch.sql")).unwrap();
    assert!(sql.contains("WHERE id=10 AND HEX(param)='D6D0CEC4' AND id_next=20 AND id_nextfail=30 AND type=101 AND data=123"));
    assert!(sql.contains("id_next=1020"));
    assert!(sql.contains("VALUES (1020,20,30,101,123,0x"));
    assert!(sql.contains(&format!("param=0x{} WHERE id=20", hex(b"Understood. 0"))));
    assert!(sql.contains(&format!("name=0x{} WHERE id=99", hex(b"Pheasant"))));
    assert!(!sql.contains("WrongSharedModelName"));
    // A supplement must not retry rows already translated by a prior patch.
    fs::write(
        root.join("tools/localization/entity-english.json"),
        "{\"雕像\":\"Statue\"}",
    )
    .unwrap();
    plan.rows.push(make_row(30, "雕像 1 2", vec![0, 0, 403, 0]));
    plan.rows.push(make_row(31, "雕像 1 2", vec![0, 0, 403, 0]));
    fs::write(
        root.join("plan/plan.json"),
        serde_json::to_vec(&plan).unwrap(),
    )
    .unwrap();
    fs::create_dir(root.join("applied")).unwrap();
    fs::write(
        root.join("applied/changes.json"),
        serde_json::to_vec(&vec![Change {
            table: "cq_action".into(),
            id: 30,
            before: "雕像 1 2".into(),
            after: "Statue 1 2".into(),
        }])
        .unwrap(),
    )
    .unwrap();
    events(&[
        root.clone().into_os_string(),
        root.join("plan").into_os_string(),
        root.join("applied").into_os_string(),
        root.join("events").into_os_string(),
    ])
    .unwrap();
    let supplement = fs::read_to_string(root.join("events/patch.sql")).unwrap();
    assert!(supplement.contains("WHERE id=31 "));
    assert!(!supplement.contains("WHERE id=30 "));
    assert!(!root.join("events/Cn_Res.ini").exists());
    plan.rows[0].table = "cq_user; DROP TABLE account".into();
    fs::write(
        root.join("plan/plan.json"),
        serde_json::to_vec(&plan).unwrap(),
    )
    .unwrap();
    assert!(build(&args("invalid")).is_err());
    assert!(!root.join("invalid").exists());
    fs::remove_dir_all(root).unwrap();
}
