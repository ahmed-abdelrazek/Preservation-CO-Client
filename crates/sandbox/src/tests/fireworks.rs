use super::*;
use std::path::PathBuf;

const VIEW: [f32; 2] = [1024., 768.];

fn cue(sequence: u64, received: Instant) -> (u64, Instant, ServiceCue) {
    (sequence, received, ServiceCue::Fireworks)
}

fn burst(radius: i32) -> Burst {
    Burst {
        start: Instant::now(),
        centre: [1000, 1000],
        radius,
        colour: 1,
        rng: Rng(7),
        steps: 0,
        particles: Vec::new(),
    }
}

#[test]
fn a_reply_schedules_three_bursts_within_the_native_ranges() {
    let now = Instant::now();
    let mut colours = std::collections::BTreeSet::new();
    for sequence in 1..200 {
        let mut fireworks = Fireworks::default();
        assert!(fireworks.launch(&[cue(sequence, now)], [5000., 3000.], VIEW, now));
        let ranges = [
            (0..=0, 260..=400),
            (700..=999, 260..=379),
            (1000..=1599, 200..=400),
        ];
        assert_eq!(fireworks.bursts.len(), ranges.len());
        for (burst, (delay, radius)) in fireworks.bursts.iter().zip(ranges) {
            assert!(delay.contains(&(burst.start - now).as_millis()));
            assert!(radius.contains(&burst.radius), "{}", burst.radius);
            let [x, y] = burst.centre;
            assert!((5412..5612).contains(&x), "{x}");
            assert!((3185..=3384).contains(&y), "{y}");
            assert!((1..=COLOURS).contains(&burst.colour));
            colours.insert(burst.colour);
        }
    }
    assert_eq!(colours.len(), usize::from(COLOURS));
}

#[test]
fn only_fresh_unhandled_firework_replies_launch() {
    let now = Instant::now();
    let stale = now.checked_sub(Duration::from_secs(5)).unwrap();
    let mut fireworks = Fireworks::default();
    let mut launch = |cues: &[_]| fireworks.launch(cues, [0.; 2], VIEW, now);
    assert!(!launch(&[cue(1, stale)]));
    assert!(!launch(&[(2, now, ServiceCue::Enchanted)]));
    assert!(launch(&[cue(3, now)]));
    assert!(!launch(&[cue(3, now)]), "a repeated snapshot");
    for sequence in 4..40 {
        launch(&[cue(sequence, now)]);
    }
    assert_eq!(fireworks.bursts.len(), MAX_BURSTS);
    fireworks.clear();
    assert_eq!(fireworks.sprites().count(), 0);
    assert!(!fireworks.launch(&[cue(39, now)], [0.; 2], VIEW, now));
}

#[test]
fn rings_open_on_four_consecutive_frames_two_thirds_as_tall_as_wide() {
    let mut burst = burst(360);
    let mut reach = Vec::new();
    for _ in 0..6 {
        burst.step();
        let widest = burst
            .particles
            .iter()
            .map(|p| (p.target[0] - 1000).abs())
            .max()
            .unwrap();
        reach.push(widest);
    }
    assert_eq!(reach, [90, 180, 240, 360, 360, 360]);
    for pair in burst.particles.chunks(2) {
        assert_eq!(pair[0].target[0], pair[1].target[0]);
        assert_eq!(pair[0].target[1] + pair[1].target[1], 2000, "mirrored");
    }
    let tallest = burst
        .particles
        .iter()
        .map(|p| (p.target[1] - 1000).abs())
        .max()
        .unwrap();
    assert!((238..=240).contains(&tallest), "{tallest}");
}

#[test]
fn a_burst_never_exceeds_the_native_sprite_count() {
    let mut burst = burst(400);
    for _ in 0..20 {
        burst.ring(400.);
    }
    assert_eq!(burst.particles.len(), MAX_PARTICLES);
}

#[test]
fn each_burst_reports_once_rises_opens_fades_and_ends() {
    let now = Instant::now();
    let mut fireworks = Fireworks::default();
    fireworks.launch(&[cue(9, now)], [0.; 2], VIEW, now);
    let centre = fireworks.bursts[0].centre;

    assert_eq!(fireworks.advance(now), 1);
    let rising: Vec<_> = fireworks.sprites().collect();
    assert!(!rising.is_empty());
    for sprite in &rising {
        assert_eq!((sprite.frame, sprite.opacity), (0, 255));
        // It set off 200 px down and has climbed at most 115 of them.
        let below = sprite.position[1] - centre[1];
        assert!((85..200).contains(&below), "{below}");
    }

    let mut began = 1;
    let mut frames = std::collections::BTreeSet::new();
    let mut faded = false;
    for tick in 1..=400_u32 {
        began += fireworks.advance(now + STEP * tick);
        for sprite in fireworks.sprites() {
            frames.insert(sprite.frame);
            faded |= sprite.opacity < 40;
        }
    }
    assert_eq!(began, 3);
    assert!(faded);
    assert_eq!(frames.last(), Some(&(FRAMES - 1)));
    assert!(frames.len() > 4, "{frames:?}");
    assert!(fireworks.bursts.is_empty(), "finished bursts are dropped");
}

#[test]
fn a_long_stall_drops_bursts_instead_of_replaying_them() {
    let now = Instant::now();
    let mut fireworks = Fireworks::default();
    fireworks.launch(&[cue(9, now)], [0.; 2], VIEW, now);
    assert_eq!(fireworks.advance(now + Duration::from_secs(30)), 0);
    assert!(fireworks.bursts.is_empty());
}

fn assets() -> Option<crate::assets::Assets> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    root.join("ini/WeaponEffect.ini")
        .exists()
        .then(|| crate::assets::Assets::open(&root).unwrap())
}

#[test]
fn every_frame_is_a_translucent_16_pixel_sprite_in_the_assets() {
    let Some(mut assets) = assets() else {
        return;
    };
    for colour in 1..=COLOURS {
        for frame in 0..FRAMES {
            let path = frame_path(colour, frame);
            let image = assets.image(&path).unwrap();
            assert_eq!(image.dimensions(), (16, 16), "{path}");
            assert!(image.pixels().any(|p| p[3] == 0), "{path}");
            assert!(image.pixels().any(|p| p[3] > 0), "{path}");
        }
    }
}

/// `FIREWORK_PNG=<folder>` writes one reply at several moments, over black, to
/// check the shape and colours by eye.
#[test]
fn export_frames_for_inspection() {
    let Some(folder) = std::env::var_os("FIREWORK_PNG").map(PathBuf::from) else {
        return;
    };
    let mut assets = assets().unwrap();
    let now = Instant::now();
    let mut fireworks = Fireworks::default();
    fireworks.launch(&[cue(11, now)], [0.; 2], VIEW, now);
    let mut tick = 0_u32;
    for millis in [100, 300, 500, 900, 1250, 1700, 2100] {
        // Advance as the running client does, a step at a time.
        while STEP * tick <= Duration::from_millis(millis) {
            fireworks.advance(now + STEP * tick);
            tick += 1;
        }
        let mut canvas = image::RgbaImage::from_pixel(1024, 768, image::Rgba([8, 10, 24, 255]));
        for sprite in fireworks.sprites() {
            let art = assets
                .image(&frame_path(sprite.colour, sprite.frame))
                .unwrap();
            for (x, y, pixel) in art.enumerate_pixels() {
                let at = [sprite.position[0] + x as i32, sprite.position[1] + y as i32];
                if !(0..1024).contains(&at[0]) || !(0..768).contains(&at[1]) {
                    continue;
                }
                let alpha = u32::from(pixel[3]) * u32::from(sprite.opacity) / 255;
                let under = canvas.get_pixel_mut(at[0] as u32, at[1] as u32);
                for channel in 0..3 {
                    under[channel] = ((u32::from(pixel[channel]) * alpha
                        + u32::from(under[channel]) * (255 - alpha))
                        / 255) as u8;
                }
            }
        }
        canvas
            .save(folder.join(format!("{millis:04}.png")))
            .unwrap();
    }
}
