use rollive_content::{ContentError, TextRenderer, read_text_file};
use rollive_media::Frame;
use rollive_scene::{TextFont, TextSettings};

const RED: u32 = 0xff00_00ff;
const BLUE: u32 = 0x0000_ffff;

fn settings(size: f32) -> TextSettings {
    TextSettings {
        font: TextFont {
            size,
            ..TextFont::default()
        },
        ..TextSettings::manual("")
    }
}

fn opaque_rows(frame: &Frame) -> Vec<u32> {
    (0..frame.height)
        .filter(|y| {
            (0..frame.width).any(|x| frame.rgba[((y * frame.width + x) * 4 + 3) as usize] > 200)
        })
        .collect()
}

#[test]
fn renders_with_the_font_size_and_rejects_empty_text() {
    let mut text = TextRenderer::default();
    let frame = text.render("Hola", &settings(32.0)).unwrap();
    assert!(frame.width > 20 && frame.height >= 32);
    assert!(frame.rgba.chunks(4).any(|p| p[3] > 0));
    let big = text.render("Hola", &TextSettings::default()).unwrap();
    assert!(big.height >= 256, "{}", big.height);
    assert!(matches!(
        text.render("", &settings(32.0)),
        Err(ContentError::EmptyText)
    ));
    let sans = TextSettings {
        font: TextFont {
            face: "Sans Serif".into(),
            style: "Bold Italic".into(),
            size: 32.0,
        },
        ..settings(32.0)
    };
    assert!(text.render("Hola", &sans).is_ok());
    let unnamed = TextSettings {
        font: TextFont {
            face: String::new(),
            style: "Light Oblique".into(),
            size: 32.0,
        },
        ..settings(32.0)
    };
    assert!(text.render("Hola", &unnamed).is_ok());
}

#[test]
fn glyphs_fade_from_the_first_colour_at_the_top_to_the_second_at_the_bottom() {
    let mut text = TextRenderer::default();
    let frame = text
        .render(
            "I",
            &TextSettings {
                color1: RED,
                color2: BLUE,
                ..settings(64.0)
            },
        )
        .unwrap();
    let rows = opaque_rows(&frame);
    let pixel = |y: u32| {
        let x = (0..frame.width)
            .find(|x| frame.rgba[((y * frame.width + x) * 4 + 3) as usize] > 200)
            .unwrap();
        let at = ((y * frame.width + x) * 4) as usize;
        (frame.rgba[at], frame.rgba[at + 2])
    };
    let (top_red, top_blue) = pixel(rows[0]);
    let (bottom_red, bottom_blue) = pixel(*rows.last().unwrap());
    assert!(top_red > top_blue, "{top_red} {top_blue}");
    assert!(bottom_blue > bottom_red, "{bottom_red} {bottom_blue}");
}

#[test]
fn outline_and_shadow_grow_the_picture_and_draw_black() {
    let mut text = TextRenderer::default();
    let plain = text.render("Ab", &settings(40.0)).unwrap();
    let outlined = text
        .render(
            "Ab",
            &TextSettings {
                outline: true,
                ..settings(40.0)
            },
        )
        .unwrap();
    let both = text
        .render(
            "Ab",
            &TextSettings {
                outline: true,
                drop_shadow: true,
                ..settings(40.0)
            },
        )
        .unwrap();
    let shadowed = text
        .render(
            "Ab",
            &TextSettings {
                drop_shadow: true,
                ..settings(40.0)
            },
        )
        .unwrap();
    assert_eq!(
        (outlined.width, outlined.height),
        (plain.width + 4, plain.height + 4)
    );
    assert_eq!(
        (shadowed.width, shadowed.height),
        (plain.width + 4, plain.height + 4)
    );
    assert_eq!(
        (both.width, both.height),
        (plain.width + 6, plain.height + 6)
    );
    let dark = |frame: &Frame| {
        frame
            .rgba
            .chunks(4)
            .filter(|p| p[3] > 200 && p[0] < 30 && p[1] < 30 && p[2] < 30)
            .count()
    };
    assert_eq!(dark(&plain), 0);
    assert!(dark(&outlined) > 0 && dark(&shadowed) > 0);
}

#[test]
fn custom_width_sets_the_width_and_wraps_lines_when_asked() {
    let mut text = TextRenderer::default();
    let line = "uno dos tres cuatro cinco seis siete";
    let natural = text.render(line, &settings(32.0)).unwrap();
    let narrow = TextSettings {
        custom_width: 200,
        ..settings(32.0)
    };
    let clipped = text.render(line, &narrow).unwrap();
    assert_eq!(clipped.width, 200);
    assert_eq!(clipped.height, natural.height);
    let wrapped = text
        .render(
            line,
            &TextSettings {
                word_wrap: true,
                ..narrow
            },
        )
        .unwrap();
    assert_eq!(wrapped.width, 200);
    assert!(wrapped.height > natural.height * 2);
    let ignored = text
        .render(
            line,
            &TextSettings {
                custom_width: 99,
                word_wrap: true,
                ..settings(32.0)
            },
        )
        .unwrap();
    assert_eq!(ignored.width, natural.width);
}

#[test]
fn without_antialiasing_edges_are_hard() {
    let mut text = TextRenderer::default();
    let frame = text
        .render(
            "Ola",
            &TextSettings {
                antialiasing: false,
                ..settings(32.0)
            },
        )
        .unwrap();
    assert!(frame.rgba.chunks(4).all(|p| p[3] == 0 || p[3] == 255));
}

#[test]
fn text_files_read_whole_or_their_last_lines() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chat.txt");
    let lines = (1..=20)
        .map(|n| format!("linea {n}"))
        .collect::<Vec<_>>()
        .join("\r\n")
        + "\r\n";
    std::fs::write(&path, &lines).unwrap();
    let whole = read_text_file(&path, None).unwrap();
    assert!(!whole.contains('\r'));
    assert_eq!(whole.lines().count(), 20);
    let last = read_text_file(&path, Some(6)).unwrap();
    assert_eq!(
        last.lines().collect::<Vec<_>>(),
        (15..=20).map(|n| format!("linea {n}")).collect::<Vec<_>>()
    );
    let short = read_text_file(&path, Some(1000)).unwrap();
    assert_eq!(short, whole);
    let utf16 = dir.path().join("utf16.txt");
    let mut bytes = vec![0xff, 0xfe];
    bytes.extend("a\nb\n".encode_utf16().flat_map(u16::to_le_bytes));
    std::fs::write(&utf16, bytes).unwrap();
    assert_eq!(read_text_file(&utf16, None).unwrap(), "a\nb\n");
    assert_eq!(read_text_file(&utf16, Some(1)).unwrap(), "b\n");
    let bom = dir.path().join("bom.txt");
    std::fs::write(&bom, "\u{feff}hola").unwrap();
    assert_eq!(read_text_file(&bom, None).unwrap(), "hola");
    assert!(read_text_file(&dir.path().join("missing.txt"), None).is_err());
}
