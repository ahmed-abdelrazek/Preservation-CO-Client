use super::social_panels::*;
use super::*;
use crate::enums::world_ui::TargetPick;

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
