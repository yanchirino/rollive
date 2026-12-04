use rollive_scene::{
    Bounds, SceneCollection, SceneError, SceneId, SceneItemId, SceneKind, SourceId, SourceKind,
    SourceSize, Transform, item_matrix,
};

const TOLERANCE: f32 = 0.01;
const UNIT: [(f32, f32); 4] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)];

struct Stage {
    c: SceneCollection,
    scene: SceneId,
    items: Vec<SceneItemId>,
    sizes: Vec<SourceSize>,
}

/// A 100×50 camera at (100, 100) and a 20×20 frame at (300, 50).
fn stage() -> Stage {
    let mut c = SceneCollection::new("A");
    let scene = c.program;
    let cam = c.add_source(scene, "cam", SourceKind::color()).unwrap();
    let frame = c.add_source(scene, "frame", SourceKind::color()).unwrap();
    let items: Vec<SceneItemId> = c.scene(scene).unwrap().items.iter().map(|i| i.id).collect();
    let at = |x, y| Transform {
        x,
        y,
        ..Transform::native()
    };
    c.set_transform(scene, items[0], at(100.0, 100.0)).unwrap();
    c.set_transform(scene, items[1], at(300.0, 50.0)).unwrap();
    let size = |source: SourceId, width, height| SourceSize {
        source,
        width,
        height,
    };
    let sizes = vec![size(cam, 100, 50), size(frame, 20, 20)];
    Stage {
        c,
        scene,
        items,
        sizes,
    }
}

fn corners(c: &SceneCollection, scene: SceneId, sizes: &[SourceSize]) -> Vec<(f32, f32)> {
    c.scene(scene)
        .unwrap()
        .items
        .iter()
        .flat_map(|item| {
            let size = sizes
                .iter()
                .find(|s| s.source == item.source)
                .map_or((0, 0), |s| (s.width, s.height));
            let frame = item_matrix(&item.transform, size).frame;
            UNIT.map(|corner| frame.apply(corner))
        })
        .collect()
}

fn close(a: &[(f32, f32)], b: &[(f32, f32)]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(p, q)| (p.0 - q.0).abs() < TOLERANCE && (p.1 - q.1).abs() < TOLERANCE)
}

#[test]
fn grouping_keeps_every_item_in_place_and_fits_the_group_box() {
    let Stage {
        mut c,
        scene,
        items,
        sizes,
    } = stage();
    let before = corners(&c, scene, &sizes);
    let group = c.group_items(scene, &items, "G", &sizes).unwrap();
    let parent = c.scene(scene).unwrap();
    assert_eq!(parent.items.len(), 1);
    assert_eq!(parent.items[0].id, group);
    let holder = c.source(parent.items[0].source).unwrap().clone();
    let SourceKind::Group {
        scene: inner,
        width,
        height,
    } = holder.kind
    else {
        panic!("not a group");
    };
    assert_eq!((width, height), (220, 100));
    assert_eq!(c.scene(inner).unwrap().kind, SceneKind::Group);
    let group_t = c.item(scene, group).unwrap().transform;
    assert_eq!((group_t.x, group_t.y), (100.0, 50.0));
    let matrix = item_matrix(&group_t, (width, height)).draw;
    let shown: Vec<(f32, f32)> = corners(&c, inner, &sizes)
        .into_iter()
        .map(|p| matrix.apply(p))
        .collect();
    assert!(close(&shown, &before));
}

#[test]
fn ungrouping_a_turned_group_folds_its_rotation_into_each_item() {
    let Stage {
        mut c,
        scene,
        items,
        sizes,
    } = stage();
    let group = c.group_items(scene, &items, "G", &sizes).unwrap();
    let turned = Transform {
        rotation: 15.0,
        x: 200.0,
        ..c.item(scene, group).unwrap().transform
    };
    c.set_transform(scene, group, turned).unwrap();
    let source = c.item(scene, group).unwrap().source;
    let SourceKind::Group {
        scene: inner,
        width,
        height,
    } = c.source(source).unwrap().kind
    else {
        panic!("not a group");
    };
    let matrix = item_matrix(&turned, (width, height)).draw;
    let shown: Vec<(f32, f32)> = corners(&c, inner, &sizes)
        .into_iter()
        .map(|p| matrix.apply(p))
        .collect();
    c.ungroup(scene, group).unwrap();
    let parent = c.scene(scene).unwrap();
    assert_eq!(parent.items.len(), 2);
    assert!(
        parent
            .items
            .iter()
            .all(|i| (i.transform.rotation - 15.0).abs() < 1e-4)
    );
    assert!(close(&corners(&c, scene, &sizes), &shown));
    assert_eq!(c.scenes.len(), 1);
    assert!(c.source(source).is_err());
    assert_eq!(
        c.ungroup(scene, parent.items[0].id),
        Err(SceneError::NotAGroup)
    );
}

#[test]
fn group_box_follows_its_items_and_moves_to_keep_them() {
    let Stage {
        mut c,
        scene,
        items,
        sizes,
    } = stage();
    let group = c.group_items(scene, &items, "G", &sizes).unwrap();
    let source = c.item(scene, group).unwrap().source;
    let inner = c.source(source).unwrap().kind.nested_scene().unwrap();
    let child = c.scene(inner).unwrap().items[1].id;
    let far = Transform {
        x: 500.0,
        y: 0.0,
        ..Transform::native()
    };
    c.set_transform(inner, child, far).unwrap();
    c.resize_group(inner, &sizes).unwrap();
    let SourceKind::Group { width, height, .. } = c.source(source).unwrap().kind else {
        panic!("not a group");
    };
    assert_eq!((width, height), (520, 100));
    assert_eq!(c.item(scene, group).unwrap().transform.y, 50.0);
}

#[test]
fn groups_refuse_bad_requests() {
    let Stage {
        mut c,
        scene,
        items,
        sizes,
    } = stage();
    assert_eq!(
        c.group_items(scene, &[], "G", &sizes),
        Err(SceneError::EmptyGroup)
    );
    let ghost = [SceneItemId::new()];
    assert_eq!(
        c.group_items(scene, &ghost, "G", &sizes),
        Err(SceneError::ItemNotFound)
    );
    let group = c.group_items(scene, &items[..1], "G", &sizes).unwrap();
    assert_eq!(
        c.group_items(scene, &[group], "H", &sizes),
        Err(SceneError::NestedGroup)
    );
    let source = c.item(scene, group).unwrap().source;
    assert_eq!(
        c.add_reference(scene, source),
        Err(SceneError::GroupAlreadyInScene)
    );
    let other = c.add_scene("B");
    c.add_reference(other, source).unwrap();
    let inner = c.source(source).unwrap().kind.nested_scene().unwrap();
    assert!(c.set_program(inner).is_err());
    assert!(c.set_preview(Some(inner)).is_err());
    c.remove_source(source).unwrap();
    assert!(c.scene(inner).is_err());
    assert_eq!(
        c.resize_group(inner, &sizes),
        Err(SceneError::SceneNotFound)
    );
}

#[test]
fn removing_the_last_group_item_drops_the_group_and_its_own_sources() {
    let Stage {
        mut c,
        scene,
        items,
        sizes,
    } = stage();
    let group = c.group_items(scene, &items, "G", &sizes).unwrap();
    let duplicate = c.duplicate(scene, group, scene).unwrap();
    assert_eq!(c.scenes.len(), 3);
    c.remove_item(scene, group).unwrap();
    c.remove_item(scene, duplicate).unwrap();
    assert_eq!(c.scenes.len(), 1);
    assert_eq!(c.sources.len(), 0);
}

#[test]
fn boxed_groups_keep_their_position_when_resized() {
    let Stage {
        mut c,
        scene,
        items,
        sizes,
    } = stage();
    let group = c.group_items(scene, &items, "G", &sizes).unwrap();
    let boxed = Transform {
        bounds: Bounds::Fit,
        width: 440.0,
        height: 200.0,
        ..c.item(scene, group).unwrap().transform
    };
    c.set_transform(scene, group, boxed).unwrap();
    let source = c.item(scene, group).unwrap().source;
    let inner = c.source(source).unwrap().kind.nested_scene().unwrap();
    c.resize_group(inner, &sizes).unwrap();
    assert_eq!(c.item(scene, group).unwrap().transform, boxed);
}
