use rollive_scene::{
    Alignment, Bounds, Crop, Easing, EasingFunction, EasingKind, MovePath, MovePlan, MovePosition,
    MoveSettings, MoveSide, MovedItem, SceneCollection, SceneId, SceneItem, SceneItemId, Source,
    SourceId, SourceKind, SourceSize, Transform,
};

const CANVAS: (u32, u32) = (1920, 1080);
const SIDE: u32 = 100;
const LINEAR: Easing = Easing {
    kind: EasingKind::None,
    function: EasingFunction::Cubic,
};

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn add(c: &mut SceneCollection, kind: SourceKind) -> SourceId {
    let source = Source::new("s", kind);
    let id = source.id;
    c.sources.push(source);
    id
}

fn color(c: &mut SceneCollection, rgba: u32) -> SourceId {
    add(
        c,
        SourceKind::Color {
            rgba,
            width: SIDE,
            height: SIDE,
        },
    )
}

fn at(source: SourceId, x: f32, y: f32) -> SceneItem {
    SceneItem::new(
        source,
        Transform {
            x,
            y,
            ..Transform::native()
        },
    )
}

fn sizes(c: &SceneCollection) -> Vec<SourceSize> {
    c.sources
        .iter()
        .map(|s| SourceSize {
            source: s.id,
            width: SIDE,
            height: SIDE,
        })
        .collect()
}

/// Two new scenes holding `a` and `b`.
fn scenes(c: &mut SceneCollection, a: Vec<SceneItem>, b: Vec<SceneItem>) -> (SceneId, SceneId) {
    let mut fill = |items| {
        let id = c.add_scene("S");
        c.scenes.iter_mut().find(|s| s.id == id).unwrap().items = items;
        id
    };
    (fill(a), fill(b))
}

fn linear() -> MoveSettings {
    let mut settings = MoveSettings::default();
    settings.matched.easing = LINEAR;
    settings.appearing.path.easing = LINEAR;
    settings.disappearing.path.easing = LINEAR;
    settings
}

fn move_plan(c: &SceneCollection, ids: (SceneId, SceneId), settings: MoveSettings) -> MovePlan {
    MovePlan::new(c, (Some(ids.0), Some(ids.1)), CANVAS, &sizes(c), settings)
}

fn sources(items: &[MovedItem]) -> Vec<SourceId> {
    items.iter().map(|m| m.item.source).collect()
}

fn item_ids(items: &[MovedItem]) -> Vec<SceneItemId> {
    items.iter().map(|m| m.item.id).collect()
}

#[test]
fn defaults_follow_the_spec() {
    let settings = MoveSettings::default();
    assert_eq!(settings.matched, MovePath::default());
    assert_eq!(settings.matched.easing, Easing::CUBIC_IN_OUT);
    assert!(close(settings.matched.curve, 0.0));
    assert_eq!(settings.appearing.position, MovePosition::Left);
    assert_eq!(settings.disappearing.position, MovePosition::Right);
    assert_eq!(
        (settings.appearing.zoom, settings.appearing.fade),
        (0, false)
    );
    assert_eq!(settings.disappearing, MoveSide::disappearing());
    assert_eq!(settings.switch_point, 50);
    assert!(close(settings.switch_fraction(), 0.5));
    let side = MoveSide {
        zoom: 500,
        ..MoveSide::appearing()
    };
    assert!(close(side.zoom_factor(), 2.0));
}

#[test]
fn the_same_source_travels_with_eased_progress() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    let mut small = at(cam, 1000.0, 500.0);
    small.transform.scale_x = 0.5;
    small.transform.scale_y = 0.5;
    let ids = scenes(&mut c, vec![at(cam, 0.0, 0.0)], vec![small]);
    let plan = move_plan(&c, ids, MoveSettings::default());
    let x = |t: f32| plan.frame(t)[0].item.transform.x;
    assert!(close(x(0.0), 0.0) && close(x(1.0), 1000.0));
    assert!(close(x(0.25), 62.5));
    assert!(close(x(-1.0), 0.0) && close(x(2.0), 1000.0));
    let half = &plan.frame(0.5)[0];
    assert!(close(half.item.transform.scale_x, 0.75));
    assert!(close(half.opacity, 1.0));
    assert_eq!(plan.frame(0.5).len(), 1);
}

#[test]
fn the_top_duplicate_takes_the_match_and_the_other_appears() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    let (bottom, top) = (at(cam, 10.0, 10.0), at(cam, 20.0, 20.0));
    let ids = scenes(
        &mut c,
        vec![at(cam, 0.0, 0.0)],
        vec![bottom.clone(), top.clone()],
    );
    let plan = move_plan(&c, ids, MoveSettings::default());
    let end = plan.frame(1.0);
    assert_eq!(item_ids(&end), vec![bottom.id, top.id]);
    let start = plan.frame(0.0);
    let appearing = start.iter().find(|m| m.item.id == bottom.id).unwrap();
    assert!(close(appearing.item.transform.x, 0.0));
    assert!(close(appearing.item.transform.scale_x, 0.0));
    let matched = start.iter().find(|m| m.item.id != bottom.id).unwrap();
    assert!(close(matched.item.transform.x, 0.0) && close(matched.item.transform.y, 0.0));
}

#[test]
fn lookalikes_pair_and_swap_sources_at_the_switch_point() {
    let mut c = SceneCollection::new("A");
    let (x, y, other) = (color(&mut c, 1), color(&mut c, 1), color(&mut c, 2));
    let ids = scenes(&mut c, vec![at(x, 0.0, 0.0)], vec![at(y, 50.0, 0.0)]);
    let plan = move_plan(&c, ids, MoveSettings::default());
    assert_eq!(sources(&plan.frame(0.4)), vec![x]);
    assert_eq!(sources(&plan.frame(0.6)), vec![y]);
    let mut c2 = SceneCollection::new("A");
    c2.sources.clone_from(&c.sources);
    let ids = scenes(&mut c2, vec![at(x, 0.0, 0.0)], vec![at(other, 0.0, 0.0)]);
    assert_eq!(
        move_plan(&c2, ids, MoveSettings::default())
            .frame(0.5)
            .len(),
        2
    );
}

#[test]
fn a_same_source_partner_is_never_taken_by_a_lookalike() {
    let mut c = SceneCollection::new("A");
    let (one, twin) = (color(&mut c, 1), color(&mut c, 1));
    let a = at(one, 0.0, 0.0);
    let (b_one, b_twin) = (at(one, 5.0, 5.0), at(twin, 9.0, 9.0));
    let ids = scenes(&mut c, vec![a.clone()], vec![b_one.clone(), b_twin.clone()]);
    let shown = item_ids(&move_plan(&c, ids, MoveSettings::default()).frame(0.0));
    assert!(shown.contains(&a.id) && shown.contains(&b_twin.id));
    assert!(!shown.contains(&b_one.id));
}

#[test]
fn hidden_items_scenes_and_groups_never_pair() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    let mut hidden = at(cam, 0.0, 0.0);
    hidden.visible = false;
    let nested = c.add_scene("N");
    let (s1, s2) = (
        add(&mut c, SourceKind::Scene { scene: nested }),
        add(&mut c, SourceKind::Scene { scene: nested }),
    );
    let group = SourceKind::Group {
        scene: nested,
        width: 10,
        height: 10,
    };
    let (g1, g2) = (add(&mut c, group.clone()), add(&mut c, group));
    let a = vec![hidden, at(s1, 0.0, 0.0), at(g1, 0.0, 0.0)];
    let b = vec![at(cam, 0.0, 0.0), at(s2, 0.0, 0.0), at(g2, 0.0, 0.0)];
    let ids = scenes(&mut c, a, b);
    assert_eq!(
        move_plan(&c, ids, MoveSettings::default()).frame(0.5).len(),
        5
    );
}

#[test]
fn black_has_no_items_so_everything_appears() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    c.scenes[0].items = vec![at(cam, 500.0, 300.0)];
    let to = c.program;
    let plan = MovePlan::new(&c, (None, Some(to)), CANVAS, &[], MoveSettings::default());
    let start = &plan.frame(0.0)[0].item.transform;
    assert!(close(start.x, 0.0) && close(start.y, 300.0) && close(start.scale_x, 0.0));
    let gone = MovePlan::new(&c, (Some(to), None), CANVAS, &[], MoveSettings::default());
    assert!(close(gone.frame(1.0)[0].item.transform.x, 1920.0));
}

#[test]
fn rotation_takes_the_short_way_and_the_crop_whole_pixels() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    let mut a = at(cam, 0.0, 0.0);
    a.transform.rotation = 350.0;
    let mut b = at(cam, 0.0, 0.0);
    b.transform.rotation = 10.0;
    b.transform.crop = Crop {
        left: 15.0,
        ..Crop::default()
    };
    let ids = scenes(&mut c, vec![a], vec![b]);
    let half = move_plan(&c, ids, linear()).frame(0.5);
    let t = &half[0].item.transform;
    assert!(close(t.rotation, 360.0));
    assert!(close(t.crop.left, 8.0));
    let quarter = move_plan(&c, ids, linear()).frame(0.25);
    assert!(close(quarter[0].item.transform.rotation, 355.0));
}

#[test]
fn a_curve_bends_the_path_away_from_the_centre() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    let ids = scenes(
        &mut c,
        vec![at(cam, 0.0, 0.0)],
        vec![at(cam, 1000.0, 800.0)],
    );
    let mut settings = linear();
    settings.matched.curve = 1.0;
    let t = move_plan(&c, ids, settings).frame(0.5)[0].item.transform;
    assert!(close(t.x, 100.0) && close(t.y, -100.0));
    let ends = move_plan(&c, ids, settings);
    assert!(close(ends.frame(1.0)[0].item.transform.x, 1000.0));
    let ids = scenes(
        &mut c,
        vec![at(cam, 1800.0, 1000.0)],
        vec![at(cam, 1900.0, 1050.0)],
    );
    let t = move_plan(&c, ids, settings).frame(0.5)[0].item.transform;
    assert!(t.x > 1850.0 && t.y > 1025.0);
}

#[test]
fn a_missing_box_becomes_one_around_the_picture_and_anchors_meet() {
    let mut c = SceneCollection::new("A");
    let cam = color(&mut c, 1);
    let corner = SceneItem::new(
        cam,
        Transform {
            x: 1000.0,
            ..Transform::fill(400.0, 200.0)
        },
    );
    let ids = scenes(&mut c, vec![at(cam, 0.0, 0.0)], vec![corner]);
    let start = move_plan(&c, ids, linear()).frame(0.0)[0].item.transform;
    assert_eq!(start.bounds, Bounds::Fit);
    assert!(close(start.width, 100.0) && close(start.scale_x, 1.0));
    let half = move_plan(&c, ids, linear()).frame(0.5)[0].item.transform;
    assert!(close(half.width, 250.0) && close(half.x, 500.0));
    let unknown = MovePlan::new(&c, (Some(ids.0), Some(ids.1)), CANVAS, &[], linear());
    assert_eq!(unknown.frame(0.0)[0].item.transform.bounds, Bounds::None);

    let mut centred = at(cam, 500.0, 500.0);
    centred.transform.pos_align = Alignment::CENTER;
    let ids = scenes(&mut c, vec![at(cam, 0.0, 0.0)], vec![centred]);
    let start = move_plan(&c, ids, linear()).frame(0.0)[0].item.transform;
    assert_eq!(start.pos_align, Alignment::CENTER);
    assert!(close(start.x, 50.0) && close(start.y, 50.0));
}

/// Where an item laid out by `transform` starts when it appears from `position` at `zoom`.
fn appearing_start(transform: Transform, position: MovePosition, zoom: u32) -> Transform {
    let mut c = SceneCollection::new("A");
    let logo = color(&mut c, 1);
    let ids = scenes(&mut c, Vec::new(), vec![SceneItem::new(logo, transform)]);
    let mut settings = linear();
    settings.appearing = MoveSide {
        position,
        zoom,
        ..MoveSide::appearing()
    };
    move_plan(&c, ids, settings).frame(0.0)[0].item.transform
}

#[test]
fn appearing_items_start_just_out_of_sight() {
    let logo = Transform {
        x: 500.0,
        y: 300.0,
        ..Transform::native()
    };
    let expect = |position, x: f32, y: f32| {
        let t = appearing_start(logo, position, 100);
        assert!(close(t.x, x) && close(t.y, y), "{position:?} {t:?}");
    };
    expect(MovePosition::InPlace, 500.0, 300.0);
    expect(MovePosition::Center, 910.0, 490.0);
    expect(MovePosition::Left, -100.0, 300.0);
    expect(MovePosition::Right, 1920.0, 300.0);
    expect(MovePosition::Top, 500.0, -100.0);
    expect(MovePosition::Bottom, 500.0, 1080.0);
    expect(MovePosition::TopLeft, -100.0, -100.0);
    expect(MovePosition::TopRight, 1920.0, -100.0);
    expect(MovePosition::BottomLeft, -100.0, 1080.0);
    expect(MovePosition::BottomRight, 1920.0, 1080.0);
    expect(
        MovePosition::AwayFromCenter,
        -100.0,
        300.0 - 600.0 * 190.0 / 410.0,
    );
    let centred = Transform {
        x: 910.0,
        y: 490.0,
        ..logo
    };
    let t = appearing_start(centred, MovePosition::AwayFromCenter, 100);
    assert!(close(t.x, -100.0) && close(t.y, 490.0));
}

#[test]
fn rotation_alignment_and_zoom_shape_the_way_out_of_sight() {
    let logo = Transform {
        x: 500.0,
        y: 300.0,
        ..Transform::native()
    };
    let turned = Transform {
        rotation: 90.0,
        ..logo
    };
    assert!(close(
        appearing_start(turned, MovePosition::Right, 100).x,
        2020.0
    ));
    assert!(close(
        appearing_start(turned, MovePosition::Left, 100).x,
        0.0
    ));
    let centred = Transform {
        pos_align: Alignment::CENTER,
        ..logo
    };
    assert!(close(
        appearing_start(centred, MovePosition::Left, 100).x,
        -50.0
    ));
    let double = appearing_start(logo, MovePosition::Left, 200);
    assert!(close(double.x, -200.0) && close(double.scale_x, 2.0));
    let boxed = Transform {
        x: 500.0,
        ..Transform::fill(400.0, 200.0)
    };
    let half = appearing_start(boxed, MovePosition::Left, 50);
    assert!(close(half.x, -200.0) && close(half.width, 200.0));
}

#[test]
fn leaving_items_can_fade_in_place() {
    let mut c = SceneCollection::new("A");
    let logo = color(&mut c, 1);
    let ids = scenes(&mut c, vec![at(logo, 500.0, 300.0)], Vec::new());
    let mut settings = linear();
    settings.disappearing = MoveSide {
        position: MovePosition::InPlace,
        zoom: 100,
        fade: true,
        ..MoveSide::disappearing()
    };
    settings.appearing.fade = true;
    let half = &move_plan(&c, ids, settings).frame(0.5)[0];
    assert!(close(half.item.transform.x, 500.0) && close(half.item.transform.scale_x, 1.0));
    assert!(close(half.opacity, 0.5));
    let ids = scenes(&mut c, Vec::new(), vec![at(logo, 500.0, 300.0)]);
    assert!(close(
        move_plan(&c, ids, settings).frame(0.25)[0].opacity,
        0.25
    ));
}

#[test]
fn layers_follow_the_leaving_scene_until_the_switch_point() {
    let mut c = SceneCollection::new("A");
    let (cam, text) = (color(&mut c, 1), color(&mut c, 2));
    let a = vec![at(cam, 0.0, 0.0), at(text, 0.0, 0.0)];
    let b = vec![at(text, 0.0, 0.0), at(cam, 0.0, 0.0)];
    let ids = scenes(&mut c, a, b);
    let plan = move_plan(&c, ids, MoveSettings::default());
    assert_eq!(sources(&plan.frame(0.49)), vec![cam, text]);
    assert_eq!(sources(&plan.frame(0.5)), vec![text, cam]);
    let early = MoveSettings {
        switch_point: 0,
        ..MoveSettings::default()
    };
    assert_eq!(
        sources(&move_plan(&c, ids, early).frame(0.0)),
        vec![text, cam]
    );
}

#[test]
fn unmatched_items_sit_next_to_their_matched_neighbour() {
    let mut c = SceneCollection::new("A");
    let (old_bg, cam, new_bg, logo) = (
        color(&mut c, 1),
        color(&mut c, 2),
        color(&mut c, 3),
        color(&mut c, 4),
    );
    let a = vec![at(old_bg, 0.0, 0.0), at(cam, 0.0, 0.0)];
    let b = vec![at(new_bg, 0.0, 0.0), at(cam, 0.0, 0.0), at(logo, 0.0, 0.0)];
    let ids = scenes(&mut c, a, b);
    let plan = move_plan(&c, ids, MoveSettings::default());
    assert_eq!(sources(&plan.frame(0.2)), vec![old_bg, new_bg, cam, logo]);
    assert_eq!(sources(&plan.frame(0.8)), vec![new_bg, old_bg, cam, logo]);
    let ids = scenes(
        &mut c,
        vec![at(old_bg, 0.0, 0.0)],
        vec![at(new_bg, 0.0, 0.0)],
    );
    let plan = move_plan(&c, ids, MoveSettings::default());
    assert_eq!(sources(&plan.frame(0.2)), vec![old_bg, new_bg]);
    assert_eq!(sources(&plan.frame(0.8)), vec![new_bg, old_bg]);
}

#[test]
fn nested_scenes_are_canvas_sized() {
    let mut c = SceneCollection::new("A");
    let nested = c.add_scene("N");
    let scene = add(&mut c, SourceKind::Scene { scene: nested });
    let ids = scenes(&mut c, Vec::new(), vec![at(scene, 0.0, 0.0)]);
    let mut settings = linear();
    settings.appearing.zoom = 100;
    assert!(close(
        move_plan(&c, ids, settings).frame(0.0)[0].item.transform.x,
        -1920.0
    ));
}
