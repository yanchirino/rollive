use std::fs::File;

use image::codecs::gif::GifEncoder;
use image::{Delay, Frame as GifFrame, Rgba, RgbaImage};
use rollive_content::Animation;

fn gif(path: &std::path::Path, delays: &[u32]) {
    let mut encoder = GifEncoder::new(File::create(path).unwrap());
    for (n, delay) in delays.iter().enumerate() {
        let shade = u8::try_from(n * 60).unwrap();
        let picture = RgbaImage::from_pixel(4, 4, Rgba([shade, 0, 0, 255]));
        encoder
            .encode_frame(GifFrame::from_parts(
                picture,
                0,
                0,
                Delay::from_numer_denom_ms(*delay, 1),
            ))
            .unwrap();
    }
}

#[test]
fn animated_gifs_keep_each_frame_and_its_delay_and_loop() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.gif");
    gif(&path, &[100, 200, 0]);
    let animation = Animation::load(&path).unwrap();
    assert!(animation.is_animated());
    let delays: Vec<u32> = animation.frames.iter().map(|(_, d)| *d).collect();
    assert_eq!(delays, [100, 200, 10]);
    assert_eq!(animation.frame_at(0), 0);
    assert_eq!(animation.frame_at(150), 1);
    assert_eq!(animation.frame_at(305), 2);
    assert_eq!(animation.frame_at(310), 0);
}

#[test]
fn still_images_have_one_frame() {
    let dir = tempfile::tempdir().unwrap();
    let still = dir.path().join("one.gif");
    gif(&still, &[0]);
    let animation = Animation::load(&still).unwrap();
    assert!(!animation.is_animated());
    let png = dir.path().join("a.png");
    RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 4]))
        .save(&png)
        .unwrap();
    let picture = Animation::load(&png).unwrap();
    assert_eq!(picture.frames.len(), 1);
    assert_eq!(picture.frame_at(5_000), 0);
    assert!(Animation::load(&dir.path().join("missing.gif")).is_err());
}
