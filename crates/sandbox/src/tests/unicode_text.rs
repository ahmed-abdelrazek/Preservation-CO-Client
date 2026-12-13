use super::*;
#[test]
fn graphemes_keep_arabic_marks_and_emoji_sequences_intact() {
    for s in ["سَ", "👋🏽", "👨‍👩‍👧‍👦", "🇪🇬", "❤️", "e\u{301}"] {
        assert_eq!(count(s), 1);
        assert_eq!(previous(s, s.len()), 0);
        assert_eq!(next(s, 0), s.len());
        let mut text = format!("a{s}");
        pop(&mut text);
        assert_eq!(text, "a");
    }
    assert!(valid_field("مرحبا 👨‍👩‍👧‍👦", 15));
    assert!(!valid_field("a\nb", 15));
    assert!(!valid_field(&"a".repeat(16), 15));
}
