use super::*;
fn front() -> Frontend {
    Frontend::new(
        ServerCatalog {
            groups: vec![sandbox_data::servers::Group {
                name: "A".into(),
                movie: "a.swf".into(),
                servers: vec![sandbox_data::servers::Server {
                    name: "One".into(),
                    wire_name: "One".into(),
                    address: "192.0.2.1".into(),
                    port: 9958,
                    game_endpoint: None,
                    hint: String::new(),
                    picture: String::new(),
                }],
            }],
        },
        false,
    )
}
#[test]
fn online_training_waits_for_an_explicit_answer() {
    use sandbox_net::session::training::Offer;
    let mut f = front();
    f.online = true;
    f.page = Page::World;
    f.escape(Duration::ZERO);
    assert!(matches!(
        f.apply(Action::OfflineTraining, Duration::ZERO),
        Event::Training(None)
    ));
    assert_eq!(f.page, Page::World);
    let o = Offer::Start(500);
    f.confirmation = Some(Confirmation::Training(o, "Start?".into(), None));
    assert!(matches!(f.escape(Duration::ZERO), Event::None));
    assert!(!f.has_modal());
    f.confirmation = Some(Confirmation::Training(o, "Start?".into(), None));
    assert!(matches!(
        f.enter(Duration::ZERO),
        Event::Training(Some(Offer::Start(500)))
    ));
    assert_eq!(f.page, Page::World);
}
#[test]
fn intro_blocks_both_modes_and_does_not_replay_after_return_to_login() {
    for online in [false, true] {
        let mut f = front();
        f.online = online;
        f.begin_intro();
        f.insert("blocked");
        f.tab(false);
        assert!(f.account.value.is_empty());
        assert!(f.input().is_none());
        assert_eq!(f.focus, Field::Account);
        assert!(matches!(
            f.apply(Action::Group(0), Duration::ZERO),
            Event::None
        ));
        assert!(matches!(f.enter(Duration::ZERO), Event::None));
        f.update(Duration::from_secs(2), true);
        assert!(f.intro.is_some());
        f.intro.as_mut().unwrap().presented(Duration::from_secs(2));
        f.update(Duration::from_secs(3), true);
        assert!(f.intro.is_some());
        f.intro.as_mut().unwrap().presented(Duration::from_secs(3));
        f.update(Duration::from_secs(3), true);
        assert!(f.intro.is_none());
        f.insert("ready");
        assert_eq!(f.account.value, "ready");
        f.return_login();
        assert!(f.intro.is_none());
    }
}
#[test]
fn creation_rejection_stays_visible_until_dismissed_and_allows_a_new_name() {
    let mut f = front();
    f.online = true;
    f.page = Page::Loading(Destination::World, Duration::ZERO);
    f.name.insert("Visitor");
    f.creation_rejected("Name already taken".into());
    assert!(matches!(f.page, Page::Details));
    assert_eq!(f.error.as_deref(), Some("Name already taken"));
    assert_eq!(f.name.value, "Visitor");
    assert!(matches!(f.enter(Duration::ZERO), Event::None));
    assert!(f.error.is_none());
    assert!(matches!(f.page, Page::Details));
    f.name.value = "VisitorTwo".into();
    f.edited();
    f.enter(Duration::ZERO);
    assert!(matches!(f.page, Page::Confirm));
    assert!(matches!(f.enter(Duration::ZERO), Event::CreateOnline(_)));
}

#[test]
fn online_login_never_uses_preview_timers_and_can_be_cancelled() {
    let mut f = front();
    f.online = true;
    f.account.insert("admin");
    f.password.insert("admin");
    assert!(matches!(
        f.apply(Action::GroupPage(false), Duration::ZERO),
        Event::None
    ));
    assert_eq!(f.password.value, "admin");
    assert!(matches!(f.enter(Duration::ZERO), Event::Connect(_)));
    assert!(f.password.value.is_empty());
    f.update(Duration::from_secs(600), true);
    assert!(matches!(f.page, Page::Loading(..)));
    assert!(matches!(
        f.escape(Duration::from_secs(600)),
        Event::Disconnect
    ));
    assert_eq!(f.page, Page::Login);
    f.page = Page::Confirm;
    assert!(matches!(f.enter(Duration::ZERO), Event::CreateOnline(_)));
    assert!(f.error.is_none());
    assert!(matches!(f.page, Page::Loading(..)));
}
#[test]
fn modern_login_accepts_dns_hostnames_for_account_and_game() {
    let mut f = front();
    f.online = true;
    f.profile = sandbox_net::profile::Profile::Modern(sandbox_net::profile::TlsConfig::default());
    f.catalog.groups[0].servers[0].address = "auth.felixco.com".into();
    f.catalog.groups[0].servers[0].game_endpoint = Some(("server.felixco.com".into(), 5816));
    f.account.insert("admin");
    f.password.insert("p@ssword");
    match f.enter(Duration::ZERO) {
        Event::Connect(login) => {
            assert!(login.profile.is_modern());
            assert_eq!(login.target.host, "auth.felixco.com");
            assert_eq!(login.target.port, 9958);
            assert_eq!(
                login
                    .game_override
                    .as_ref()
                    .map(|e| (e.host.as_str(), e.port)),
                Some(("server.felixco.com", 5816))
            );
        }
        _ => panic!("Expected Event::Connect"),
    }
}
#[test]
fn modern_websocket_login_accepts_dns_hostnames_with_paths() {
    let mut f = front();
    f.online = true;
    f.profile = sandbox_net::profile::Profile::Modern(
        sandbox_net::profile::TlsConfig::default().with_websocket(true),
    );
    f.catalog.groups[0].servers[0].address = "felixco.com/auth".into();
    f.catalog.groups[0].servers[0].port = 443;
    f.catalog.groups[0].servers[0].game_endpoint = Some(("felixco.com/game".into(), 443));
    f.account.insert("admin");
    f.password.insert("p@ssword");
    match f.enter(Duration::ZERO) {
        Event::Connect(login) => {
            assert!(login.profile.is_websocket());
            assert_eq!(login.target.host, "felixco.com");
            assert_eq!(login.target.ws_path(), "/auth");
            assert_eq!(
                login
                    .game_override
                    .as_ref()
                    .map(|e| (e.host.as_str(), e.ws_path(), e.port)),
                Some(("felixco.com", "/game", 443))
            );
        }
        _ => panic!("Expected Event::Connect"),
    }
}
#[test]
fn online_credentials_use_original_byte_bounds_and_errors_stay_online() {
    let mut f = front();
    f.online = true;
    f.account.insert("admin");
    f.password.insert("中文中文中文中文");
    assert!(matches!(f.enter(Duration::ZERO), Event::None));
    assert!(f.password.value.is_empty());
    assert!(f.error.is_some());
    assert_eq!(f.page, Page::Login);
    assert!(f.online);
}
#[test]
fn preview_flow_waits_for_both_deadlines_and_asset_readiness() {
    let mut f = front();
    f.account.insert("admin");
    f.password.insert("preview");
    f.enter(Duration::ZERO);
    assert!(f.password.value.is_empty());
    f.update(Duration::from_millis(3499), true);
    assert!(matches!(f.page, Page::Loading(..)));
    f.update(LOADING_TIME, true);
    assert_eq!(f.page, Page::Class);
    f.apply(Action::Card(3), LOADING_TIME);
    f.apply(Action::Next, LOADING_TIME);
    f.name.insert("Hero");
    f.apply(Action::Large(true), LOADING_TIME);
    f.enter(LOADING_TIME);
    assert_eq!(f.page, Page::Confirm);
    let Event::Prepare(created) = f.enter(LOADING_TIME) else {
        panic!("missing request")
    };
    assert_eq!(created.body, 2);
    assert_eq!(created.profession, 10);
    assert!(matches!(f.enter(LOADING_TIME), Event::None));
    f.update(Duration::from_secs(7), false);
    assert!(matches!(f.page, Page::Loading(..)));
    f.update(Duration::from_secs(7), true);
    assert_eq!(f.page, Page::World);
}
#[test]
fn login_deletions_signal_typing_only_when_the_field_changes() {
    let mut f = front();
    f.page = Page::Login;
    f.intro = None;
    for field in [Field::Account, Field::Password] {
        f.focus = field;
        let input = f.input().unwrap();
        assert!(!input.backspace());
        assert!(!input.delete());
        input.insert("abc");
        assert!(!input.delete());
        assert!(input.backspace());
        input.caret = 0;
        assert!(!input.backspace());
        assert!(input.delete());
        assert_eq!(input.value, "b");
        input.selected = true;
        assert!(input.delete());
        assert!(!input.delete());
        input.insert("abc");
        input.selected = true;
        assert!(input.backspace());
        assert!(!input.backspace());
    }
}

#[test]
fn text_editing_keeps_unicode_boundaries_and_masks_selection() {
    let mut input = Input::default();
    input.insert("Aé中");
    input.left();
    input.backspace();
    assert_eq!(input.value, "A中");
    input.selected = true;
    input.insert("Hero");
    assert_eq!(input.value, "Hero");
    input.left();
    input.delete();
    assert_eq!(input.value, "Her");
    input.insert("\n");
    assert_eq!(input.value, "Her");
}
#[test]
fn remembered_accounts_are_editable_and_clear_removes_only_the_current_name() {
    let mut f = front();
    f.account.insert("Admin");
    f.password.insert("private");
    f.apply(Action::Remember, Duration::ZERO);
    assert!(f.history.is_empty());
    f.insert("blocked");
    f.apply(Action::DialogCancel, Duration::ZERO);
    assert_eq!(f.account.value, "Admin");
    f.apply(Action::Remember, Duration::ZERO);
    assert!(matches!(f.enter(Duration::ZERO), Event::SaveHistory));
    assert_eq!(f.history, vec!["Admin"]);
    assert_eq!(f.password.value, "private");
    f.account.selected = true;
    f.insert("Another");
    f.apply(Action::Remember, Duration::ZERO);
    f.apply(Action::DialogAccept, Duration::ZERO);
    f.apply(Action::ToggleHistory, Duration::ZERO);
    f.apply(Action::ChooseAccount(1), Duration::ZERO);
    assert_eq!(f.account.value, "Admin");
    assert_eq!(f.focus, Field::Account);
    assert!(!f.history_open);
    f.account.insert("2");
    assert_eq!(f.account.value, "Admin2");
    f.account.selected = true;
    f.insert("Admin");
    f.apply(Action::ClearAccount, Duration::ZERO);
    assert_eq!(f.history, vec!["Another", "Admin"]);
    f.apply(Action::DialogAccept, Duration::ZERO);
    assert_eq!(f.history, vec!["Another"]);
    assert!(f.account.value.is_empty());
    assert!(f.password.value.is_empty());
}
#[test]
fn online_bar_reserves_asset_work_and_cannot_complete_on_a_preview_timer() {
    let mut f = front();
    f.online = true;
    f.online_phase = Some(sandbox_net::session::Phase::WorldReceived);
    assert!(f.progress(Duration::from_secs(20)) < 0.5);
    f.online_progress = Some((0.85, "Preparing world".into()));
    assert_eq!(f.progress(Duration::from_secs(60)), 0.85);
    f.page = Page::Loading(Destination::World, Duration::ZERO);
    f.update(Duration::from_secs(60), false);
    assert!(matches!(f.page, Page::Loading(..)));
    f.online_progress = Some((1.0, String::new()));
    assert_eq!(f.progress(Duration::from_secs(60)), 1.0);
    f.update(Duration::from_secs(61), true);
    assert!(matches!(f.page, Page::Loading(..)));
    f.return_login();
    assert!(f.online_progress.is_none());
}
#[test]
fn notice_blocks_underlying_login_and_enter_dismisses_it() {
    let mut f = front();
    f.account.insert("Account");
    f.password.insert("Preview");
    f.apply(Action::Link(Link::Help), Duration::ZERO);
    f.apply(Action::Login, Duration::ZERO);
    assert_eq!(f.page, Page::Login);
    assert!(f.notice.is_some());
    f.enter(Duration::ZERO);
    assert!(f.notice.is_none());
    assert_eq!(f.page, Page::Login);
}
#[test]
fn errors_block_editing_and_selection_until_acknowledged_in_both_forms() {
    let mut f = front();
    f.enter(Duration::ZERO);
    assert!(f.error.is_some());
    f.insert("blocked");
    f.tab(false);
    f.apply(Action::Group(0), Duration::ZERO);
    assert!(f.account.value.is_empty());
    assert_eq!(f.focus, Field::Account);
    f.enter(Duration::ZERO);
    assert!(!f.has_modal());
    f.page = Page::Details;
    f.focus = Field::Name;
    f.apply(Action::Create, Duration::ZERO);
    f.insert("blocked");
    f.apply(Action::Large(true), Duration::ZERO);
    assert!(f.name.value.is_empty());
    assert!(!f.large);
    f.apply(Action::DialogCancel, Duration::ZERO);
    assert_eq!(f.page, Page::Details);
    assert!(!f.has_modal());
    f.insert("Hero");
    assert_eq!(f.name.value, "Hero");
}
#[test]
fn exit_requires_confirmation_and_cancel_keeps_the_page() {
    let mut f = front();
    assert!(matches!(f.apply(Action::Exit, Duration::ZERO), Event::None));
    f.apply(Action::DialogCancel, Duration::ZERO);
    assert!(!f.has_modal());
    f.apply(Action::Exit, Duration::ZERO);
    assert!(matches!(f.enter(Duration::ZERO), Event::Exit));
}
#[test]
fn server_label_follows_the_selected_catalog_entry() {
    let mut f = front();
    assert_eq!(f.server_label(), "One");
    let mut group = f.catalog.groups[0].clone();
    group.servers[0].name = "Second realm".into();
    let mut server = group.servers[0].clone();
    server.name = "Third realm".into();
    group.servers.push(server);
    f.catalog.groups.push(group);
    f.apply(Action::Group(1), Duration::ZERO);
    assert_eq!(f.server_label(), "Second realm");
    f.apply(Action::Server(1), Duration::ZERO);
    assert_eq!(f.server_label(), "Third realm");
    f.catalog.groups[1].servers.clear();
    assert_eq!(f.server_label(), "Local preview");
}
#[test]
fn escape_confirms_login_and_world_exit_and_backs_out_of_creation() {
    let mut f = front();
    for page in [Page::Login, Page::World] {
        f.page = page;
        assert!(matches!(f.escape(Duration::ZERO), Event::None));
        assert_eq!(f.confirmation, Some(Confirmation::Exit));
        f.apply(Action::Back, Duration::ZERO);
        assert_eq!(f.page, page);
        assert!(matches!(f.escape(Duration::ZERO), Event::None));
        assert_eq!(f.page, page);
        assert!(!f.has_modal());
        f.escape(Duration::ZERO);
        assert!(matches!(f.enter(Duration::ZERO), Event::Exit));
    }
    f.page = Page::Confirm;
    f.name.value = "Hero".into();
    f.escape(Duration::ZERO);
    assert_eq!(f.page, Page::Details);
    f.escape(Duration::ZERO);
    assert_eq!(f.page, Page::Class);
    assert_eq!(f.name.value, "Hero");
    f.escape(Duration::ZERO);
    assert_eq!(f.page, Page::Login);
    assert!(!f.has_modal());
}
#[test]
fn escape_dismisses_errors_and_account_history_before_back_or_exit() {
    let mut f = front();
    f.history_open = true;
    f.escape(Duration::ZERO);
    assert!(!f.history_open && !f.has_modal());
    f.page = Page::Details;
    f.apply(Action::Create, Duration::ZERO);
    assert!(f.error.is_some());
    f.escape(Duration::ZERO);
    assert_eq!(f.page, Page::Details);
    assert!(!f.has_modal());
    f.escape(Duration::ZERO);
    assert_eq!(f.page, Page::Class);
    f.page = Page::Loading(Destination::World, Duration::ZERO);
    f.escape(Duration::ZERO);
    assert_eq!(f.page, Page::Loading(Destination::World, Duration::ZERO));
}
#[test]
fn offline_training_notice_does_not_exit_or_start_a_server_operation() {
    let mut f = front();
    f.page = Page::World;
    f.escape(Duration::ZERO);
    assert!(matches!(
        f.apply(Action::OfflineTraining, Duration::ZERO),
        Event::None
    ));
    assert!(f.notice.is_some());
    assert_eq!(f.confirmation, None);
    assert!(matches!(f.enter(Duration::ZERO), Event::None));
    assert!(!f.has_modal());
    assert_eq!(f.page, Page::World);
}
#[test]
fn empty_fields_and_out_of_phase_actions_cannot_skip_flow() {
    let mut f = front();
    assert!(matches!(f.enter(Duration::ZERO), Event::None));
    assert_eq!(f.page, Page::Login);
    f.apply(Action::Accept, Duration::ZERO);
    assert_eq!(f.page, Page::Login);
    f.return_login();
    assert_eq!(f.focus, Field::Account);
}
#[test]
fn world_exit_dialog_logout_disconnects_and_returns_to_login() {
    let mut f = front();
    f.page = Page::World;
    f.escape(Duration::ZERO);
    assert_eq!(f.confirmation, Some(Confirmation::Exit));
    assert!(matches!(
        f.apply(Action::Logout, Duration::ZERO),
        Event::Disconnect
    ));
    assert_eq!(f.page, Page::Login);
    assert_eq!(f.confirmation, None);
}
