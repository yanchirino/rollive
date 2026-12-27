use rollive_scene::{
    SceneCollection, SceneCommand, SceneError, SceneId, SceneItem, SceneKind, SourceId, SourceKind,
    SourceSize, Transform, item_matrix,
};

const MAIN: (u32, u32) = (1920, 1080);
const CANVAS: (f32, f32) = (1080.0, 1920.0);
const TOLERANCE: f32 = 0.75;

fn size(source: SourceId, width: u32, height: u32) -> SourceSize {
    SourceSize {
        source,
        width,
        height,
    }
}

/// Scene "A" with a full-screen camera, a microphone and a 200×100 logo in the bottom right
/// corner, and an empty scene "B".
fn stage() -> (SceneCollection, SceneId, SceneId, Vec<SourceSize>) {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    let b = c.add_scene("B");
    let cam = c.add_source(a, "cam", SourceKind::color()).unwrap();
    let mic = SourceKind::AudioInput {
        device_id: "m".into(),
        downmix: true,
        channel_map: Vec::new(),
    };
    c.add_source(a, "mic", mic).unwrap();
    let logo = c.add_source(a, "logo", SourceKind::color()).unwrap();
    let items = c.scene(a).unwrap().items.clone();
    c.set_transform(a, items[0].id, Transform::fill(1920.0, 1080.0))
        .unwrap();
    let corner = Transform {
        x: 1720.0,
        y: 980.0,
        ..Transform::native()
    };
    c.set_transform(a, items[2].id, corner).unwrap();
    (c, a, b, vec![size(cam, 1920, 1080), size(logo, 200, 100)])
}

fn vertical_scene(c: &SceneCollection, name: &str) -> SceneId {
    c.scenes
        .iter()
        .find(|s| s.kind == SceneKind::Vertical && s.name == name)
        .unwrap()
        .id
}

fn on_air(c: &SceneCollection) -> (SceneId, SceneId) {
    (c.program, c.vertical.unwrap().program)
}

/// Left, top, right and bottom of what the item shows.
fn shown(item: &SceneItem, sizes: &[SourceSize]) -> [f32; 4] {
    let size = sizes
        .iter()
        .find(|s| s.source == item.source)
        .map_or((0, 0), |s| (s.width, s.height));
    let frame = item_matrix(&item.transform, size).frame;
    let (a, b) = (frame.apply((0.0, 0.0)), frame.apply((1.0, 1.0)));
    [a.0, a.1, b.0, b.1]
}

fn assert_close(a: [f32; 4], b: [f32; 4]) {
    assert!(
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < TOLERANCE),
        "{a:?} is not {b:?}"
    );
}

#[test]
fn seeding_mirrors_the_main_scenes_without_audio() {
    let (mut c, a, _, sizes) = stage();
    let main = c.scene(a).unwrap().clone();
    c.create_vertical(MAIN, &sizes).unwrap();

    let names: Vec<&str> = c
        .scenes
        .iter()
        .filter(|s| s.kind == SceneKind::Vertical)
        .map(|s| s.name.as_str())
        .collect();
    assert_eq!(names, ["A", "B"]);
    assert_eq!(c.vertical.unwrap().program, vertical_scene(&c, "A"));
    assert_eq!(c.vertical.unwrap().size(), (1080, 1920));

    let seeded = &c.scene(vertical_scene(&c, "A")).unwrap().items;
    let sources: Vec<SourceId> = seeded.iter().map(|i| i.source).collect();
    assert_eq!(sources, [main.items[0].source, main.items[2].source]);
    assert_eq!(*c.scene(a).unwrap(), main);
    assert_eq!(
        c.create_vertical(MAIN, &sizes),
        Err(SceneError::VerticalExists)
    );
}

#[test]
fn seeding_covers_with_backgrounds_uncut_and_keeps_overlays_in_place() {
    let (mut c, _, _, sizes) = stage();
    c.create_vertical(MAIN, &sizes).unwrap();
    let items = &c.scene(vertical_scene(&c, "A")).unwrap().items;

    let background = item_matrix(&items[0].transform, (1920, 1080));
    assert_close(background.uv, [0.0, 0.0, 1.0, 1.0]);
    let (left, top) = background.draw.apply((0.0, 0.0));
    let (right, bottom) = background.draw.apply(background.content);
    let width = CANVAS.1 * 1920.0 / 1080.0;
    let margin = (width - CANVAS.0) / 2.0;
    assert_close(
        [left, top, right, bottom],
        [-margin, 0.0, CANVAS.0 + margin, CANVAS.1],
    );

    assert_close(
        shown(&items[1], &sizes),
        [CANVAS.0 - 200.0, CANVAS.1 - 100.0, CANVAS.0, CANVAS.1],
    );
}

#[test]
fn each_canvas_switches_and_edits_on_its_own() {
    let (mut c, a, b, sizes) = stage();
    c.create_vertical(MAIN, &sizes).unwrap();
    c.link_vertical(false).unwrap();
    let (va, vb) = (vertical_scene(&c, "A"), vertical_scene(&c, "B"));

    c.set_program(b).unwrap();
    assert_eq!((c.program, c.vertical.unwrap().program), (b, va));
    c.set_program(vb).unwrap();
    c.set_program(a).unwrap();
    assert_eq!((c.program, c.vertical.unwrap().program), (a, vb));

    let main = c.scene(a).unwrap().clone();
    let item = c.scene(va).unwrap().items[0].id;
    c.set_transform(va, item, Transform::native()).unwrap();
    assert_eq!(*c.scene(a).unwrap(), main);
}

#[test]
fn seeded_groups_are_independent() {
    let (mut c, a, _, sizes) = stage();
    let items: Vec<_> = c.scene(a).unwrap().items.iter().map(|i| i.id).collect();
    c.group_items(a, &[items[0], items[2]], "group", &sizes)
        .unwrap();
    c.create_vertical(MAIN, &sizes).unwrap();

    let group_in = |c: &SceneCollection, scene: SceneId| {
        c.scene(scene)
            .unwrap()
            .items
            .iter()
            .find_map(|i| c.source(i.source).unwrap().kind.nested_scene())
            .unwrap()
    };
    let main_group = group_in(&c, a);
    let seeded_group = group_in(&c, vertical_scene(&c, "A"));
    assert_ne!(main_group, seeded_group);

    c.remove_vertical();
    assert!(c.scene(main_group).is_ok());
    assert!(c.scene(seeded_group).is_err());
}

#[test]
fn linked_canvases_switch_and_cue_together_by_row() {
    let (mut c, a, b, sizes) = stage();
    let lone = c.add_scene("lone");
    assert_eq!(c.link_vertical(true), Err(SceneError::NoVertical));
    c.create_vertical(MAIN, &sizes).unwrap();
    assert!(c.vertical.unwrap().linked);
    let (va, vb) = (vertical_scene(&c, "A"), vertical_scene(&c, "B"));
    c.remove_scene(vertical_scene(&c, "lone")).unwrap();

    c.set_program(b).unwrap();
    assert_eq!(on_air(&c), (b, vb));
    c.set_program(va).unwrap();
    assert_eq!(on_air(&c), (a, va));
    c.set_program(lone).unwrap();
    assert_eq!(on_air(&c), (lone, va));

    c.set_preview(Some(vb)).unwrap();
    assert_eq!(
        (c.preview, c.vertical.unwrap().preview),
        (Some(b), Some(vb))
    );
    c.set_preview(Some(lone)).unwrap();
    assert_eq!(c.vertical.unwrap().preview, Some(vb));
    c.set_preview(Some(b)).unwrap();
    c.apply(SceneCommand::Take { scene: b }).unwrap();
    assert_eq!(on_air(&c), (b, vb));
}

#[test]
fn reordering_a_list_changes_which_scenes_go_together() {
    let (mut c, a, b, sizes) = stage();
    c.create_vertical(MAIN, &sizes).unwrap();
    let (va, vb) = (vertical_scene(&c, "A"), vertical_scene(&c, "B"));
    let row = |c: &SceneCollection, id| c.scenes.iter().position(|s| s.id == id).unwrap();
    c.move_scene(row(&c, vb), row(&c, va)).unwrap();
    assert_eq!(on_air(&c), (a, va), "reordering alone switches nothing");

    c.set_program(b).unwrap();
    assert_eq!(on_air(&c), (b, va));
    c.set_program(vb).unwrap();
    assert_eq!(on_air(&c), (a, vb));
    c.set_preview(Some(b)).unwrap();
    assert_eq!(c.vertical.unwrap().preview, Some(va));

    c.rename_scene(b, "renamed").unwrap();
    assert_eq!(c.scene(va).unwrap().name, "A");
}

#[test]
fn a_vertical_scene_without_a_main_row_is_taken_on_its_own() {
    let (mut c, a, b, sizes) = stage();
    c.create_vertical(MAIN, &sizes).unwrap();
    let extra = c.add_vertical_scene("extra").unwrap();
    c.set_program(extra).unwrap();
    assert_eq!(on_air(&c), (a, extra));

    c.set_preview(Some(b)).unwrap();
    c.set_preview(Some(extra)).unwrap();
    assert_eq!(c.preview, Some(b));
    c.apply(SceneCommand::Take { scene: b }).unwrap();
    assert_eq!(on_air(&c), (b, extra));
}

#[test]
fn an_unlinked_canvas_takes_its_own_preview() {
    let (mut c, a, b, sizes) = stage();
    c.create_vertical(MAIN, &sizes).unwrap();
    c.link_vertical(false).unwrap();
    let (va, vb) = (vertical_scene(&c, "A"), vertical_scene(&c, "B"));

    c.set_preview(Some(vb)).unwrap();
    assert_eq!(c.preview, None);
    let left = c.programs();
    c.apply(SceneCommand::Take { scene: a }).unwrap();
    assert_eq!(on_air(&c), (a, vb));
    c.cue(left);
    assert_eq!(c.vertical.unwrap().preview, Some(va));

    c.set_program(b).unwrap();
    c.link_vertical(true).unwrap();
    assert_eq!(on_air(&c), (b, vb));
}

#[test]
fn snapshots_freeze_both_canvases_and_share_copies() {
    let (mut c, a, _, sizes) = stage();
    c.create_vertical(MAIN, &sizes).unwrap();
    let va = vertical_scene(&c, "A");
    c.snapshot_program(true).unwrap();
    assert_eq!(c.snapshot_sources.len(), 2);

    let item = c.scene(va).unwrap().items[0].id;
    let frozen = c.composed_scene(va).unwrap().clone();
    c.remove_item(va, item).unwrap();
    assert_eq!(*c.composed_scene(va).unwrap(), frozen);
    assert_eq!(
        frozen.items[0].source,
        c.composed_scene(a).unwrap().items[0].source
    );
    c.clear_snapshot();
    assert_eq!(c.composed_scene(va).unwrap().items.len(), 1);
}

#[test]
fn removing_the_canvas_keeps_what_the_main_scenes_show() {
    let (mut c, a, _, sizes) = stage();
    let before = c.clone();
    c.create_vertical(MAIN, &sizes).unwrap();
    let extra = c.add_vertical_scene("extra").unwrap();
    c.add_source(extra, "only here", SourceKind::color())
        .unwrap();
    c.remove_vertical();
    assert_eq!(c, before);
    assert_eq!(c.program, a);
}
