use rollive_content::{ContentError, load_image};

#[test]
fn loads_png_as_rgba() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.png");
    image::RgbaImage::from_pixel(3, 2, image::Rgba([1, 2, 3, 4]))
        .save(&path)
        .unwrap();
    let frame = load_image(&path).unwrap();
    assert_eq!((frame.width, frame.height), (3, 2));
    assert_eq!(&frame.rgba[..4], &[1, 2, 3, 4]);
    let missing = load_image(&dir.path().join("missing.png"));
    assert!(matches!(missing, Err(ContentError::Image(_))));
}

#[test]
fn encodes_png() {
    let frame = rollive_media::Frame {
        width: 2,
        height: 1,
        rgba: vec![255; 8],
    };
    let png = rollive_content::encode_png(&frame).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    let broken = rollive_media::Frame {
        width: 9,
        height: 9,
        rgba: vec![],
    };
    assert!(rollive_content::encode_png(&broken).is_err());
}
