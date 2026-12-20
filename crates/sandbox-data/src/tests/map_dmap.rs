use super::{DMap, MapAdditionalPuzzleLayer, MapEffectObject, MapEffectTransform};

fn push_i32(bytes: &mut Vec<u8>, value: i32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_fixed_string(bytes: &mut Vec<u8>, value: &str, width: usize) {
    assert!(value.len() < width);
    bytes.extend_from_slice(value.as_bytes());
    bytes.resize(bytes.len() + width - value.len(), 0);
}

#[test]
fn declared_grid_larger_than_the_payload_is_rejected() {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 0);
    push_fixed_string(&mut bytes, "map/puzzle/test.pul", 260);
    push_u32(&mut bytes, 4096);
    push_u32(&mut bytes, 4096);
    assert!(DMap::parse(&bytes).is_err());
}
#[test]
fn preserves_exact_sound_alignment_and_classifies_inert_covers() {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 0);
    push_fixed_string(&mut bytes, "map/puzzle/test.pul", 260);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 1);
    bytes.extend_from_slice(&0_i16.to_le_bytes());
    bytes.extend_from_slice(&0_i16.to_le_bytes());
    bytes.extend_from_slice(&0_i16.to_le_bytes());
    push_u32(&mut bytes, 0);
    push_i32(&mut bytes, 0);
    push_i32(&mut bytes, 4);

    push_i32(&mut bytes, 4);
    push_fixed_string(&mut bytes, "AniTitle=", 260);
    push_fixed_string(&mut bytes, "PosCell=[0,0]", 128);
    for value in [0, 0, 0, 0, 0, 0] {
        push_i32(&mut bytes, value);
    }
    push_u32(&mut bytes, 0);

    push_i32(&mut bytes, 15);
    bytes.resize(bytes.len() + 276, 0);

    push_i32(&mut bytes, 10);
    push_fixed_string(&mut bytes, "wave", 64);
    push_i32(&mut bytes, 12_266);
    push_i32(&mut bytes, 6_230);

    push_i32(&mut bytes, 4);
    push_fixed_string(&mut bytes, "ani/sand.ani", 260);
    push_fixed_string(&mut bytes, "PosCell=[12,34]", 128);
    for value in [12, 34, 2, 3, -4, 5] {
        push_i32(&mut bytes, value);
    }
    push_u32(&mut bytes, 125);

    let map = DMap::parse(&bytes).expect("parse aligned DMap objects");
    assert_eq!(map.terrain_objects.len(), 2);
    assert!(!map.terrain_objects[0].is_renderable());
    let terrain = &map.terrain_objects[1];
    assert_eq!(terrain.ani_path.as_str(), "ani/sand.ani");
    assert_eq!(terrain.section, "PosCell=[12,34]");
    assert_eq!((terrain.x, terrain.y), (12, 34));
    assert_eq!((terrain.width, terrain.height), (2, 3));
    assert_eq!((terrain.offset_x, terrain.offset_y), (-4, 5));
    assert_eq!(terrain.frame_interval_ms, 125);
    assert!(terrain.is_renderable());
    assert_eq!(
        map.effect_objects,
        vec![MapEffectObject {
            effect: "wave".to_owned(),
            world_x: 12_266,
            world_y: 6_230,
        }]
    );
}

#[test]
fn preserves_fractional_market_effect_placement() {
    let effect = MapEffectObject {
        effect: "wave".to_owned(),
        world_x: 12_266,
        world_y: 6_230,
    };

    assert_eq!(effect.map_position(384), [193.84375, 194.53125]);
}

#[test]
fn parses_extended_sound_and_transformed_effect_records_without_changing_classic_widths() {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, 1005);
    push_u32(&mut bytes, 0);
    push_fixed_string(&mut bytes, "PuzzleSave/test.pux", 260);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 1);
    bytes.extend_from_slice(&0_i16.to_le_bytes());
    bytes.extend_from_slice(&0_i16.to_le_bytes());
    bytes.extend_from_slice(&0_i16.to_le_bytes());
    push_u32(&mut bytes, 0);
    push_i32(&mut bytes, 0);
    push_i32(&mut bytes, 2);

    push_i32(&mut bytes, 15);
    push_fixed_string(&mut bytes, "sound/river.wav", 260);
    for value in [320_i32, 640] {
        push_i32(&mut bytes, value);
    }
    for value in [18_u32, 75, 2_000] {
        push_u32(&mut bytes, value);
    }

    push_i32(&mut bytes, 19);
    push_fixed_string(&mut bytes, "waterfall", 64);
    push_i32(&mut bytes, 960);
    push_i32(&mut bytes, 1_280);
    for value in [123.0_f32, 0.25, 5.5, 1.0, 2.0, 3.0] {
        push_u32(&mut bytes, value.to_bits());
    }

    let map = DMap::parse(&bytes).expect("parse extended objects");
    assert_eq!(map.sound_objects.len(), 1);
    assert_eq!(map.sound_objects[0].sound_path.as_str(), "sound/river.wav");
    assert_eq!(
        (map.sound_objects[0].world_x, map.sound_objects[0].world_y),
        (320, 640)
    );
    assert_eq!(
        (map.sound_objects[0].range, map.sound_objects[0].volume),
        (18, 75)
    );
    assert_eq!(map.sound_objects[0].interval_ms, 2_000);
    assert_eq!(map.transformed_effect_objects.len(), 1);
    let transformed = &map.transformed_effect_objects[0];
    assert_eq!(transformed.effect, "waterfall");
    assert_eq!(
        transformed.transform_bits,
        [123.0_f32, 0.25, 5.5, 1.0, 2.0, 3.0].map(f32::to_bits)
    );
    assert_eq!(
        transformed.transform(),
        MapEffectTransform {
            vertical_radians: 0.25,
            horizontal_radians: 5.5,
            scale: [1.0, 2.0, 3.0],
        }
    );
    assert_eq!(transformed.map_position(1), [54.0, 25.0]);
    assert!(map.additional_puzzle_layers.is_empty());
}

#[test]
fn parses_version_1005_additional_puzzle_layers_and_retains_suffix() {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, 1005);
    push_u32(&mut bytes, 0);
    push_fixed_string(&mut bytes, "PuzzleSave/test.pux", 260);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 1);
    for _ in 0..3 {
        bytes.extend_from_slice(&0_i16.to_le_bytes());
    }
    push_u32(&mut bytes, 0);
    push_i32(&mut bytes, 0);
    push_i32(&mut bytes, 0);

    push_u32(&mut bytes, 0x1122_3344);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 0);
    push_u32(&mut bytes, 4);
    push_i32(&mut bytes, 30);
    push_i32(&mut bytes, 30);
    for value in [160, 5, 6, 1, 8] {
        push_u32(&mut bytes, value);
    }
    push_fixed_string(&mut bytes, "map/puzzle/background.pul", 260);
    bytes.extend_from_slice(&[0xaa; 8]);

    let map = DMap::parse(&bytes).expect("parse version-1005 scene layer");
    assert_eq!(map.additional_layer_prefix, Some(0x1122_3344));
    assert_eq!(
        map.additional_puzzle_layers,
        vec![MapAdditionalPuzzleLayer {
            insertion_index: 0,
            move_rate_x: 30,
            move_rate_y: 30,
            state_words: [160, 5, 6],
            puzzle_paths: vec!["map/puzzle/background.pul".try_into().unwrap()],
        }]
    );
    assert_eq!(map.trailing_bytes, [0xaa; 8]);
}

fn minimal_classic_dmap(object_count: i32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_u32(&mut bytes, 1004);
    push_u32(&mut bytes, 0);
    push_fixed_string(&mut bytes, "map/puzzle/test.pul", 260);
    push_u32(&mut bytes, 1);
    push_u32(&mut bytes, 1);
    for _ in 0..3 {
        bytes.extend_from_slice(&0_i16.to_le_bytes());
    }
    push_u32(&mut bytes, 0);
    push_i32(&mut bytes, 0);
    push_i32(&mut bytes, object_count);
    bytes
}

#[test]
fn parses_classic_type15_ambient_sounds_and_skips_empty_paths() {
    let mut bytes = minimal_classic_dmap(2);
    push_i32(&mut bytes, 15);
    push_fixed_string(&mut bytes, "sound\\wind.wav", 260);
    push_i32(&mut bytes, 31_612);
    push_i32(&mut bytes, 16_326);
    push_u32(&mut bytes, 1_000);
    push_u32(&mut bytes, 150);

    push_i32(&mut bytes, 15);
    bytes.resize(bytes.len() + 276, 0);

    let map = DMap::parse(&bytes).expect("parse classic type-15 sound");
    assert_eq!(map.sound_objects.len(), 1);
    let sound = &map.sound_objects[0];
    assert_eq!(sound.sound_path.as_str(), "sound/wind.wav");
    assert_eq!((sound.world_x, sound.world_y), (31_612, 16_326));
    assert_eq!(
        (sound.range, sound.volume, sound.interval_ms),
        (1_000, 150, 0)
    );
}

#[test]
fn parses_classic_scene_layers_and_rejects_malformed_types() {
    let mut zero = minimal_classic_dmap(0);
    push_i32(&mut zero, 0);
    let parsed_zero = DMap::parse(&zero).expect("parse 0 classic scene layers");
    assert!(parsed_zero.additional_puzzle_layers.is_empty());
    assert!(parsed_zero.trailing_bytes.is_empty());

    let mut single = minimal_classic_dmap(0);
    push_i32(&mut single, 1);
    push_u32(&mut single, 0);
    push_u32(&mut single, 4);
    push_i32(&mut single, 20);
    push_i32(&mut single, 20);
    push_i32(&mut single, 2);
    push_u32(&mut single, 8);
    push_fixed_string(&mut single, "map\\puzzle\\skybg-move.pul", 260);
    push_u32(&mut single, 3);
    single.resize(single.len() + 412, 0);

    let parsed_single = DMap::parse(&single).expect("parse classic scene layer");
    assert!(parsed_single.trailing_bytes.is_empty());
    assert_eq!(
        parsed_single.additional_puzzle_layers,
        vec![MapAdditionalPuzzleLayer {
            insertion_index: 0,
            move_rate_x: 20,
            move_rate_y: 20,
            state_words: [0; 3],
            puzzle_paths: vec!["map/puzzle/skybg-move.pul".try_into().unwrap()],
        }]
    );

    let mut bad_layer = minimal_classic_dmap(0);
    push_i32(&mut bad_layer, 1);
    push_u32(&mut bad_layer, 0);
    push_u32(&mut bad_layer, 9);
    assert!(DMap::parse(&bad_layer).is_err());

    let mut bad_obj = minimal_classic_dmap(0);
    push_i32(&mut bad_obj, 1);
    push_u32(&mut bad_obj, 0);
    push_u32(&mut bad_obj, 4);
    push_i32(&mut bad_obj, 20);
    push_i32(&mut bad_obj, 20);
    push_i32(&mut bad_obj, 1);
    push_u32(&mut bad_obj, 99);
    assert!(DMap::parse(&bad_obj).is_err());
}
