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
