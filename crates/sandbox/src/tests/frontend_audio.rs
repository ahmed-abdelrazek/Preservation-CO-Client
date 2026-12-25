use super::*;
#[test]
fn server_and_class_selection_keep_distinct_original_cues() {
    assert_eq!(
        cue(Action::Server(1), false, Page::Login),
        Some(("serverSelection", "click_server"))
    );
    assert_eq!(
        cue(Action::Card(1), false, Page::Class),
        Some(("classSelection", "click_char"))
    );
    assert_eq!(cue(Action::Focus(Field::Name), true, Page::Details), None);
}

#[test]
fn login_music_and_cues_have_separate_volumes() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.join("ini/flashLogin.ini").is_file() {
        return;
    }
    let mut assets = crate::assets::Assets::open(&root).unwrap();
    let mut audio = FrontendAudio::load(&mut assets).unwrap();
    let levels = |audio: &FrontendAudio| {
        [
            audio.volume(Page::Login, "bgMusic", 0.4),
            audio.volume(Page::Login, "sound", 1.0),
        ]
    };
    audio.set_levels(1., 0.);
    assert!(levels(&audio)[0] > 0. && levels(&audio)[1] == 0.);
    audio.set_levels(0., 1.);
    assert!(levels(&audio)[0] == 0. && levels(&audio)[1] > 0.);
}
