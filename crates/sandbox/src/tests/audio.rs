use super::*;

#[test]
fn equipped_sound_precedes_generic_and_absence_stays_silent() {
    let catalog = ActionSoundCatalog::parse_action_sound(
            b"3.611.130=sound/equipped.wav\n3.999.130=sound/jump.wav\n3.999.120=sound/runL.wav\n3.999.121=sound/runR.wav\n"
        );
    assert_eq!(
        action_sound(&catalog, 3, 611, Action::Jump),
        Some("sound/equipped.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 410, Action::Jump),
        Some("sound/jump.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 611, Action::RunLeft),
        Some("sound/runl.wav")
    );
    assert_eq!(
        action_sound(&catalog, 3, 611, Action::RunRight),
        Some("sound/runr.wav")
    );
    assert_eq!(action_sound(&catalog, 3, 611, Action::Idle), None);
    assert!(decode_audio_bytes(vec![0; 16]).is_err());
}
