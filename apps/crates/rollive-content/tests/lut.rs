use std::fmt::Write;

use rollive_content::{ContentError, Frame, LutDim, encode_png, load_cube, load_lut, load_png_lut};

fn cube_text(header: &str, rows: &[[f32; 3]]) -> String {
    let mut text = String::from(header);
    for [r, g, b] in rows {
        writeln!(text, "{r} {g} {b}").unwrap();
    }
    text
}

#[test]
fn reads_3d_cubes_in_linear_light_with_their_domain() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("teal.CUBE");
    let mut rows = Vec::new();
    for b in [0.0, 1.0] {
        for g in [0.0, 1.0] {
            for r in [0.0, 0.5] {
                rows.push([r, g, b]);
            }
        }
    }
    let header = "TITLE \"x\"\n# note\nLUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0.1\nDOMAIN_MAX 1 2 1\n";
    std::fs::write(&path, cube_text(header, &rows) + "LUT_3D_SIZE 9\n").unwrap();
    let lut = load_lut(&path).unwrap();
    assert_eq!((lut.dim, lut.size), (LutDim::D3, 2));
    assert_eq!(lut.domain_min, [0.0, 0.0, 0.1]);
    assert_eq!(lut.domain_max, [1.0, 2.0, 1.0]);
    assert_eq!(lut.texels.len(), 8 * 4);
    let half = lut.texels[4].to_f32();
    assert!((half - 0.214).abs() < 0.001, "{half}");
    assert_eq!(lut.texels[7].to_f32(), 1.0);
}

#[test]
fn reads_1d_cubes_before_3d_sizes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("curve.cube");
    let rows = [[1.0, 1.0, 1.0], [0.0, 0.0, 0.0], [0.5, 0.5, 0.5]];
    std::fs::write(&path, cube_text("LUT_3D_SIZE 2\nLUT_1D_SIZE 3\n", &rows)).unwrap();
    let lut = load_cube(&path).unwrap();
    assert_eq!((lut.dim, lut.size), (LutDim::D1, 3));
    assert_eq!(lut.texels[0].to_f32(), 1.0);
    assert_eq!(lut.texels[4].to_f32(), 0.0);
}

#[test]
fn rejects_broken_cubes() {
    let dir = tempfile::tempdir().unwrap();
    let write = |name: &str, text: &str| {
        let path = dir.path().join(name);
        std::fs::write(&path, text).unwrap();
        path
    };
    for (name, text) in [
        ("short.cube", "LUT_3D_SIZE 2\n0 0 0\n"),
        ("size.cube", "LUT_3D_SIZE x\n"),
        ("empty.cube", "LUT_1D_SIZE 0\n0 0 0\n"),
        ("domain.cube", "LUT_1D_SIZE 1\nDOMAIN_MIN 1 0 0\n0 0 0\n"),
    ] {
        assert!(
            matches!(load_cube(&write(name, text)), Err(ContentError::BadLut)),
            "{name}"
        );
    }
    assert!(matches!(
        load_cube(&dir.path().join("none.cube")),
        Err(ContentError::Io(_))
    ));
}

#[test]
fn reads_png_tables_tile_by_tile() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("look.png");
    let mut rgba = vec![0; 512 * 512 * 4];
    let tile_one_origin = 64 * 4;
    rgba[tile_one_origin..tile_one_origin + 4].copy_from_slice(&[255, 0, 0, 255]);
    let frame = Frame {
        width: 512,
        height: 512,
        rgba,
    };
    std::fs::write(&path, encode_png(&frame).unwrap()).unwrap();
    let lut = load_lut(&path).unwrap();
    assert_eq!((lut.dim, lut.size), (LutDim::D3, 64));
    let first_of_blue_one = 64 * 64 * 4;
    assert_eq!(lut.texels[first_of_blue_one].to_f32(), 1.0);
    assert_eq!(lut.texels[first_of_blue_one + 1].to_f32(), 0.0);
    let small = dir.path().join("small.png");
    let frame = Frame {
        width: 64,
        height: 64,
        rgba: vec![0; 64 * 64 * 4],
    };
    std::fs::write(&small, encode_png(&frame).unwrap()).unwrap();
    assert!(matches!(load_png_lut(&small), Err(ContentError::BadLut)));
}
