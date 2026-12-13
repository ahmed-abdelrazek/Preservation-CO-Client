use super::*;
use image::Rgba;
#[test]
fn fit_uses_one_camera_and_rejects_invalid_bounds() {
    let fit = Fit::from_bounds([-20.0, -200.0, 120.0, 10.0]).unwrap();
    for p in [[-20.0, -200.0, 1.0], [120.0, 10.0, 1.0]] {
        let (q, _, _) = fit.vertex(p, [0.0; 2], 1.0);
        assert!(q[0] >= 3.9 && q[0] <= SIZE[0] as f32 - 3.9);
        assert!(q[1] >= 3.9 && q[1] <= SIZE[1] as f32 - 3.9);
    }
    assert!(Fit::from_bounds([f32::NAN, 0.0, 1.0, 1.0]).is_err());
    assert!(Fit::from_bounds([2.0, 0.0, 1.0, 1.0]).is_err());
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
    raster(&mut image, &mut depth, &tex, v, Blend::Additive, [0.5; 3]);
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
        [1.0; 3],
    );
    assert_eq!(image, before);
    let black = RgbaImage::from_pixel(1, 1, Rgba([0, 0, 0, 255]));
    let mut clear = RgbaImage::new(4, 4);
    raster(&mut clear, &mut depth, &black, v, Blend::Additive, [1.0; 3]);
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
    raster(&mut image, &mut depth, &red, v, Blend::Alpha, [1.0; 3]);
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
        [1.0; 3],
    );
    assert_eq!(*image.get_pixel(0, 0), Rgba([255, 0, 0, 255]));
}
