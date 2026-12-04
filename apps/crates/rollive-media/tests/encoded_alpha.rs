use rollive_media::{encoded_alpha, linear_to_srgb, srgb_to_linear};

#[test]
fn soft_edges_blend_as_if_premultiplied_on_encoded_values() {
    let mut pixels = vec![255, 128, 0, 128, 10, 20, 30, 255, 40, 50, 60, 0];
    encoded_alpha(&mut pixels);
    assert_eq!(&pixels[4..], &[10, 20, 30, 255, 40, 50, 60, 0]);
    let coverage = 128.0 / 255.0;
    for (channel, original) in [(0, 255.0), (1, 128.0)] {
        let shown = srgb_to_linear(f32::from(pixels[channel]) / 255.0) * coverage;
        let wanted = srgb_to_linear((original * coverage).round() / 255.0);
        assert!((shown - wanted).abs() < 0.003, "{shown} vs {wanted}");
    }
    assert!(pixels[0] < 255);
    assert_eq!(pixels[2], 0);
}

#[test]
fn transfer_curves_invert_each_other() {
    for v in [0.0, 0.002, 0.2, 0.5, 1.0] {
        assert!((srgb_to_linear(linear_to_srgb(v)) - v).abs() < 1e-5);
    }
}

#[test]
fn premultiplied_pixels_become_straight() {
    let mut pixels = vec![64, 32, 0, 128, 9, 9, 9, 255, 5, 5, 5, 0, 200, 0, 0, 100];
    rollive_media::unpremultiply(&mut pixels);
    assert_eq!(
        pixels,
        [128, 64, 0, 128, 9, 9, 9, 255, 5, 5, 5, 0, 255, 0, 0, 100]
    );
}
