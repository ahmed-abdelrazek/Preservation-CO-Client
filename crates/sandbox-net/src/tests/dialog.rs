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
    assert!(!state.view.visible && state.view.awaiting);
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
fn silent_contact_expires_without_publishing_partial_or_late_dialogs() {
    let mut c = Conversation::default();
    c.begin(10080, 3);
    let start = c.contact_started.unwrap();
    assert!(!c.view.visible);
    assert!(!c.expire_contact(start + std::time::Duration::from_secs(3)));
    c.receive(message(1, 255, "Partial")).unwrap();
    assert!(!c.view.visible);
    assert!(c.expire_contact(start + std::time::Duration::from_secs(8)));
    c.receive(message(100, 255, "")).unwrap();
    assert!(!c.view.visible && !c.view.awaiting && c.view.text.is_empty());
}
#[test]
fn empty_finish_or_portrait_alone_never_opens_a_dialog() {
    let mut c = Conversation::default();
    for portrait in [false, true] {
        c.begin(10080, 3);
        if portrait {
            c.receive(message(4, 0, "")).unwrap();
        }
        c.receive(message(100, 255, "")).unwrap();
        assert!(!c.view.visible && !c.view.awaiting);
    }
}
#[test]
fn alternate_choice_uses_the_offered_link_and_normal_reply() {
    let mut c = Conversation::default();
    c.begin(10080, 1);
    let mut bytes = message(5, 7, "Another~page").raw;
    bytes[8..10].copy_from_slice(&1234u16.to_le_bytes());
    c.receive(Message::decode(&bytes).unwrap()).unwrap();
    assert!(!c.view.visible);
    c.receive(message(100, 255, "")).unwrap();
    assert!(c.view.visible);
    assert_eq!(c.view.options, [(7, "Another~page".to_owned())]);
    assert!(c.view.input.is_none());
    let revision = c.view.revision;
    assert!(c.reply(revision, 8, "").is_err());
    let reply = c.reply(revision, 7, "").unwrap();
    assert_eq!(&reply[8..13], &[0, 0, 7, 101, 0]);
    assert!(!c.view.visible);
    assert!(c.reply(revision, 7, "").is_err());
}
#[test]
fn pages_publish_atomically_and_reject_stale_or_unoffered_choices() {
    let mut state = Conversation::default();
    state.begin(10080, 3);
    let first = state.view.revision;
    state.receive(message(1, 255, "Hello~there")).unwrap();
    state.receive(message(2, 7, "Continue")).unwrap();
    assert!(!state.view.visible && state.view.awaiting);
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
fn yuda_build_selection_preserves_the_servers_confirmation_links() {
    let mut c = Conversation::default();
    c.begin(3600, 1);
    c.service = Some(crate::dialog::services::Service::Yuda);
    c.receive(message(1,0,"There is also an opportunity to change the shape of the reincarnation. What is your choice?")).unwrap();
    c.receive(message(2, 3, "I'd~like~to~pick~a~small~size."))
        .unwrap();
    c.receive(message(2, 8, "I'd~like~to~pick~the~broad."))
        .unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert_eq!(
        c.view.options,
        [
            (3, "Confirm small build".into()),
            (8, "Confirm large build".into())
        ]
    );
    let revision = c.view.revision;
    assert!(c.reply(revision, 0, "").is_err());
    assert_eq!(c.reply(revision, 8, "").unwrap()[10], 8);
    assert!(c.reply(revision, 8, "").is_err());
}

#[test]
fn redleaf_reports_only_valid_server_counters() {
    use crate::dialog::services::Service;
    for value in ["12345", "-1", "40001", "%iter_var_data6"] {
        let text = format!(
            "40,000 dead souls have collapsed. {value} Joe, you're the one who's got a lot of trouble."
        );
        let mut page = Snapshot {
            text: text.clone(),
            ..Default::default()
        };
        Service::RedLeaf.describe(&mut page);
        if value == "12345" {
            assert!(page.text.contains("27655 more"));
        } else {
            assert_eq!(page.text, text);
        }
    }
}

#[test]
fn smokey_progress_uses_only_known_server_reports() {
    use crate::dialog::services::Service;
    for step in 1..=8 {
        let remaining = (9 - step) * 2400;
        let mut page = Snapshot {
            text: format!(
                "The blood of the demon has been lost. {} It's all that's left. {remaining} I know him.",
                step * 2400
            ),
            ..Default::default()
        };
        Service::Smokey.describe(&mut page);
        assert!(page.text.contains(&format!("{step} of 9 rounds")));
        assert!(page.text.contains("(93, 552), (305, 686)"));
        assert!(page.text.ends_with("(996, 693)"));
        assert!(page.text.contains(&remaining.to_string()));
    }
    let original =
        "The blood of the demon has been lost. 2400 It's all that's left. 12000 I know him.";
    let mut page = Snapshot {
        text: original.into(),
        ..Default::default()
    };
    Service::Smokey.describe(&mut page);
    assert_eq!(page.text, original);
}

#[test]
fn server_service_pages_keep_their_links_input_limits_and_scope() {
    use crate::dialog::services::Service;
    let mut c = Conversation::default();
    for (service, prompt, option, expected) in [
        (
            Service::FlyingHead,
            "I've told Redleaf your story, and I'm sure it'll help your experience.",
            "Thank~you~very~much.",
            "Hand over three items",
        ),
        (
            Service::Yuda,
            "It's the opposite. You've done your best. You can be reborn now.",
            "I'm~willing~to~be~reborn.",
            "Review second rebirth",
        ),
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
            Service::Director,
            "Well, it's not easy to get through this, and it's good for everyone. Which gang do you want to break up with?",
            "Think~about~it.",
            "Cancel",
        ),
        (
            Service::Director,
            "A good three gang, with a coalition gang working together, will help the gang develop, but the alliance will require two gangleaders!",
            "Ready.",
            "Form alliance",
        ),
        (
            Service::Director,
            "If we don't all work together, then it's no big deal. It's no shame we're dissolving the gang.",
            "Think~about~it.",
            "Cancel",
        ),
        (
            Service::Pole,
            "What can I do for you?",
            "Fix~the~dragon~pole.",
            "Set repair budget",
        ),
        (
            Service::Pole,
            "I'm sorry, but you can't fix the dragon poles now. Only the masters who took over the gang ring can use gang funds to do therepairs.",
            "Oh,~I~know.",
            "Close",
        ),
        (
            Service::Training,
            "The practice of working in it can be done without the use of weapons and equipment, not even the use of power.",
            "So~good,~I~went.",
            "Pay 1,000 silver and enter",
        ),
        (
            Service::Lottery,
            "If you have faith in your own luck",
            "I'm~going~to~take~the~lottery.",
            "Pay 27 CPs and enter",
        ),
        (
            Service::Lottery,
            "Did you ever leave the venue without a prize?",
            "That's~great.",
            "Return to the lottery",
        ),
        (
            Service::LotteryHall,
            "You haven't taken the prize yet, are you going out?",
            "Yeah,~bye.",
            "Leave without opening a box",
        ),
        (
            Service::PrizeBox,
            "Your backpack space is not enough, so if you win the prize, you may not get the prize!",
            "Well,~you're~a~real~bitch.",
            "OK",
        ),
        (
            Service::Trial("Clean up the smugness.", "CleansingDevil"),
            "There's a flow of light in the oven.",
            "Clean~up~the~smugness.",
            "Summon CleansingDevil",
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
fn weekly_guild_reward_uses_the_spawn_and_offered_link() {
    let mut officer = crate::packet::NpcInfo::fixture(104839, 44, 60, 8160, 2);
    officer.sort = 1;
    let mut c = Conversation::default();
    let offer = "The income per week is as follows: 3000 You can receive it from the owner from Monday to Friday.";
    for (map, face, expected) in [
        (1002, 8160, "I'm~gonna~get~it."),
        (1038, 8150, "I'm~gonna~get~it."),
        (1038, 8160, "Claim 3,000 CPs"),
    ] {
        officer.lookface = face;
        c.begin(officer.identity, 1);
        c.begin_service(map, &officer);
        c.receive(message(1, 0, offer)).unwrap();
        c.receive(message(2, 31, "I'm~gonna~get~it.")).unwrap();
        c.receive(message(100, 255, "")).unwrap();
        assert_eq!(c.view.options, [(31, expected.to_owned())]);
        assert!(c.reply(c.view.revision, 0, "").is_err());
        c.reply(c.view.revision, 31, "").unwrap();
    }
    c.receive(message(1, 0, "You can come back next week."))
        .unwrap();
    c.receive(message(2, 255, "What~a~shame.")).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert_eq!(c.view.options, [(255, "Close".to_owned())]);
    assert!(c.reply(c.view.revision, 31, "").is_err());
}

#[test]
fn pole_capture_invalidates_the_previous_guilds_repair_offer() {
    let mut c = Conversation::default();
    let mut pole = crate::packet::NpcInfo::fixture(104803, 84, 99, 1137, 10);
    pole.sort = 17;
    pole.name = Some("LabAlpha".into());
    c.begin(pole.identity, 1);
    c.begin_service(1038, &pole);
    let mut input = message(3, 7, "Repairs");
    input.id = 10;
    c.receive(input).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    let revision = c.view.revision;
    c.pole_update(&pole);
    assert_eq!(c.view.revision, revision);
    assert!(c.view.visible);
    pole.name = Some("LabBeta".into());
    c.pole_update(&pole);
    assert!(!c.view.visible);
    assert!(c.reply(revision, 7, "12000").is_err());
    c.receive(message(100, 255, "")).unwrap();
    assert!(!c.view.visible);
}

#[test]
fn gate_despawn_discards_both_open_and_partially_received_repairs() {
    let gate = crate::packet::NpcInfo::fixture(105145, 163, 210, 251, 26);
    for finished in [false, true] {
        let mut c = Conversation::default();
        c.begin(gate.identity, 1);
        c.begin_gate(std::time::Instant::now(), &gate);
        c.receive(message(2, 3, "Repair")).unwrap();
        if finished {
            c.receive(message(100, 255, "")).unwrap();
        }
        let revision = c.view.revision;
        c.forget_npc(105151);
        assert_eq!(c.view.revision, revision);
        assert_eq!(c.view.visible, finished);
        c.forget_npc(gate.identity);
        assert_ne!(c.view.revision, revision);
        c.receive(message(100, 255, "")).unwrap();
        assert!(!c.view.visible && !c.view.awaiting);
        assert!(c.reply(revision, 3, "").is_err());
    }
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
    assert!(!c.expire_contact(now + Duration::from_secs(2)));
    assert!(c.expire_contact(now + Duration::from_secs(3)));
    assert!(!c.expire_contact(now + Duration::from_secs(4)));
    c.begin(105145, 0);
    c.begin_gate(now, &gate);
    c.receive(message(1, 0, "Do you want to close the gate?"))
        .unwrap();
    assert!(!c.expire_contact(now + Duration::from_secs(4)));
    c.receive(message(2, 3, "Yeah.")).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert!(c.view.visible);
    assert_eq!(c.view.options, [(3, "Close the gate".to_string())]);
    assert!(!c.expire_contact(now + Duration::from_secs(9)));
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
    assert!(!c.expire_contact(now + Duration::from_secs(10)));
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
fn english_gate_prompt_keeps_the_charge_and_original_link() {
    let mut c = Conversation::default();
    c.begin(42, 1);
    c.begin_gate(
        std::time::Instant::now(),
        &crate::packet::NpcInfo::fixture(42, 163, 210, 241, 26),
    );
    c.receive(message(1, 0, "Would~you~like~to~repair~the~damaged~gate?"))
        .unwrap();
    c.receive(message(2, 17, "Yes.")).unwrap();
    c.receive(message(2, 255, "No.")).unwrap();
    c.receive(message(100, 255, "")).unwrap();
    assert!(c.view.options[0].1.contains("100,000"));
    assert_eq!(c.view.options[1].1, "No.");
    assert_eq!(c.reply(c.view.revision, 17, "").unwrap()[10], 17);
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
