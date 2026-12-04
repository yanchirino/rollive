use rollive_setup::{AppPrefs, MultiviewLayout, MultiviewPrefs, MultiviewTile, multiview_cells};

fn tiles(layout: MultiviewLayout) -> Vec<(MultiviewTile, [f32; 4])> {
    multiview_cells(layout)
        .into_iter()
        .map(|c| (c.tile, [c.x, c.y, c.width, c.height]))
        .collect()
}

const LAYOUTS: [MultiviewLayout; 10] = [
    MultiviewLayout::HorizontalTop8,
    MultiviewLayout::HorizontalBottom8,
    MultiviewLayout::VerticalLeft8,
    MultiviewLayout::VerticalRight8,
    MultiviewLayout::HorizontalTop18,
    MultiviewLayout::HorizontalTop24,
    MultiviewLayout::ScenesOnly4,
    MultiviewLayout::ScenesOnly9,
    MultiviewLayout::ScenesOnly16,
    MultiviewLayout::ScenesOnly25,
];

fn scene(index: u32) -> MultiviewTile {
    MultiviewTile::Scene { index }
}

#[test]
fn every_layout_fills_the_area_without_overlaps() {
    for layout in LAYOUTS {
        let cells = multiview_cells(layout);
        let big = usize::from(!layout.scenes_only()) * 2;
        assert_eq!(cells.len(), layout.scenes() + big, "{layout:?}");
        let area: f32 = cells.iter().map(|c| c.width * c.height).sum();
        // The 24-scene layout leaves the sides of the preview and program row empty.
        let expected = if layout == MultiviewLayout::HorizontalTop24 {
            8.0 / 9.0
        } else {
            1.0
        };
        assert!((area - expected).abs() < 1e-4, "{layout:?} covers {area}");
        for c in &cells {
            assert!(c.x >= 0.0 && c.y >= 0.0, "{layout:?}");
            assert!(
                c.x + c.width <= 1.0 + 1e-4 && c.y + c.height <= 1.0 + 1e-4,
                "{layout:?}"
            );
        }
    }
}

#[test]
fn layouts_place_preview_program_and_scenes() {
    let top = tiles(MultiviewLayout::HorizontalTop8);
    assert_eq!(top[0], (MultiviewTile::Preview, [0.0, 0.0, 0.5, 0.5]));
    assert_eq!(top[1], (MultiviewTile::Program, [0.5, 0.0, 0.5, 0.5]));
    assert_eq!(top[2], (scene(0), [0.0, 0.5, 0.25, 0.25]));
    assert_eq!(top[9], (scene(7), [0.75, 0.75, 0.25, 0.25]));
    let bottom = tiles(MultiviewLayout::HorizontalBottom8);
    assert_eq!(bottom[0].1, [0.0, 0.5, 0.5, 0.5]);
    assert_eq!(bottom[2].1, [0.0, 0.0, 0.25, 0.25]);
    let left = tiles(MultiviewLayout::VerticalLeft8);
    assert_eq!(left[0].1, [0.0, 0.5, 0.5, 0.5]);
    assert_eq!(left[1].1, [0.0, 0.0, 0.5, 0.5]);
    assert_eq!(left[3].1, [0.75, 0.0, 0.25, 0.25]);
    let right = tiles(MultiviewLayout::VerticalRight8);
    assert_eq!(right[1].1, [0.5, 0.0, 0.5, 0.5]);
    assert_eq!(right[2].1, [0.0, 0.0, 0.25, 0.25]);
    let third = 1.0 / 3.0;
    let wide = tiles(MultiviewLayout::HorizontalTop24);
    assert_eq!(wide[0].1, [third / 2.0, 0.0, third, third]);
    assert_eq!(wide[2].1, [0.0, third, third / 2.0, third / 2.0]);
    let eighteen = tiles(MultiviewLayout::HorizontalTop18);
    assert_eq!(eighteen[2].1, [0.0, 0.5, 0.5 / 3.0, 0.5 / 3.0]);
    let four = tiles(MultiviewLayout::ScenesOnly4);
    assert_eq!(
        four,
        [
            (scene(0), [0.0, 0.0, 0.5, 0.5]),
            (scene(1), [0.5, 0.0, 0.5, 0.5]),
            (scene(2), [0.0, 0.5, 0.5, 0.5]),
            (scene(3), [0.5, 0.5, 0.5, 0.5]),
        ]
    );
}

#[test]
fn multiview_and_studio_mode_are_app_preferences() {
    let prefs = MultiviewPrefs::default();
    assert!(prefs.labels && prefs.safe_area && prefs.click_to_switch);
    let old: AppPrefs =
        serde_json::from_value(serde_json::json!({"studioModeDefault": true})).unwrap();
    assert!(old.studio_mode);
    assert_eq!(old.multiview.layout, MultiviewLayout::HorizontalTop8);
}
