use rollive_scene::{
    SceneCollection, SceneError, SceneId, SceneItemId, SceneKind, SourceKind, Transform,
};

fn color() -> SourceKind {
    SourceKind::color()
}

fn mic() -> SourceKind {
    SourceKind::AudioInput {
        device_id: "m".into(),
        downmix: true,
        channel_map: Vec::new(),
    }
}

#[test]
fn new_collection_has_program_scene() {
    let c = SceneCollection::new("Escena");
    assert_eq!(c.scenes.len(), 1);
    assert_eq!(c.program, c.scenes[0].id);
    assert_eq!(c.scene(c.program).unwrap().name, "Escena");
}

#[test]
fn scenes_can_be_added_renamed_moved_and_selected() {
    let mut c = SceneCollection::new("A");
    let b = c.add_scene("B");
    c.rename_scene(b, "Bee").unwrap();
    c.move_scene(1, 0).unwrap();
    assert_eq!(c.scenes[0].name, "Bee");
    c.set_program(b).unwrap();
    c.set_preview(Some(b)).unwrap();
    assert_eq!((c.program, c.preview), (b, Some(b)));
    c.set_preview(None).unwrap();
    assert_eq!(c.move_scene(0, 5), Err(SceneError::IndexOutOfRange));
    assert_eq!(
        c.set_program(SceneId::new()),
        Err(SceneError::SceneNotFound)
    );
    assert_eq!(
        c.set_preview(Some(SceneId::new())),
        Err(SceneError::SceneNotFound)
    );
    assert_eq!(
        c.rename_scene(SceneId::new(), "x"),
        Err(SceneError::SceneNotFound)
    );
}

#[test]
fn removing_scene_reassigns_program_and_preview() {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    let b = c.add_scene("B");
    c.set_preview(Some(a)).unwrap();
    c.add_source(b, "nested", SourceKind::Scene { scene: a })
        .unwrap();
    c.remove_scene(a).unwrap();
    assert_eq!(c.program, b);
    assert_eq!(c.preview, None);
    assert_eq!(c.sources.len(), 0);
    assert_eq!(c.scene(b).unwrap().items.len(), 0);
    assert_eq!(c.remove_scene(b), Err(SceneError::LastScene));
    assert_eq!(
        c.remove_scene(SceneId::new()),
        Err(SceneError::SceneNotFound)
    );
}

#[test]
fn every_source_enters_at_its_native_size_with_its_own_id() {
    let mut c = SceneCollection::new("A");
    let scene = c.program;
    let first = c.add_source(scene, "Fondo", color()).unwrap();
    let nested = c.add_scene("B");
    let second = c
        .add_source(scene, "B", SourceKind::Scene { scene: nested })
        .unwrap();
    let items = &c.scene(scene).unwrap().items;
    assert_eq!(items[0].source, first);
    assert_eq!(items[1].source, second);
    assert!(items.iter().all(|i| i.transform == Transform::native()));
    assert_ne!(items[0].id, items[1].id);
    assert!(items[0].visible && !items[0].locked);
}

#[test]
fn a_new_color_is_opaque_grey_at_full_hd() {
    assert_eq!(
        SourceKind::color(),
        SourceKind::Color {
            rgba: 0xd1d1_d1ff,
            width: 1920,
            height: 1080,
        }
    );
    let mut c = SceneCollection::new("A");
    let scene = c.program;
    let huge = SourceKind::Color {
        rgba: 0,
        width: 0,
        height: 100_000,
    };
    let id = c.add_source(scene, "C", huge).unwrap();
    let SourceKind::Color { width, height, .. } = c.source(id).unwrap().kind else {
        unreachable!();
    };
    assert_eq!((width, height), (1, 4096));
}

#[test]
fn adding_an_existing_source_shares_it() {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    let b = c.add_scene("B");
    let cam = c.add_source(a, "Cam", color()).unwrap();
    let shared = c.add_reference(b, cam).unwrap();
    assert_eq!(c.item(b, shared).unwrap().source, cam);
    assert_eq!(c.sources.len(), 1);
    c.add_filter(cam, rollive_scene::FilterType::Gain).unwrap();
    assert_eq!(c.source(cam).unwrap().filters.len(), 1);
    let moved = Transform {
        x: 300.0,
        ..Transform::native()
    };
    c.set_transform(b, shared, moved).unwrap();
    assert_eq!(c.scene(a).unwrap().items[0].transform, Transform::native());
    c.remove_item(b, shared).unwrap();
    assert!(c.source(cam).is_ok());
    assert_eq!(c.scene(a).unwrap().items.len(), 1);
    let only = c.scene(a).unwrap().items[0].id;
    c.remove_item(a, only).unwrap();
    assert_eq!(c.source(cam), Err(SceneError::SourceNotFound));
    assert_eq!(c.add_reference(b, cam), Err(SceneError::SourceNotFound));
    assert_eq!(
        c.add_reference(SceneId::new(), cam),
        Err(SceneError::SceneNotFound)
    );
}

#[test]
fn duplicating_makes_an_independent_copy_with_the_same_transform() {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    let b = c.add_scene("B");
    let text = c.add_source(a, "Mic", mic()).unwrap();
    let gain = c.add_filter(text, rollive_scene::FilterType::Gain).unwrap();
    let item = c.scene(a).unwrap().items[0].id;
    let placed = Transform {
        x: 40.0,
        ..Transform::fill(100.0, 100.0)
    };
    c.set_transform(a, item, placed).unwrap();
    let copy_item = c.duplicate(a, item, b).unwrap();
    let copy = c.item(b, copy_item).unwrap().clone();
    assert_ne!(copy.source, text);
    assert_eq!(copy.transform, placed);
    let copied = c.source(copy.source).unwrap();
    assert_eq!(copied.name, "Mic");
    assert_ne!(copied.filters[0].id, gain);
    c.rename_source(copy.source, "Otra").unwrap();
    assert_eq!(c.source(text).unwrap().name, "Mic");
    assert_eq!(
        c.duplicate(a, SceneItemId::new(), b),
        Err(SceneError::ItemNotFound)
    );
    assert_eq!(
        c.duplicate(a, item, SceneId::new()),
        Err(SceneError::SceneNotFound)
    );
}

#[test]
fn item_ids_survive_reordering() {
    let mut c = SceneCollection::new("A");
    let s = c.program;
    c.add_source(s, "One", color()).unwrap();
    c.add_source(s, "Two", color()).unwrap();
    let one = c.scene(s).unwrap().items[0].id;
    c.move_item(s, one, 1).unwrap();
    let t = Transform {
        x: 10.0,
        ..Transform::fill(100.0, 50.0)
    };
    c.set_transform(s, one, t).unwrap();
    let items = &c.scene(s).unwrap().items;
    assert_eq!(items[1].id, one);
    assert_eq!(items[1].transform, t);
    assert_eq!(items[0].transform, Transform::native());
    assert_eq!(c.move_item(s, one, 9), Err(SceneError::IndexOutOfRange));
    let ghost = SceneItemId::new();
    assert_eq!(c.remove_item(s, ghost), Err(SceneError::ItemNotFound));
    assert_eq!(c.move_item(s, ghost, 0), Err(SceneError::ItemNotFound));
    assert_eq!(c.set_transform(s, ghost, t), Err(SceneError::ItemNotFound));
}

#[test]
fn items_saved_without_an_id_get_one() {
    let mut c = SceneCollection::new("A");
    c.add_source(c.program, "One", color()).unwrap();
    let mut json = serde_json::to_value(&c).unwrap();
    json["scenes"][0]["items"][0]
        .as_object_mut()
        .unwrap()
        .remove("id");
    json["scenes"][0].as_object_mut().unwrap().remove("kind");
    let back: SceneCollection = serde_json::from_value(json).unwrap();
    assert_ne!(back.scenes[0].items[0].id, c.scenes[0].items[0].id);
    assert_eq!(back.scenes[0].kind, SceneKind::Scene);
}

#[test]
fn sources_can_be_renamed_and_updated() {
    let mut c = SceneCollection::new("A");
    let id = c.add_source(c.program, "Text", color()).unwrap();
    c.rename_source(id, "Title").unwrap();
    let text = SourceKind::Text(rollive_scene::TextSettings::manual("Hola"));
    c.update_source(id, text.clone()).unwrap();
    let source = c.source(id).unwrap();
    assert_eq!((source.name.as_str(), &source.kind), ("Title", &text));
    let missing = rollive_scene::SourceId::new();
    assert_eq!(
        c.rename_source(missing, "x"),
        Err(SceneError::SourceNotFound)
    );
    assert_eq!(
        c.update_source(missing, color()),
        Err(SceneError::SourceNotFound)
    );
}

#[test]
fn source_kinds_report_video_nesting_and_frame_delivery() {
    assert!(!mic().has_video());
    assert!(!SourceKind::AudioOutput { app: None }.has_video());
    assert!(color().has_video());
    let scene = SceneId::new();
    assert_eq!(SourceKind::Scene { scene }.nested_scene(), Some(scene));
    let group = SourceKind::Group {
        scene,
        width: 1,
        height: 1,
    };
    assert_eq!(group.nested_scene(), Some(scene));
    assert_eq!(color().nested_scene(), None);
    let camera = SourceKind::Camera {
        device_id: String::new(),
        format: rollive_scene::CameraFormat::default(),
        buffering: true,
    };
    assert!(camera.is_async_video());
    assert!(!color().is_async_video());
}

#[test]
fn collection_roundtrips_through_json() {
    let mut c = SceneCollection::new("A");
    c.add_source(
        c.program,
        "Web",
        SourceKind::Browser(rollive_scene::BrowserSettings::url("x")),
    )
    .unwrap();
    let json = serde_json::to_string(&c).unwrap();
    assert!(json.contains("\"type\":\"browser\""));
    let back: SceneCollection = serde_json::from_str(&json).unwrap();
    assert_eq!(back, c);
}

#[test]
fn guest_sources_take_the_guest_name_until_renamed_by_hand() {
    let mut c = SceneCollection::new("Escena");
    let scene = c.program;
    let guest = |slot| SourceKind::RemoteGuest {
        slot,
        follows_guest: true,
    };
    let first = c.add_source(scene, "Invitado remoto 1", guest(1)).unwrap();
    let other = c.add_source(scene, "Invitado remoto 2", guest(2)).unwrap();
    assert!(c.name_guest_sources(1, "Marta"));
    assert!(!c.name_guest_sources(1, "Marta"));
    assert_eq!(c.source(first).unwrap().name, "Marta");
    assert_eq!(c.source(other).unwrap().name, "Invitado remoto 2");
    c.rename_source(first, "Entrevistada").unwrap();
    assert!(!c.name_guest_sources(1, "Leo"));
    assert_eq!(c.source(first).unwrap().name, "Entrevistada");
    c.update_source(first, guest(2)).unwrap();
    c.name_guest_sources(2, "Leo");
    assert_eq!(c.source(first).unwrap().name, "Entrevistada");
}
