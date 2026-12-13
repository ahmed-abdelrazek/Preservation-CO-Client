use super::*;

#[test]
fn action_catalog_normalizes_paths_and_absence() {
    let catalog = ActionSoundCatalog::parse_action_sound(
        b"1.999.130=Sound\\Jump.WAV\n1.999.131=none\n2.bad.130=x.wav\n",
    );
    assert_eq!(catalog.len(), 1);
    assert_eq!(
        catalog.get(ActionSoundKey {
            body_id: 1,
            weapon_id: 999,
            action_id: 130
        }),
        Some("sound/jump.wav")
    );
    assert_eq!(catalog.diagnostics().len(), 1);
}

#[test]
fn action_sound_overrides_sound_ini() {
    let catalog =
        ActionSoundCatalog::parse(b"3.999.130=sound/old.wav", b"3.999.130=sound/jump.wav");
    assert_eq!(
        catalog.get(ActionSoundKey {
            body_id: 3,
            weapon_id: 999,
            action_id: 130
        }),
        Some("sound/jump.wav")
    );
    assert_eq!(catalog.diagnostics().len(), 1);
}
