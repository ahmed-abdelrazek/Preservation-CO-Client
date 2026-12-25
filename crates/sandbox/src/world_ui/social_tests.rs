use super::social_panels::*;
use super::*;
use crate::enums::world_ui::TargetPick;

#[test]
fn booth_hawk_uses_the_active_wire_encoding() {
    use sandbox_net::profile::TextEncoding;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(&mut assets, std::env::temp_dir().join("hawk_encoding.ini")).unwrap();
    for (encoding, message, accepted) in [
        (TextEncoding::Gbk, "a".repeat(64), true),
        (TextEncoding::Gbk, "卖".repeat(33), false),
        (TextEncoding::Gbk, "مرحبا🌟".into(), false),
        (TextEncoding::Utf8, "مرحبا🌟".into(), true),
        (TextEncoding::Utf8, "卖".repeat(64), true),
        (TextEncoding::Utf8, "🌟".repeat(49), false),
    ] {
        view.text_encoding = encoding;
        view.social_ui.booth_hawk_input = message.clone();
        let result = view.handle_social_action(Action::BoothHawkSubmit);
        if accepted {
            assert!(
                matches!(result, Command::SendChat { channel: 2104, message: sent, .. } if sent == message)
            );
        } else {
            assert!(matches!(result, Command::Notice(_)));
        }
    }
}

#[test]
fn footer_social_buttons_select_channels_manage_names_and_confirm_broadcasts() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let Ok(mut view) = View::load(&mut assets, std::env::temp_dir().join("social_ui_test.ini"))
    else {
        return;
    };
    let buttons = view.buttons();
    assert!(buttons.iter().any(|(a, _, _)| *a == Action::Settings));
    assert!(buttons.iter().any(|(a, _, _)| *a == Action::Friends));
    assert!(buttons.iter().any(|(a, _, _)| *a == Action::Guild));
    assert!(buttons.iter().any(|(a, _, _)| *a == Action::Team));
    assert!(buttons.iter().any(|(a, _, _)| *a == Action::Trade));
    assert!(buttons.iter().any(|(a, _, _)| *a == Action::Messages));

    view.handle_social_action(Action::Friends);
    assert_eq!(view.panel, Some(Panel::Friends));
    view.handle_social_action(Action::Guild);
    assert_eq!(view.panel, Some(Panel::Guild));
    view.handle_social_action(Action::Team);
    assert_eq!(view.panel, Some(Panel::Team));
    assert!(matches!(
        view.handle_social_action(Action::Messages),
        Command::Board {
            action: 2,
            channel: 2201,
            ..
        }
    ));
    assert_eq!(view.panel, Some(Panel::Messages));
    use communication::Control as C;
    view.communication_action(C::Category(3));
    view.communication_action(C::Compose);
    view.handle_social_text("Test");
    assert!(matches!(view.accept(),Command::SendChat{channel:2204,message,..} if message=="Test"));
    view.open_whisper("First");
    view.handle_social_text("draft");
    view.open_whisper("Second");
    view.communication_action(C::Emote(2));
    assert!(
        matches!(view.accept(),Command::SendChat{channel:2001,recipient,message} if recipient=="Second" && message=="#02")
    );
    view.open_whisper("First");
    assert_eq!(view.social_ui.whisper_input, "draft");
    view.communication_action(C::End);
    view.handle_social_action(Action::Messages);

    view.handle_social_action(Action::ChatChannel);
    assert!(view.social_ui.channels_open);
    assert_eq!(view.social_ui.chat_channel, 2000);
    view.handle_social_action(Action::PickChannel(2001));
    assert_eq!(view.social_ui.chat_channel, 2001);
    view.handle_social_action(Action::RecipientFocus);
    view.handle_social_text("Visitor");
    view.handle_social_action(Action::SaveRecipient);
    assert_eq!(view.social_ui.saved_names, ["Visitor"]);
    view.social_ui.chat_recipient.clear();
    view.handle_social_action(Action::ChatRecipients);
    view.handle_social_action(Action::PickRecipient(0));
    assert_eq!(view.social_ui.chat_recipient, "Visitor");
    view.handle_social_action(Action::SaveRecipient);
    assert!(view.modal());
    assert_eq!(view.social_ui.saved_names, ["Visitor"]);
    view.handle_social_escape();
    assert_eq!(view.social_ui.saved_names, ["Visitor"]);
    view.handle_social_action(Action::SaveRecipient);
    view.accept();
    assert!(view.social_ui.saved_names.is_empty());
    view.handle_social_action(Action::ChatChannel);
    view.handle_social_action(Action::PickChannel(2500));
    view.handle_social_text("hello");
    assert!(matches!(view.handle_social_enter(), Command::None));
    assert!(view.modal());
    assert!(view.handle_social_escape());
    assert_eq!(view.social_ui.chat_input, "hello");
    assert!(matches!(
        view.handle_social_action(Action::SendChat),
        Command::None
    ));
    assert!(matches!(
        view.accept(),
        Command::SendChat { channel: 2500, .. }
    ));
    assert!(!view.modal());

    let cmd = view.handle_social_action(Action::Trade);
    assert!(matches!(cmd, Command::StartTargetPick(TargetPick::Trade)));
}

#[test]
fn social_ui_state_and_channel_labels_work_headlessly() {
    assert_eq!(chat_channel_label(2000), "Talk");
    assert_eq!(chat_channel_label(2001), "Whisper");
    assert_eq!(chat_channel_label(2003), "Team");
    assert_eq!(chat_channel_label(2004), "Guild");
    assert_eq!(chat_channel_label(2009), "Friend");
    let state = SocialUiState::default();
    assert_eq!(state.chat_channel, 2000);
    assert!(state.active_input.is_none());
    assert!(state.target_pick.is_none());
}

#[test]
fn footer_chat_history_cycles_up_to_twenty_sent_entries_with_arrows() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = crate::assets::Assets::open(&root) else {
        return;
    };
    let mut view =
        View::load(&mut assets, std::env::temp_dir().join("chat_hist_test.ini")).unwrap();
    view.social_ui.active_input = Some(SocialTextField::Chat);
    for i in 1..=22 {
        view.handle_social_text(&format!("msg {i}"));
        assert!(matches!(
            view.handle_social_enter(),
            Command::SendChat { .. }
        ));
    }
    assert_eq!(view.social_ui.chat_sent_history.len(), 20);
    assert_eq!(view.social_ui.chat_sent_history[0], "msg 22");
    assert_eq!(view.social_ui.chat_sent_history[19], "msg 3");

    // Re-sending an existing entry moves it to index 0 without duplicating.
    view.handle_social_text("msg 10");
    assert!(matches!(
        view.handle_social_enter(),
        Command::SendChat { .. }
    ));
    assert_eq!(view.social_ui.chat_sent_history[0], "msg 10");
    assert_eq!(
        view.social_ui
            .chat_sent_history
            .iter()
            .filter(|s| s.as_str() == "msg 10")
            .count(),
        1
    );

    // Down arrow cycles newest -> older; Up arrow cycles back toward newer.
    assert!(view.handle_social_history(true));
    assert_eq!(view.social_ui.chat_input, "msg 10");
    assert!(view.handle_social_history(true));
    assert_eq!(view.social_ui.chat_input, "msg 22");
    assert!(view.handle_social_history(true));
    assert_eq!(view.social_ui.chat_input, "msg 21");
    assert!(view.handle_social_history(false));
    assert_eq!(view.social_ui.chat_input, "msg 21");
    assert!(view.handle_social_history(false));
    assert_eq!(view.social_ui.chat_input, "msg 22");
    assert!(view.handle_social_history(false));
    assert_eq!(view.social_ui.chat_input, "msg 10");
}

#[test]
fn footer_chat_and_recipient_support_caret_selection_clipboard_and_focus_clear() {
    use super::social_panels::SocialTextField;
    use super::text_edit::MoveDir;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view =
        View::load(&mut assets, std::env::temp_dir().join("chat_edit_test.ini")).unwrap();

    for field in [SocialTextField::Chat, SocialTextField::Recipient] {
        view.social_ui.active_input = Some(field);
        assert!(view.handle_edit_paste("hello world"));
        assert!(view.handle_edit_move(MoveDir::Left, false));
        assert!(view.handle_edit_move(MoveDir::Left, true));
        assert!(view.handle_edit_move(MoveDir::Left, true));
        assert_eq!(view.handle_edit_copy().as_deref(), Some("rl"));
        assert!(view.handle_edit_paste("RL"));
        assert!(view.handle_edit_move(MoveDir::Home, false));
        assert!(view.handle_edit_delete());
        assert!(view.handle_edit_select_all());
        let expected = "ello woRLd";
        view.finish_cut(false);
        assert_eq!(view.handle_edit_copy().as_deref(), Some(expected));
        view.finish_cut(true);
        assert_eq!(view.handle_edit_copy(), None);
        assert!(view.handle_edit_paste("abc"));
        let value = if field == SocialTextField::Chat {
            &view.social_ui.chat_input
        } else {
            &view.social_ui.chat_recipient
        };
        assert_eq!(value, "abc");
    }

    // Emote tokens (#00..#61) are stepped and deleted atomically in Chat.
    view.social_ui.active_input = Some(SocialTextField::Chat);
    view.social_ui.chat_input.clear();
    view.social_ui.chat_cursor = Default::default();
    assert!(view.handle_social_text("hi#05ok"));
    assert!(view.handle_edit_move(MoveDir::Left, false));
    assert!(view.handle_edit_move(MoveDir::Left, false));
    assert!(view.handle_social_backspace());
    assert_eq!(view.social_ui.chat_input, "hiok");

    // Mouse click/drag selection inside Chat field.
    let rect = view.footer_field_rect(SocialTextField::Chat).unwrap();
    view.pointer([rect[0] + 1.0, rect[1] + 5.0], [1024., 768.]);
    view.press([rect[0] + 1.0, rect[1] + 5.0], [1024., 768.]);
    view.pointer([rect[0] + 200.0, rect[1] + 5.0], [1024., 768.]);
    assert_eq!(view.handle_edit_copy().as_deref(), Some("hiok"));
    view.release_at(false);

    // Clicking another HUD button clears active_input and selection.
    view.pointer([100.0, 740.0], [1024., 768.]);
    view.press([100.0, 740.0], [1024., 768.]);
    assert!(view.social_ui.active_input.is_none());
    assert!(view.social_ui.chat_cursor.anchor.is_none());

    // clear_text_focus clears active_input too.
    view.social_ui.active_input = Some(SocialTextField::Recipient);
    view.clear_text_focus();
    assert!(view.social_ui.active_input.is_none());
}

#[test]
fn exp_label_renders_without_grey_ghost_shadow() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view =
        View::load(&mut assets, std::env::temp_dir().join("exp_label_test.ini")).unwrap();
    let mut snap = super::tests::test_snapshot();
    snap.character.level = 1;
    snap.attributes.insert(5, 50);
    view.update(snap);
    view.exp_visible = true;
    let character = crate::character::Character::load(&mut assets, 3).unwrap();
    let (img, _) = view.render(&character);
    let mut has_green = false;
    let mut has_grey_ghost = false;
    for y in 672..695 {
        for x in 270..380 {
            let p = img.get_pixel(x, y).0;
            if p[1] > 200 && p[0] < 30 && p[2] < 100 {
                has_green = true;
            }
            if p[0] == 170 && p[1] == 170 && p[2] == 170 {
                has_grey_ghost = true;
            }
        }
    }
    assert!(has_green);
    assert!(!has_grey_ghost);
}

#[test]
fn death_preserves_footer_selected_skill_while_disabling_selection() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    let Ok(mut assets) = Assets::open(&root) else {
        return;
    };
    let mut view = View::load(
        &mut assets,
        std::env::temp_dir().join("dead_skill_test.ini"),
    )
    .unwrap();
    let mut snap = super::tests::test_snapshot();
    snap.character.lookface = 1003;
    snap.character.health = 100;
    snap.attributes.insert(0, 100);
    snap.skills.push(sandbox_net::combat::Skill {
        identity: 1000,
        level: 0,
        experience: 0,
        raw: [0; 12],
    });
    view.update(snap.clone());
    assert!(view.skill_selectable_for(&snap, 1000));
    view.selected_skill = Some(1000);

    // Dying (0x20 flag, health == 0, ghost lookface) preserves selected_skill.
    snap.character.health = 0;
    snap.character.lookface = 980_001_003;
    snap.attributes.insert(0, 0);
    snap.attributes.insert(26, 0x20 | 0x400);
    view.update(snap.clone());
    assert_eq!(view.selected_skill, Some(1000));
    assert!(!view.skill_selectable_for(&snap, 1000));

    // Reviving restores usability without re-selecting.
    snap.character.health = 100;
    snap.character.lookface = 1003;
    snap.attributes.insert(0, 100);
    snap.attributes.insert(26, 0);
    view.update(snap.clone());
    assert_eq!(view.selected_skill, Some(1000));
    assert!(view.skill_selectable_for(&snap, 1000));
}
