use std::collections::BTreeMap;

use rollive_scene::{ExtensionConfig, FilterKind, SceneCollection, SceneCommand, SourceKind};

fn config(id: &str) -> ExtensionConfig {
    ExtensionConfig {
        extension: id.into(),
        properties: BTreeMap::from([("amount".to_string(), 0.5)]),
    }
}

#[test]
fn extension_sources_and_filters_round_trip() {
    let mut c = SceneCollection::new("A");
    let scene = c.program;
    let kind = SourceKind::Extension(config("rollive.gradient"));
    assert!(kind.has_video());
    assert!(!kind.is_duplicable());
    let json = serde_json::to_string(&kind).unwrap();
    assert_eq!(
        json,
        r#"{"type":"extension","extension":"rollive.gradient","properties":{"amount":0.5}}"#
    );
    assert_eq!(serde_json::from_str::<SourceKind>(&json).unwrap(), kind);
    let id = c.add_source(scene, "Degradado", kind).unwrap();
    c.apply(SceneCommand::AddExtensionFilter {
        source: id,
        config: config("rollive.invert"),
    })
    .unwrap();
    c.apply(SceneCommand::AddExtensionFilter {
        source: id,
        config: config("rollive.other"),
    })
    .unwrap();
    let source = c.source(id).unwrap();
    assert!(!source.filters[0].kind.is_audio());
    assert!(source.filters[0].kind.is_time_based());
    let mut off = source.filters[1].clone();
    off.enabled = false;
    c.apply(SceneCommand::UpdateFilter {
        source: id,
        filter: off,
    })
    .unwrap();
    let chain = c.source(id).unwrap().extension_filters();
    assert_eq!(chain.len(), 1);
    assert_eq!(chain[0].1, config("rollive.invert"));
    assert!(matches!(
        c.source(id).unwrap().filters[0].kind,
        FilterKind::Extension(_)
    ));
    let missing: ExtensionConfig = serde_json::from_str("{}").unwrap();
    assert_eq!(missing, ExtensionConfig::default());
}
