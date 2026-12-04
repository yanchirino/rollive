use rollive_scene::{SceneCollection, SceneError, SourceKind};

#[test]
fn a_scene_cannot_contain_itself_directly_or_through_others() {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    let b = c.add_scene("B");
    let nested_a = SourceKind::Scene { scene: a };
    assert_eq!(
        c.add_source(a, "self", nested_a.clone()),
        Err(SceneError::Cycle)
    );
    c.add_source(a, "b", SourceKind::Scene { scene: b })
        .unwrap();
    let before = c.clone();
    assert_eq!(
        c.add_source(b, "a", nested_a.clone()),
        Err(SceneError::Cycle)
    );
    assert_eq!(c, before);
    let color = c.add_source(b, "c", SourceKind::color()).unwrap();
    assert_eq!(c.update_source(color, nested_a), Err(SceneError::Cycle));
    let other = c.add_scene("C");
    let shows_a = c
        .add_source(other, "a", SourceKind::Scene { scene: a })
        .unwrap();
    assert_eq!(c.add_reference(b, shows_a), Err(SceneError::Cycle));
    assert!(c.would_cycle(b, a));
    assert!(!c.would_cycle(other, b));
    assert_eq!(c.children(a), [b]);
    let missing = c.add_source(rollive_scene::SceneId::new(), "x", SourceKind::color());
    assert_eq!(missing, Err(SceneError::SceneNotFound));
}

#[test]
fn loading_drops_the_items_that_close_a_cycle() {
    let mut c = SceneCollection::new("A");
    let a = c.program;
    let b = c.add_scene("B");
    c.add_source(a, "b", SourceKind::Scene { scene: b })
        .unwrap();
    let mut json = serde_json::to_value(&c).unwrap();
    let mut back_edge = json["scenes"][0]["items"][0].clone();
    let source = serde_json::json!({
        "id": "00000000-0000-0000-0000-0000000000aa", "name": "a",
        "kind": {"type": "scene", "scene": a}
    });
    json["sources"].as_array_mut().unwrap().push(source);
    back_edge["source"] = "00000000-0000-0000-0000-0000000000aa".into();
    back_edge["id"] = "00000000-0000-0000-0000-0000000000bb".into();
    json["scenes"][1]["items"] = serde_json::json!([back_edge]);
    let mut loaded: SceneCollection = serde_json::from_value(json).unwrap();
    loaded.drop_cycles();
    let left = |id| loaded.scene(id).unwrap().items.len();
    assert_eq!(left(a) + left(b), 1);
    assert!(!loaded.would_cycle(a, b) || !loaded.would_cycle(b, a));
}
