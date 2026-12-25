use super::*;
use std::collections::BTreeSet;
use std::path::PathBuf;

const VIEW: View = View {
    origin: [4000, 3000],
    size: [1024, 768],
};

fn weather(weather_type: i32, intensity: i32, appearance: u32) -> packet::Weather {
    packet::Weather {
        weather_type,
        intensity,
        direction: 20,
        appearance,
    }
}

/// A sky stepped one native frame at a time.
struct Run {
    sky: Sky,
    start: Instant,
    ticks: u32,
    server: Option<(packet::Weather, u32)>,
    blocked: Option<bool>,
}

impl Run {
    fn new() -> Self {
        Self {
            sky: Sky::default(),
            start: Instant::now(),
            ticks: 0,
            server: None,
            blocked: Some(false),
        }
    }
    fn send(&mut self, weather: packet::Weather) {
        let serial = self.server.map_or(0, |(_, serial)| serial);
        self.server = Some((weather, serial + 1));
    }
    fn tick(&mut self) -> &[Shape] {
        let blocked = self.blocked;
        self.sky
            .advance(self.start + STEP * self.ticks, self.server, VIEW, &|_| {
                blocked
            });
        self.ticks += 1;
        self.sky.shapes()
    }
    /// Every shape drawn over the next `ticks` frames.
    fn run(&mut self, ticks: u32) -> Vec<Shape> {
        let mut all = Vec::new();
        for _ in 0..ticks {
            all.extend_from_slice(self.tick());
        }
        all
    }
    fn count(&self) -> Option<i32> {
        self.sky.audible().map(|w| w.intensity)
    }
}

fn sky(weather_type: i32, intensity: i32, appearance: u32) -> Run {
    let mut run = Run::new();
    run.send(weather(weather_type, intensity, appearance));
    run
}

fn sections(shapes: &[Shape]) -> BTreeSet<&'static str> {
    shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Sprite { section, .. } => Some(*section),
            _ => None,
        })
        .collect()
}

fn lines(shapes: &[Shape]) -> usize {
    shapes
        .iter()
        .filter(|s| matches!(s, Shape::Line { .. }))
        .count()
}

fn dots(shapes: &[Shape]) -> usize {
    shapes
        .iter()
        .filter(|s| matches!(s, Shape::Dot { .. }))
        .count()
}

#[test]
fn each_packet_type_draws_its_own_family() {
    let rain = sky(2, 200, 0xff_ffff).run(600);
    assert!(lines(&rain) > 100);
    assert_eq!(sections(&rain), BTreeSet::from(["Ripple"]));

    let snow = sky(3, 200, 0).run(600);
    assert_eq!(lines(&snow), 0);
    assert_eq!(sections(&snow), BTreeSet::from(["Snow"]));

    let sand = sky(4, 200, 0).run(200);
    assert!(lines(&sand) > 0 && dots(&sand) > 0);
    assert!(sections(&sand).is_empty());

    for (weather_type, appearance, section) in [
        (5, 0, "Leaf1"),
        (5, 4, "Leaf5"),
        (5, 5, "Leaf6"),
        (5, 7, "flying1"),
        (7, 4, "flying1"),
        (7, 8, "dandelion"),
        (8, 4, "dandelion"),
        (9, 0, "dandelion"),
        (10, 0, "firebug"),
    ] {
        let mut run = sky(weather_type, 60, appearance);
        run.run(1);
        // Fliers and fireflies only grow on a second packet.
        run.send(weather(weather_type, 60, appearance));
        let shapes = run.run(1500);
        assert_eq!(
            sections(&shapes),
            BTreeSet::from([section]),
            "type {weather_type} appearance {appearance}"
        );
    }
}

#[test]
fn effects_without_art_draw_and_sound_nothing() {
    // Clouds, the two empty leaf kinds and the empty flier slots.
    for (weather_type, appearance) in [(11, 0), (5, 8), (5, 9), (7, 5), (7, 6), (7, 7), (1, 0)] {
        let mut run = sky(weather_type, 200, appearance);
        assert!(run.run(100).is_empty(), "{weather_type} {appearance}");
        assert_eq!(run.sky.audible(), None, "{weather_type} {appearance}");
    }
}

#[test]
fn rejected_packets_leave_the_running_weather() {
    let mut run = sky(2, 200, 0xff_ffff);
    run.run(100);
    let rejected = [
        weather(6, 200, 0),
        weather(12, 200, 0),
        weather(3, 0x3ff, 0),
        weather(3, -1, 0),
        packet::Weather {
            direction: 360,
            ..weather(3, 200, 0)
        },
    ];
    for packet in rejected {
        run.send(packet);
        let shapes = run.run(20);
        assert!(lines(&shapes) > 0, "{packet:?}");
        assert_eq!(run.sky.audible().unwrap().weather_type, 2, "{packet:?}");
    }
    // Another accepted type replaces it at once.
    run.send(weather(3, 200, 0));
    let shapes = run.run(20);
    assert_eq!(lines(&shapes), 0);
    assert_eq!(sections(&shapes), BTreeSet::from(["Snow"]));
}

#[test]
fn weather_thickens_then_thins_out_and_ends() {
    for weather_type in [2, 3, 4, 5] {
        let mut run = sky(weather_type, 300, 0);
        run.tick();
        let first = run.count().unwrap();
        assert!(first <= 10, "{weather_type} starts sparse: {first}");
        run.run(1500);
        let full = run.count().unwrap();
        assert!(full > 250 || weather_type == 5 && full == 200, "{full}");

        run.server = None;
        run.tick();
        assert!(run.count().unwrap() <= full, "no sudden stop");
        assert!(!run.sky.shapes().is_empty());
        run.run(4000);
        assert_eq!(run.sky.audible(), None, "{weather_type}");
        assert!(run.tick().is_empty());
    }
}

#[test]
fn matching_live_intensity_cancels_a_previous_ramp() {
    let mut run = sky(2, 400, 0);
    run.tick();
    let live = run.count().unwrap();
    assert!(live < 400);
    run.send(weather(2, live, 0));
    for _ in 0..1500 {
        run.tick();
        assert_eq!(run.count(), Some(live));
    }
    let mut clear = sky(2, 0, 0);
    assert!(clear.tick().is_empty());
    assert_eq!(clear.count(), None);
}

#[test]
fn a_new_intensity_is_approached_one_particle_at_a_time() {
    let mut run = sky(2, 100, 0xff_ffff);
    run.run(1500);
    assert_eq!(run.count(), Some(100));
    run.send(weather(2, 400, 0xff_ffff));
    run.run(2);
    assert!(run.count().unwrap() < 110);
    run.run(1500);
    assert_eq!(run.count(), Some(400));
    run.send(weather(2, 50, 0xff_ffff));
    run.run(3000);
    assert_eq!(run.count(), Some(50));
}

#[test]
fn counts_stay_inside_the_native_pools() {
    for (weather_type, appearance, most) in [(2, 0, 512), (3, 0, 512), (4, 0, 512), (5, 0, 200)] {
        let mut run = sky(weather_type, 1022, appearance);
        run.run(3000);
        assert_eq!(run.count(), Some(most), "{weather_type}");
        assert!(run.tick().len() <= most as usize * 6);
    }
}

#[test]
fn fireflies_move_only_on_a_second_packet_and_a_full_swarm_never_leaves() {
    let mut run = sky(10, 60, 0);
    run.run(400);
    assert_eq!(run.count(), Some(4));
    run.send(weather(10, 60, 0));
    run.run(100);
    assert_eq!(run.count(), Some(60));
    run.send(weather(10, 99, 0));
    run.run(100);
    run.server = None;
    run.run(2000);
    // The native thinning roll cannot succeed at 99.
    assert_eq!(run.count(), Some(99));
}

#[test]
fn the_flier_loop_follows_twice_the_count_once_it_moves() {
    let mut run = sky(9, 40, 0);
    run.run(400);
    assert_eq!(run.count(), Some(50), "the starting level");
    run.send(weather(9, 40, 0));
    run.run(8000);
    assert_eq!(run.count(), Some(80));
    run.send(weather(9, 99, 0));
    run.run(20_000);
    assert_eq!(run.count(), Some(120), "ceiling");
    run.send(weather(9, 5, 0));
    run.run(20_000);
    assert_eq!(run.count(), Some(30), "floor");
}

#[test]
fn leaving_the_map_drops_the_weather_at_once() {
    let mut run = sky(3, 300, 0);
    run.run(400);
    run.sky.clear();
    assert!(run.sky.shapes().is_empty());
    assert_eq!(run.sky.audible(), None);
    // The next map's packet starts from sparse again.
    run.tick();
    assert!(run.count().unwrap() <= 10);
}

#[test]
fn weather_tick_rollover_wraps_cleanly() {
    let view = View {
        origin: [0, 0],
        size: [1024, 768],
    };
    let mut now = Instant::now();
    for (weather_type, appearance) in [(2, 0xff_ffff), (3, 0), (4, 0), (5, 1)] {
        for boundary in [u32::MAX / 25, u32::MAX - 2] {
            let mut sky = Sky {
                ticks: boundary,
                ..Default::default()
            };
            let packet = weather(weather_type, 150, appearance);
            for _ in 0..8 {
                now += STEP;
                sky.advance(now, Some((packet, 1)), view, &|_| Some(false));
            }
            assert!(sky.audible().is_some(), "{weather_type} at {boundary}");
        }
    }
}

#[test]
fn a_stall_is_not_replayed() {
    let mut run = sky(2, 300, 0);
    run.tick();
    run.ticks += 4000;
    run.tick();
    assert_eq!(run.sky.ticks, 1 + CATCH_UP);
}

#[test]
fn rain_splashes_follow_the_ground_and_the_appearance_colour() {
    let mut water = sky(2, 200, 0x00_ff00);
    water.blocked = Some(true);
    let shapes = water.run(600);
    assert_eq!(sections(&shapes), BTreeSet::from(["RippleWater"]));
    for shape in &shapes {
        match *shape {
            Shape::Line { color, .. } => assert_eq!(color & 0xff_00ff, 0, "{color:08x}"),
            Shape::Sprite {
                tint,
                opacity,
                frame,
                ..
            } => {
                assert_eq!((tint, opacity), (Some(0x00_ff00), 200));
                assert!((1..WATER_FRAMES).contains(&frame));
            }
            Shape::Dot { .. } => panic!("rain has no dots"),
        }
    }
    let mut outside = sky(2, 200, 0xff_ffff);
    outside.blocked = None;
    assert_eq!(sections(&outside.run(600)), BTreeSet::from(["Ripple"]));
}

#[test]
fn leaves_lie_on_open_ground_and_sink_on_closed_ground() {
    let lying = |shapes: &[Shape]| {
        shapes
            .iter()
            .any(|s| matches!(s, Shape::Sprite { opacity, .. } if (201..250).contains(opacity)))
    };
    assert!(lying(&sky(5, 100, 0).run(1000)));
    let mut closed = sky(5, 100, 0);
    closed.blocked = Some(true);
    assert!(!lying(&closed.run(1000)));
}

#[test]
fn the_heaviest_sand_draws_nothing_but_still_sounds() {
    let mut run = sky(4, 400, 0);
    run.run(1500);
    assert!(run.run(100).is_empty());
    assert_eq!(run.count(), Some(400));
}

fn assets() -> Option<crate::assets::Assets> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/5065");
    root.join("ani/weather.ani")
        .exists()
        .then(|| crate::assets::Assets::open(&root).unwrap())
}

#[test]
fn every_section_frame_decodes_from_the_assets() {
    let Some(mut assets) = assets() else {
        return;
    };
    let art = art(&assets.read("ani/weather.ani").unwrap());
    for section in SECTIONS {
        let frames = &art[section];
        let expected = match section {
            "Ripple" => RIPPLE_FRAMES,
            "RippleWater" => WATER_FRAMES,
            "Snow" => 1,
            _ => 24,
        };
        assert_eq!(frames.len(), expected as usize, "{section}");
        for path in frames {
            let image = assets.image(path).unwrap();
            assert!(image.pixels().any(|p| p[3] > 0), "{path}");
        }
    }
}

fn blend(canvas: &mut image::RgbaImage, at: [i32; 2], colour: [u8; 4], opacity: u8) {
    let [width, height] = [canvas.width() as i32, canvas.height() as i32];
    if !(0..width).contains(&at[0]) || !(0..height).contains(&at[1]) {
        return;
    }
    let alpha = u32::from(colour[3]) * u32::from(opacity) / 255;
    let under = canvas.get_pixel_mut(at[0] as u32, at[1] as u32);
    for channel in 0..3 {
        under[channel] = ((u32::from(colour[channel]) * alpha
            + u32::from(under[channel]) * (255 - alpha))
            / 255) as u8;
    }
}

/// `WEATHER_PNG=<folder>` writes each family at a few moments over a dark
/// ground, to check the shapes and colours by eye.
#[test]
fn export_weather_for_inspection() {
    let Some(folder) = std::env::var_os("WEATHER_PNG").map(PathBuf::from) else {
        return;
    };
    let mut assets = assets().unwrap();
    let art = art(&assets.read("ani/weather.ani").unwrap());
    for (name, weather_type, intensity, appearance) in [
        ("rain", 2, 300, 0xff_ffff),
        ("snow", 3, 300, 0),
        ("sand", 4, 250, 0),
        ("leaves", 5, 120, 0),
        ("fliers", 7, 40, 4),
        ("dandelion", 9, 40, 0),
        ("fireflies", 10, 60, 0),
    ] {
        let mut run = sky(weather_type, intensity, appearance);
        run.run(1);
        run.send(weather(weather_type, intensity, appearance));
        for moment in [200_u32, 1200, 1500] {
            let more = moment - run.ticks;
            run.run(more);
            let mut canvas =
                image::RgbaImage::from_pixel(1024, 768, image::Rgba([40, 52, 36, 255]));
            for shape in run.sky.shapes() {
                match *shape {
                    Shape::Line { from, to, color } => {
                        let [a, r, g, b] = color.to_be_bytes();
                        let steps = (to[0] - from[0]).abs().max((to[1] - from[1]).abs()).max(1);
                        for step in 0..steps {
                            let at = [
                                from[0] + (to[0] - from[0]) * step / steps,
                                from[1] + (to[1] - from[1]) * step / steps,
                            ];
                            blend(&mut canvas, at, [r, g, b, a], 255);
                        }
                    }
                    Shape::Dot { at, color } => {
                        let [a, r, g, b] = color.to_be_bytes();
                        for [x, y] in [[0, 0], [1, 0], [0, 1], [1, 1]] {
                            blend(&mut canvas, [at[0] + x, at[1] + y], [r, g, b, a], 255);
                        }
                    }
                    Shape::Sprite {
                        section,
                        frame,
                        at,
                        anchored,
                        opacity,
                        ..
                    } => {
                        let image = assets.image(&art[section][frame as usize]).unwrap();
                        let at = if anchored { VIEW.screen(at) } else { at };
                        for (x, y, pixel) in image.enumerate_pixels() {
                            let point = [at[0] + x as i32, at[1] + y as i32];
                            blend(&mut canvas, point, pixel.0, opacity);
                        }
                    }
                }
            }
            canvas
                .save(folder.join(format!("{name}-{moment:04}.png")))
                .unwrap();
        }
    }
}
