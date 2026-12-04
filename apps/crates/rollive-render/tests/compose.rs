use rollive_render::{ItemFades, Nested, compose, compose_moved, nested_layers};
use rollive_scene::{
    Affine, BlendMode, LegacyLayout, MovedItem, ScaleFilter, SceneCollection, SceneId, SourceKind,
    SourceSize, Transform,
};

const BASE: (u32, u32) = (1920, 1080);

fn color() -> SourceKind {
    SourceKind::color()
}

fn drawn(c: &SceneCollection, scene: SceneId) -> rollive_render::Composition {
    compose(c, scene, BASE, &ItemFades::default())
}

#[test]
fn visible_video_items_in_order_with_their_compositing() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    let bg = c.add_source(s, "bg", color()).unwrap();
    let mic = SourceKind::AudioInput {
        device_id: String::new(),
        downmix: true,
        channel_map: Vec::new(),
    };
    c.add_source(s, "mic", mic).unwrap();
    let cam = c.add_source(s, "cam", color()).unwrap();
    let hidden = c.add_source(s, "hidden", color()).unwrap();
    let items: Vec<_> = c.scene(s).unwrap().items.iter().map(|i| i.id).collect();
    c.edit_item(s, items[3], |i| i.visible = false).unwrap();
    c.edit_item(s, items[2], |i| {
        i.blend_mode = BlendMode::Screen;
        i.scale_filter = ScaleFilter::Area;
    })
    .unwrap();
    let draws = drawn(&c, s).draws;
    let ids: Vec<_> = draws.iter().map(|d| d.source).collect();
    assert_eq!(ids, [bg, cam]);
    assert!(!ids.contains(&hidden));
    assert_eq!(draws[0].transform, Transform::native());
    assert_eq!(draws[0].parent, Affine::IDENTITY);
    assert_eq!(draws[1].blend_mode, BlendMode::Screen);
    assert_eq!(draws[1].scale_filter, ScaleFilter::Area);
}

#[test]
fn items_waiting_for_their_old_layout_are_not_drawn() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "cam", color()).unwrap();
    let item = c.scene(s).unwrap().items[0].id;
    let waiting = Transform {
        pending: Some(LegacyLayout {
            crop_in_box: true,
            rotated_around_center: false,
        }),
        ..Transform::native()
    };
    c.set_transform(s, item, waiting).unwrap();
    assert_eq!(drawn(&c, s).draws.len(), 0);
}

#[test]
fn nested_scenes_become_canvas_sized_textures_drawn_like_any_source() {
    let mut c = SceneCollection::new("Outer");
    let outer = c.program;
    let inner = c.add_scene("Inner");
    let deepest = c.add_scene("Deepest");
    c.add_source(deepest, "cam", color()).unwrap();
    let shows_deepest = c
        .add_source(inner, "deepest", SourceKind::Scene { scene: deepest })
        .unwrap();
    let nested = c
        .add_source(outer, "nested", SourceKind::Scene { scene: inner })
        .unwrap();
    c.add_source(outer, "again", SourceKind::Scene { scene: inner })
        .unwrap();
    let composition = drawn(&c, outer);
    assert_eq!(composition.draws.len(), 2);
    assert_eq!(composition.draws[0].source, nested);
    assert_eq!(
        composition.nested[0],
        Nested {
            source: nested,
            scene: inner,
            size: BASE,
        }
    );
    let layers = nested_layers(&c, &composition.nested, BASE, &ItemFades::default());
    let order: Vec<_> = layers.iter().map(|(n, _)| n.source).collect();
    assert_eq!(order.len(), 3);
    assert_eq!(order[0], shows_deepest);
    assert_eq!(order[1], nested);
}

#[test]
fn groups_draw_their_items_through_the_group_matrix_unless_they_need_a_texture() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    let cam = c.add_source(s, "cam", color()).unwrap();
    let item = c.scene(s).unwrap().items[0].id;
    let sizes = [SourceSize {
        source: cam,
        width: 100,
        height: 100,
    }];
    let group = c.group_items(s, &[item], "G", &sizes).unwrap();
    let moved = Transform {
        x: 300.0,
        ..c.item(s, group).unwrap().transform
    };
    c.set_transform(s, group, moved).unwrap();
    let composition = drawn(&c, s);
    assert_eq!(composition.nested.len(), 0);
    assert_eq!(composition.draws[0].source, cam);
    assert_eq!(composition.draws[0].parent.apply((0.0, 0.0)), (300.0, 0.0));
    c.edit_item(s, group, |i| i.blend_mode = BlendMode::Additive)
        .unwrap();
    let composition = drawn(&c, s);
    assert_eq!(composition.nested.len(), 1);
    assert_eq!(composition.nested[0].size, (100, 100));
    assert_ne!(composition.draws[0].source, cam);
}

#[test]
fn missing_scenes_draw_nothing_and_the_program_draws_its_snapshot() {
    let nothing = drawn(&SceneCollection::new("A"), SceneId::new());
    assert_eq!(nothing.draws.len(), 0);
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "bg", color()).unwrap();
    c.snapshot_program(true).unwrap();
    c.add_source(s, "more", color()).unwrap();
    assert_eq!(drawn(&c, s).draws.len(), 1);
    c.clear_snapshot();
    assert_eq!(drawn(&c, s).draws.len(), 2);
}

#[test]
fn moved_items_draw_at_their_own_layout_and_opacity() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "cam", color()).unwrap();
    let nested = c.add_scene("N");
    c.add_source(s, "nested", SourceKind::Scene { scene: nested })
        .unwrap();
    let mut items: Vec<MovedItem> = c
        .scene(s)
        .unwrap()
        .items
        .iter()
        .map(|item| MovedItem {
            item: item.clone(),
            opacity: 0.25,
        })
        .collect();
    items[0].item.transform.x = 40.0;
    let composed = compose_moved(&c, &items, BASE, &ItemFades::default());
    assert_eq!(composed.draws.len(), 2);
    assert!((composed.draws[0].transform.x - 40.0).abs() < f32::EPSILON);
    assert!((composed.draws[1].alpha - 0.25).abs() < f32::EPSILON);
    assert_eq!(composed.nested[0].scene, nested);
}
