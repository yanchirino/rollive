mod support;

use std::path::{Path, PathBuf};

use image::{ImageFormat, RgbImage};
use rollive_broadcast::{Api, BroadcastError, Thumbnail, ThumbnailIssue};
use rollive_setup::Platform;
use support::{OK, http_server};
use tempfile::TempDir;

fn image(dir: &Path, name: &str, size: (u32, u32), format: ImageFormat) -> PathBuf {
    let path = dir.join(name);
    RgbImage::new(size.0, size.1)
        .save_with_format(&path, format)
        .unwrap();
    path
}

#[test]
fn a_widescreen_jpeg_or_png_within_the_limits_passes() {
    let dir = TempDir::new().unwrap();
    let jpeg = Thumbnail::check(&image(dir.path(), "a.jpg", (1280, 720), ImageFormat::Jpeg));
    assert_eq!((jpeg.width, jpeg.height, jpeg.issue), (1280, 720, None));
    assert!(jpeg.bytes > 0);
    let png = Thumbnail::check(&image(dir.path(), "b.png", (640, 360), ImageFormat::Png));
    assert_eq!(png.issue, None);
}

#[test]
fn every_limit_is_checked() {
    let dir = TempDir::new().unwrap();
    let issue = |name, size, format| Thumbnail::check(&image(dir.path(), name, size, format)).issue;
    assert_eq!(
        issue("small.png", (320, 180), ImageFormat::Png),
        Some(ThumbnailIssue::TooSmall)
    );
    assert_eq!(
        issue("square.png", (800, 800), ImageFormat::Png),
        Some(ThumbnailIssue::NotWidescreen)
    );
    assert_eq!(
        issue("other.gif", (1280, 720), ImageFormat::Gif),
        Some(ThumbnailIssue::Format)
    );
    // Noise does not compress, so this PNG is far over 2 MB.
    let heavy = dir.path().join("heavy.png");
    RgbImage::from_fn(1920, 1080, |x, y| {
        let n = (x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)).to_le_bytes();
        image::Rgb([n[0], n[1], n[2]])
    })
    .save_with_format(&heavy, ImageFormat::Png)
    .unwrap();
    assert_eq!(
        Thumbnail::check(&heavy).issue,
        Some(ThumbnailIssue::TooHeavy)
    );
    let missing = Thumbnail::check(&dir.path().join("none.png"));
    assert_eq!(missing.issue, Some(ThumbnailIssue::Unreadable));
    std::fs::write(dir.path().join("text.png"), "not an image").unwrap();
    let text = Thumbnail::check(&dir.path().join("text.png"));
    assert_eq!(text.issue, Some(ThumbnailIssue::Unreadable));
}

#[test]
fn the_thumbnail_goes_to_the_upload_host_for_the_broadcast() {
    let dir = TempDir::new().unwrap();
    let path = image(dir.path(), "a.png", (1280, 720), ImageFormat::Png);
    let (base, server) = http_server(vec![(OK, "{}")]);
    let api = Api::at(Platform::Youtube, &format!("{base}/youtube/v3"), "", "tok");
    api.set_thumbnail("b1", &path).unwrap();
    let seen = server.join().unwrap();
    assert_eq!(
        seen[0].0,
        "POST /upload/youtube/v3/thumbnails/set?videoId=b1"
    );
}

#[test]
fn an_invalid_image_is_never_sent_and_a_refusal_comes_back() {
    let dir = TempDir::new().unwrap();
    let small = image(dir.path(), "s.png", (320, 180), ImageFormat::Png);
    let api = Api::at(Platform::Youtube, "http://127.0.0.1:9", "", "tok");
    assert!(matches!(
        api.set_thumbnail("b1", &small),
        Err(BroadcastError::Thumbnail(ThumbnailIssue::TooSmall))
    ));
    let good = image(dir.path(), "g.png", (1280, 720), ImageFormat::Png);
    let (base, server) = http_server(vec![(403, r#"{"error":{"code":403}}"#)]);
    let refused = Api::at(Platform::Youtube, &base, "", "tok").set_thumbnail("b1", &good);
    assert!(matches!(
        refused,
        Err(BroadcastError::Refused { status: 403, .. })
    ));
    server.join().unwrap();
    let twitch = Api::at(Platform::Twitch, "http://127.0.0.1:9", "", "tok");
    assert!(matches!(
        twitch.set_thumbnail("b1", &good),
        Err(BroadcastError::Unsupported)
    ));
}
