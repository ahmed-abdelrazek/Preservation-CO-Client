use super::*;
fn message(kind: u8, link: u8, text: &str) -> Message {
    let mut bytes = answer(link, text, 127).unwrap();
    bytes[11] = kind;
    Message::decode(&bytes).unwrap()
}
#[test]
fn director_transfer_preserves_server_input_contract() {
    let mut c = Conversation::default();
    c.begin(10003, 3);
    c.receive(message(2, 19, "Master~Zen~Jean.")).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert_eq!(c.view.options, [(19, "Transfer leadership".to_string())]);
    c.reply(c.view.revision, 19, "").unwrap();
    let mut input = message(3, 21, "I'll~pass~you...");
    input.id = 15;
    c.receive(input).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert_eq!(
        c.view.input,
        Some((21, 15, "New guild leader's name".to_string()))
    );
    assert!(c.reply(c.view.revision, 21, "1234567890123456").is_err());
    c.reply(c.view.revision, 21, "NextLeader").unwrap();
}
#[test]
fn reward_only_reply_does_not_require_another_visible_page() {
    let mut state = Conversation::default();
    state.begin(30160, 3);
    assert!(state.view.visible && state.view.awaiting);
    state.receive(message(2, 4, "Exchange")).unwrap();
    state.receive(message(100, 255, "")).unwrap();
    let revision = state.view.revision;
    state.reply(revision, 4, "").unwrap();
    assert!(!state.view.visible);
    assert!(state.reply(revision, 4, "").is_err());
    state
        .receive(message(1, 255, "You need more ore."))
        .unwrap();
    state.receive(message(100, 255, "")).unwrap();
    assert!(state.view.visible && !state.view.awaiting);
    assert_eq!(state.view.text, "You need more ore.");
}
#[test]
fn original_string_table_has_count_at_twelve_and_three_trailing_bytes() {
    let mut bytes = vec![
        0x14, 0, 0xf0, 7, 0, 0, 0, 0, 0, 0, 0xff, 1, 1, 3, b'H', b'i', b'!', 0, 0, 0,
    ];
    let value = Message::decode(&bytes).unwrap();
    assert_eq!(value.strings, ["Hi!"]);
    assert_eq!(value.raw, bytes);
    for end in 0..bytes.len() {
        assert!(Message::decode(&bytes[..end]).is_err());
    }
    bytes[13] = 255;
    assert!(Message::decode(&bytes).is_err());
    assert_eq!(
        contact(123).unwrap(),
        [16, 0, 0xef, 7, 123, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    );
    assert!(contact(0).is_err());
    assert_eq!(
        answer(255, "", 0).unwrap(),
        [16, 0, 0xf0, 7, 0, 0, 0, 0, 0, 0, 255, 101, 0, 0, 0, 0]
    );
}
#[test]
fn native_input_limit_counts_encoded_bytes_and_rejects_controls() {
    assert!(answer(1, &"x".repeat(127), 127).is_ok());
    assert!(answer(1, &"x".repeat(128), 128).is_err());
    assert!(answer(1, "中文", 3).is_err());
    assert!(answer(1, "中文", 4).is_ok());
    assert!(answer(1, "\n", 127).is_err());
    assert!(answer(1, "😀", 127).is_err());
    assert_eq!(
        Message::decode(&answer(1, "name", 10).unwrap())
            .unwrap()
            .strings,
        ["name"]
    );
}
#[test]
fn pages_publish_atomically_and_reject_stale_or_unoffered_choices() {
    let mut state = Conversation::default();
    state.begin(10080, 3);
    let first = state.view.revision;
    state.receive(message(1, 255, "Hello~there")).unwrap();
    state.receive(message(2, 7, "Continue")).unwrap();
    assert!(state.view.awaiting);
    assert!(state.reply(first, 7, "").is_err());
    state.receive(message(100, 255, "")).unwrap();
    let rev = state.view.revision;
    assert_eq!(state.view.text, "Hello~there");
    assert_eq!(state.view.epoch, 3);
    assert!(state.reply(first, 7, "").is_err());
    assert!(state.reply(rev, 8, "").is_err());
    state.reply(rev, 7, "").unwrap();
    assert!(state.view.awaiting);
    assert!(state.reply(rev, 7, "").is_err());
    state.cancel(state.view.revision).unwrap();
    state.receive(message(1, 255, "Late")).unwrap();
    state.receive(message(100, 255, "")).unwrap();
    assert!(!state.view.visible);
}
#[test]
fn server_service_pages_keep_their_links_input_limits_and_scope() {
    use crate::dialog::services::Service;
    let mut c = Conversation::default();
    for (service, prompt, option, expected) in [
        (
            Service::HillSeal,
            "Are you sure you want to open the seal and call the mountain boy?",
            "Yeah.",
            "Summon HillSpirit",
        ),
        (
            Service::Rebirth,
            "Will you be willing to be reborn as a soldier, with cyclones and blood and new XP-skilled iron cloths?",
            "I~do.",
            "Choose Warrior",
        ),
        (
            Service::Trojan,
            "The career of warriors is a battle warrior, and the advantages of life are more obvious. What, promotion? If you have notlearned the xp skills, you can now study.",
            "Promotion",
            "Promote to VeteranTrojan",
        ),
        (
            Service::Trojan,
            "Congratulations, Your Excellency, who is now a warrior of all ages, and as long as you continue to work, you will achieve agreat deal.",
            "Thank~you.",
            "Thank~you.",
        ),
        (
            Service::Trojan,
            "The promotion to the battle warrior requires strength. 60 Above, smart. 25 Above, physical. 25 You have to do more than that ifyou don't meet your demands.",
            "Got~it.",
            "Got~it.",
        ),
        (
            Service::Pole,
            "What can I do for you?",
            "Fix~the~dragon~pole.",
            "Set repair budget",
        ),
        (
            Service::Training,
            "The practice of working in it can be done without the use of weapons and equipment, not even the use of power.",
            "So~good,~I~went.",
            "Pay 1,000 silver and enter",
        ),
        (
            Service::House,
            "Do you want to buy a house? Just spend it again. 30 It's all right to have a home of its own.",
            "I'll~buy.",
            "Buy house",
        ),
        (
            Service::House,
            "The upgrade to a level II house requires an upgrade certificate for a level II house and pays half a million taels.",
            "I'm~ready.",
            "Upgrade house",
        ),
    ] {
        for scoped in [true, false] {
            c.begin(5, 1);
            if scoped {
                c.service = Some(service);
            }
            for part in prompt.as_bytes().chunks(75) {
                c.receive(message(1, 0, std::str::from_utf8(part).unwrap()))
                    .unwrap();
            }
            c.receive(message(2, 27, option)).unwrap();
            c.receive(message(100, 255, "")).unwrap();
            if matches!(service, Service::Trojan) {
                assert_eq!(c.view.text.contains("VeteranTrojan"), scoped);
            }
            assert_eq!(
                c.view.options,
                [(27, if scoped { expected } else { option }.to_string())]
            );
            assert!(c.reply(c.view.revision, 0, "").is_err());
            c.reply(c.view.revision, 27, "").unwrap();
        }
    }
    c.begin(12, 1);
    c.service = Some(Service::Pole);
    c.receive(message(1, 0, "How much will you pay to fix it?"))
        .unwrap();
    let mut input = message(3, 7, "Repairs");
    input.id = 10;
    c.receive(input).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert_eq!(c.view.input, Some((7, 10, "Guild silver".into())));
    assert!(c.reply(c.view.revision, 7, "12345678901").is_err());
    c.reply(c.view.revision, 7, "1000").unwrap();
}

#[test]
fn gate_contact_waits_for_an_actual_page_and_expires_only_if_unanswered() {
    use std::time::{Duration, Instant};
    let now = Instant::now();
    let mut c = Conversation::default();
    c.begin(105145, 0);
    let gate = crate::packet::NpcInfo::fixture(105145, 163, 210, 251, 26);
    c.begin_gate(now, &gate);
    assert!(!c.view.visible);
    assert!(!c.gate_unanswered(now + Duration::from_secs(2)));
    assert!(c.gate_unanswered(now + Duration::from_secs(3)));
    assert!(!c.gate_unanswered(now + Duration::from_secs(4)));
    c.begin(105145, 0);
    c.begin_gate(now, &gate);
    c.receive(message(1, 0, "Do you want to close the gate?"))
        .unwrap();
    assert!(!c.gate_unanswered(now + Duration::from_secs(4)));
    c.receive(message(2, 3, "Yeah.")).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert!(c.view.visible);
    assert_eq!(c.view.options, [(3, "Close the gate".to_string())]);
    assert!(!c.gate_unanswered(now + Duration::from_secs(9)));
    let revision = c.view.revision;
    c.gate_update(105151, 223, 177, 277);
    c.gate_update(105145, 163, 210, 251);
    assert_eq!(c.view.revision, revision);
    c.gate_update(105145, 163, 210, 241);
    assert!(!c.view.visible);
    assert!(c.reply(revision, 3, "").is_err());
    c.begin(105145, 0);
    c.begin_gate(now, &gate);
    c.gate_update(105199, 163, 210, 251);
    assert!(!c.gate_unanswered(now + Duration::from_secs(10)));
}
#[test]
fn gate_entry_and_rotation_use_different_server_links() {
    let mut c = Conversation::default();
    c.begin(105151, 0);
    c.begin_gate(
        std::time::Instant::now(),
        &crate::packet::NpcInfo::fixture(105151, 223, 177, 277, 26),
    );
    c.receive(message(1, 0, "Are you going to join the gang?"))
        .unwrap();
    for (link, label) in [
        (0, "Yeah."),
        (1, "Open~the~gate."),
        (255, "No,~I'm~just~passing~by."),
    ] {
        c.receive(message(2, link, label)).unwrap();
    }
    c.receive(message(100, 255, "")).unwrap();
    assert_eq!(
        c.view.options,
        [
            (0, "Enter the guild grounds".into()),
            (1, "Open the gate".into()),
            (255, "Cancel".into())
        ]
    );
    c.reply(c.view.revision, 1, "").unwrap();
}
#[test]
fn repair_cost_only_appears_for_the_offered_gate_action() {
    let mut state = Conversation::default();
    for gate in [true, false] {
        state.begin(42, 1);
        if gate {
            state.begin_gate(
                std::time::Instant::now(),
                &crate::packet::NpcInfo::fixture(42, 163, 210, 241, 26),
            );
        }
        state
            .receive(message(
                1,
                0,
                "The gate has been damaged. Do you want to fix it?",
            ))
            .unwrap();
        state.receive(message(2, 3, "Yeah.")).unwrap();
        state.receive(message(100, 255, "")).unwrap();
        assert_eq!(state.view.options[0].1.contains("100,000"), gate);
        state.reply(state.view.revision, 3, "").unwrap();
    }
}
#[test]
fn delivery_label_preserves_the_offered_link() {
    let mut state = Conversation::default();
    state.begin(30112, 0);
    state
        .receive(message(2, 0, "Can~not~open~message"))
        .unwrap();
    state.receive(message(100, 255, "")).unwrap();
    assert_eq!(
        state.view.options,
        vec![(0, "Deliver the sealed message".to_owned())]
    );
    state.reply(state.view.revision, 0, "").unwrap();
}
#[test]
fn donation_and_rebirth_choices_retain_server_links() {
    for (npc, raw, label) in [
        (30112, "Get~the~weapons.", "Supply a blade (levels 15–20)"),
        (
            30112,
            "I'm~willing~to~contribute.",
            "Give the blade for 32,000 EXP",
        ),
        (300500, "I~want~to~be~reborn.", "Show rebirth options"),
        (300500, "God~bless~the~reincarnation", "Blessed rebirth"),
        (
            300500,
            "You'll~have~to~pay~for~the~reincarnation.",
            "Start blessed rebirth",
        ),
        (30113, "Get~the~weapons.", "Get~the~weapons."),
    ] {
        let mut state = Conversation::default();
        state.begin(npc, 0);
        state.receive(message(2, 7, raw)).unwrap();
        state.receive(message(100, 255, "")).unwrap();
        assert_eq!(state.view.options, vec![(7, label.to_owned())]);
        state.reply(state.view.revision, 7, "").unwrap();
    }
}
#[test]
fn malformed_and_oversized_pages_are_bounded() {
    let mut state = Conversation::default();
    state.begin(1, 0);
    for i in 0..32 {
        state.receive(message(2, i, "Choice")).unwrap();
    }
    assert!(state.receive(message(2, 32, "Too many")).is_err());
    let mut bytes = answer(1, "hi", 127).unwrap();
    bytes[14] = 0;
    assert!(Message::decode(&bytes).is_err());
}
