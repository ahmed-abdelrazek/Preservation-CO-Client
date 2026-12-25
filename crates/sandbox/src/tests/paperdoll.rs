use super::*;
use image::Rgba;
#[test]
fn fit_uses_fixed_native_scale_anchor_and_rejects_invalid_bounds() {
    let fit = Fit::native_for_bounds([-20.0, -200.0, 120.0, 10.0], 1.0).unwrap();
    let (feet, _, _) = fit.vertex([0.0, 0.0, 1.0], [0.0; 2], 1.0);
    assert_eq!(feet, [ANCHOR[0], ANCHOR[1], 1.0]);
    let (head, _, _) = fit.vertex([0.0, -100.0, 1.0], [0.0; 2], 1.0);
    assert!((head[1] - (ANCHOR[1] - 100.0 * NATIVE_SCALE)).abs() < 0.01);
    assert!(Fit::native_for_bounds([f32::NAN, 0.0, 1.0, 1.0], 1.0).is_err());
    assert!(Fit::native_for_bounds([2.0, 0.0, 1.0, 1.0], 1.0).is_err());
}
#[test]
fn additive_effects_respect_actor_depth_without_writing_it() {
    let mut image = RgbaImage::new(4, 4);
    let mut depth = vec![1.0; 16];
    let tex = RgbaImage::from_pixel(1, 1, Rgba([100, 0, 0, 255]));
    let v = [
        ([0.0, 0.0, 0.5], [0.0; 2]),
        ([4.0, 0.0, 0.5], [0.0; 2]),
        ([0.0, 4.0, 0.5], [0.0; 2]),
    ];
    raster(
        &mut image,
        &mut depth,
        &tex,
        v,
        Blend::Additive,
        false,
        [0.5; 3],
    );
    assert_eq!(depth[0], 1.0);
    let pixel = image.get_pixel(0, 0);
    assert!((49..=50).contains(&(u16::from(pixel[0]) * u16::from(pixel[3]) / 255)));
    let before = image.clone();
    raster(
        &mut image,
        &mut depth,
        &tex,
        v.map(|(mut p, uv)| {
            p[2] = 2.0;
            (p, uv)
        }),
        Blend::Additive,
        false,
        [1.0; 3],
    );
    assert_eq!(image, before);
    let black = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 255]));
    let mut clear = RgbaImage::new(4, 4);
    raster(
        &mut clear,
        &mut depth,
        &black,
        v,
        Blend::Additive,
        false,
        [1.0; 3],
    );
    assert_eq!(clear.get_pixel(0, 0)[3], 0);
}
#[test]
fn portrait_depth_and_alpha_keep_the_front_surface() {
    let mut image = RgbaImage::new(4, 4);
    let mut depth = vec![f32::INFINITY; 16];
    let red = RgbaImage::from_pixel(1, 1, Rgba([255, 0, 0, 255]));
    let v = [
        ([0.0, 0.0, 1.0], [0.0; 2]),
        ([4.0, 0.0, 1.0], [0.0; 2]),
        ([0.0, 4.0, 1.0], [0.0; 2]),
    ];
    raster(
        &mut image,
        &mut depth,
        &red,
        v,
        Blend::Alpha,
        true,
        [1.0; 3],
    );
    let blue = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 255, 255]));
    raster(
        &mut image,
        &mut depth,
        &blue,
        v.map(|(mut p, uv)| {
            p[2] = 2.0;
            (p, uv)
        }),
        Blend::Alpha,
        true,
        [1.0; 3],
    );
    assert_eq!(*image.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
}

#[test]
fn full_trojan_phoenix_plays_once_above_the_held_pose() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    if !root.is_dir() {
        return;
    }
    let mut assets = Assets::open(&root).unwrap();
    let role = Character::load_preview(&mut assets, 4, 10).unwrap();
    let effect = role.cool_full.as_ref().unwrap();
    assert_eq!(effect.name, "warrior");
    assert_eq!(effect.delay, 0.5);
    // Original 014848, aligned to the first floor flash in each burst.
    // Average 20px squares to suppress small highlights on the weapons.
    let mut sample = |age: f32| {
        let image = cool_frame(&mut assets, &role, effect, effect.delay + age).unwrap();
        let crop = image::imageops::crop_imm(&image, 136, 76, 240, 320);
        let grid = image::imageops::thumbnail(&*crop, 12, 16);
        let mut upper = 0;
        let mut floor = 0;
        let mut moment = 0;
        for (x, y, pixel) in grid.enumerate_pixels() {
            let light = u32::from(pixel[0].saturating_sub(pixel[2]).saturating_sub(25));
            if y < 12 {
                upper += light;
                moment += light * (20 * x + 10);
            } else {
                floor += light;
            }
        }
        (upper, floor, moment / upper.max(1))
    };
    let (upper, floor, _) = sample(-0.1);
    assert!(upper < 200 && floor < 200);
    let (upper, floor, _) = sample(0.05);
    assert!(upper < 200 && floor > 500);
    assert!(sample(0.4).0 < 200);
    // Both bursts brighten overhead 20–21 frames after the floor flash.
    // Compare with the midpoint of the two observed centers, allowing
    // 10% of the crop for different gear and software sampling.
    for (age, recorded_center) in [(0.8, 128), (1.6, 121), (2., 124)] {
        let (upper, _, center) = sample(age);
        assert!(upper > 1000, "missing phoenix at {age}s");
        assert!(
            center.abs_diff(recorded_center) <= 24,
            "phoenix center {center} at {age}s"
        );
    }
    for age in [2.5, 5.] {
        let (upper, floor, _) = sample(age);
        assert!(upper < 200 && floor < 200, "burst persisted at {age}s");
    }
    // Both recorded bursts span 224px across the wings 0.8s after the flash.
    let image = cool_frame(&mut assets, &role, effect, effect.delay + 0.8).unwrap();
    let mut observer =
        crate::world_effects::Model::sample_parts(&effect.parts, &effect.particles, 0.8, false);
    for batch in &mut observer {
        for (p, _, _) in &mut batch.vertices {
            p[0] += 256.;
            p[1] += 380.;
        }
    }
    let remote = render_batches(&mut assets, observer, [512, 512]).unwrap();
    // The isolated observer fixture draws on transparent black. Its wider
    // orange band is a software baseline, not a recorded second player.
    for (image, expected) in [(image, 224), (remote, 254)] {
        let mut wings = (106..406).filter(|&x| {
            (272..336)
                .filter(|&y| {
                    let pixel = image.get_pixel(x, y);
                    pixel[0].saturating_sub(pixel[2]) > 130
                })
                .count()
                >= 3
        });
        let left = wings.next().unwrap();
        let width = wings.next_back().unwrap() - left + 1;
        assert!(
            width.abs_diff(expected) <= 10,
            "wing span {width}px, expected about {expected}"
        );
    }
}

#[test]
fn alpha_effects_test_body_depth_without_occluding_other_layers() {
    let mut image = RgbaImage::new(2, 2);
    let mut depth = [f32::INFINITY; 4];
    let mut layer = |z, color, write| {
        let texture = RgbaImage::from_pixel(1, 1, image::Rgba(color));
        let vertices = [[0., 0., z], [2., 0., z], [0., 2., z]].map(|p| (p, [0., 0.]));
        raster(
            &mut image,
            &mut depth,
            &texture,
            vertices,
            Blend::Alpha,
            write,
            [1.; 3],
        );
        image.get_pixel(0, 0).0
    };
    let body = [32, 32, 32, 255];
    assert_eq!(layer(0.5, body, true), body);
    assert_eq!(layer(0.6, [255, 0, 0, 255], false), body);
    let first = layer(0.2, [255, 0, 0, 128], false);
    assert!(first[0] > body[0]);
    let second = layer(0.4, [0, 255, 0, 128], false);
    assert!(second[1] > first[1] && second[0] > body[0]);
    assert_eq!(layer(0.5, [0, 0, 255, 255], false), [0, 0, 255, 255]);
    assert_eq!(depth[0], 0.5);
}
