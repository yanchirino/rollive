mod support;

use std::collections::BTreeMap;

use rollive_ext::{ExtensionKind, Manifest, ManifestError, PropertyControl};

fn parse(json: &str) -> Result<Manifest, ManifestError> {
    Manifest::parse(json.as_bytes())
}

#[test]
fn examples_declare_their_kind_and_properties() {
    let gradient = support::load("gradient");
    let manifest = gradient.manifest();
    assert_eq!(manifest.id, support::GRADIENT_ID);
    assert_eq!(
        manifest.kind,
        ExtensionKind::Source {
            width: 1280,
            height: 720,
            fps: 30
        }
    );
    let keys: Vec<&str> = manifest.properties.iter().map(|p| p.key.as_str()).collect();
    assert_eq!(keys, ["from", "to", "speed", "vertical"]);
    let invert = support::load("invert");
    assert_eq!(invert.manifest().kind, ExtensionKind::Filter);
    assert_eq!(
        invert.manifest().defaults(),
        BTreeMap::from([("amount".into(), 1.0)])
    );
}

#[test]
fn values_follow_manifest_order_with_defaults_and_ranges() {
    let manifest = support::load("gradient").manifest().clone();
    let saved = BTreeMap::from([
        ("speed".to_string(), 9.0),
        ("vertical".to_string(), 0.4),
        ("unknown".to_string(), 3.0),
    ]);
    let values = manifest.values(&saved);
    assert_eq!(values.len(), 4);
    assert!((values[0] - f64::from(0x2563_ebff_u32)).abs() < f64::EPSILON);
    assert!((values[2] - 2.0).abs() < f64::EPSILON);
    assert!((values[3] - 1.0).abs() < f64::EPSILON);
}

#[test]
fn controls_clamp_and_check_their_ranges() {
    let choice = PropertyControl::Choice {
        options: vec!["a".into(), "b".into()],
        default: 1,
    };
    assert!(choice.is_valid());
    assert!((choice.clamp(7.6) - 1.0).abs() < f64::EPSILON);
    assert!((choice.clamp(f64::NAN) - 1.0).abs() < f64::EPSILON);
    assert!(
        !PropertyControl::Choice {
            options: vec![],
            default: 0
        }
        .is_valid()
    );
    let color = PropertyControl::Color { default: 7 };
    assert!(color.is_valid());
    assert!((color.clamp(-3.0)).abs() < f64::EPSILON);
    assert!((PropertyControl::Toggle { default: true }.default_value() - 1.0).abs() < 1e-9);
    let number = |min: f64, max: f64, step: f64, default: f64| PropertyControl::Number {
        min,
        max,
        step,
        default,
    };
    assert!(number(0.0, 1.0, 0.1, 0.5).is_valid());
    assert!(!number(1.0, 0.0, 0.1, 0.5).is_valid());
    assert!(!number(0.0, 1.0, 0.0, 0.5).is_valid());
    assert!(!number(0.0, 1.0, 0.1, 2.0).is_valid());
}

#[test]
fn invalid_manifests_are_rejected() {
    let base = r#""name":"N","version":"1","kind":{"type":"filter"}"#;
    assert_eq!(
        parse(&format!(r#"{{"abi":2,"id":"a",{base}}}"#)),
        Err(ManifestError::UnsupportedAbi(2))
    );
    assert_eq!(
        parse(&format!(r#"{{"abi":1,"id":"Bad Id",{base}}}"#)),
        Err(ManifestError::InvalidId("Bad Id".into()))
    );
    assert_eq!(
        parse(r#"{"abi":1,"id":"a","name":" ","version":"1","kind":{"type":"filter"}}"#),
        Err(ManifestError::MissingText)
    );
    assert_eq!(
        parse(
            r#"{"abi":1,"id":"a","name":"N","version":"1",
                "kind":{"type":"source","width":0,"height":10,"fps":30}}"#
        ),
        Err(ManifestError::InvalidSource)
    );
    let repeated = r#"{"key":"k","label":"K","control":{"type":"toggle","default":true}}"#;
    assert_eq!(
        parse(&format!(
            r#"{{"abi":1,"id":"a",{base},"properties":[{repeated},{repeated}]}}"#
        )),
        Err(ManifestError::InvalidProperty("k".into()))
    );
    assert!(matches!(parse("{"), Err(ManifestError::Malformed(_))));
}
