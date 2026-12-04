mod support;

use std::collections::BTreeMap;
use std::time::Duration;

use rollive_ext::{ExtError, ExtInstance};
use rollive_media::Frame;

const SECOND: Duration = Duration::from_secs(1);

#[test]
fn the_gradient_source_renders_its_declared_size() {
    let mut instance = ExtInstance::new(&support::load("gradient")).unwrap();
    let frame = instance.render(&BTreeMap::new(), Duration::ZERO).unwrap();
    assert_eq!((frame.width, frame.height), (1280, 720));
    assert_eq!(frame.rgba.len(), 1280 * 720 * 4);
    assert_eq!(&frame.rgba[..4], &[0x25, 0x63, 0xeb, 0xff]);
    let middle = (640 * 4) as usize;
    assert_eq!(&frame.rgba[middle..middle + 4], &[0xf9, 0x73, 0x16, 0xff]);
    let props = BTreeMap::from([("speed".to_string(), 0.5)]);
    let later = instance.render(&props, SECOND).unwrap();
    assert_eq!(&later.rgba[..4], &[0xf9, 0x73, 0x16, 0xff]);
    assert!(format!("{instance:?}").contains("rollive.gradient"));
    assert_eq!(instance.manifest().name, "Degradado");
}

#[test]
fn the_invert_filter_transforms_pixels_in_place() {
    let mut instance = ExtInstance::new(&support::load("invert")).unwrap();
    let frame = Frame {
        width: 2,
        height: 1,
        rgba: vec![0, 100, 255, 7, 10, 20, 30, 255],
    };
    let full = instance.filter(&BTreeMap::new(), &frame, SECOND).unwrap();
    assert_eq!(full.rgba, [255, 155, 0, 7, 245, 235, 225, 255]);
    let none = BTreeMap::from([("amount".to_string(), 0.0)]);
    assert_eq!(instance.filter(&none, &frame, SECOND).unwrap(), frame);
}

#[test]
fn an_extension_only_runs_as_its_own_kind() {
    let mut source = ExtInstance::new(&support::load("gradient")).unwrap();
    let frame = Frame::solid(0xff00_00ff);
    assert!(matches!(
        source.filter(&BTreeMap::new(), &frame, SECOND),
        Err(ExtError::WrongKind)
    ));
    let mut filter = ExtInstance::new(&support::load("invert")).unwrap();
    assert!(matches!(
        filter.render(&BTreeMap::new(), SECOND),
        Err(ExtError::WrongKind)
    ));
    let wrong_size = Frame {
        width: 4,
        height: 4,
        rgba: vec![0; 3],
    };
    assert!(matches!(
        filter.filter(&BTreeMap::new(), &wrong_size, SECOND),
        Err(ExtError::OutOfBounds)
    ));
}

#[test]
fn an_endless_loop_runs_out_of_fuel() {
    let wat = support::module(&support::filter_manifest("spin"), "filter", "(loop br 0)");
    let mut instance = ExtInstance::new(&support::compile(&wat).unwrap()).unwrap();
    let frame = Frame::solid(0xffff_ffff);
    let error = instance
        .filter(&BTreeMap::new(), &frame, SECOND)
        .unwrap_err();
    assert!(matches!(error, ExtError::Wasm(_)));
}

#[test]
fn memory_cannot_grow_past_the_cap() {
    let grow = r"(if (i32.lt_s (memory.grow (i32.const 4096)) (i32.const 0))
        (then unreachable))";
    let wat = support::module(&support::filter_manifest("greedy"), "filter", grow);
    let mut instance = ExtInstance::new(&support::compile(&wat).unwrap()).unwrap();
    let error = instance.filter(&BTreeMap::new(), &Frame::solid(0), SECOND);
    assert!(error.is_err());
    let huge = r#"(module (memory (export "memory") 4096))"#;
    assert!(support::compile(huge).is_err());
}

#[test]
fn frames_must_fit_the_extension_memory() {
    let wat = support::module(&support::source_manifest("big", 4096, 4096), "render", "");
    let mut instance = ExtInstance::new(&support::compile(&wat).unwrap()).unwrap();
    assert!(matches!(
        instance.render(&BTreeMap::new(), SECOND),
        Err(ExtError::OutOfBounds)
    ));
}

#[test]
fn only_the_log_import_is_available() {
    let wasi = r#"(module
      (import "wasi_snapshot_preview1" "fd_write" (func (param i32 i32 i32 i32) (result i32)))
      (memory (export "memory") 1))"#;
    assert!(support::compile(wasi).is_err());
    let manifest = support::filter_manifest("logger");
    let escaped = manifest.replace('"', "\\\"");
    let logger = format!(
        r#"(module
      (import "rollive" "log" (func $log (param i32 i32)))
      (memory (export "memory") 1)
      (data (i32.const 16) "{escaped}")
      (func (export "rollive_manifest") (result i64)
        (i64.or (i64.shl (i64.const 16) (i64.const 32)) (i64.const {len})))
      (func (export "alloc") (param i32) (result i32) i32.const 1024)
      (func (export "filter") (param i32 i32 i32 i64)
        (call $log (i32.const 16) (i32.const 4))
        (call $log (i32.const -1) (i32.const 4))
        (call $log (i32.const 0) (i32.const -1))))"#,
        len = manifest.len()
    );
    let mut instance = ExtInstance::new(&support::compile(&logger).unwrap()).unwrap();
    assert!(
        instance
            .filter(&BTreeMap::new(), &Frame::solid(0), SECOND)
            .is_ok()
    );
}

#[test]
fn modules_without_the_abi_are_rejected() {
    assert!(matches!(
        support::compile(r#"(module (memory (export "memory") 1))"#),
        Err(ExtError::MissingExport("rollive_manifest"))
    ));
    assert!(matches!(
        support::compile("(module)"),
        Err(ExtError::MissingExport("memory"))
    ));
    let no_entry = support::module(&support::filter_manifest("x"), "render", "");
    assert!(matches!(
        support::compile(&no_entry),
        Err(ExtError::MissingExport("filter"))
    ));
    let outside = r#"(module (memory (export "memory") 1)
      (func (export "rollive_manifest") (result i64) (i64.const 0x0000ffff00000010)))"#;
    assert!(matches!(
        support::compile(outside),
        Err(ExtError::OutOfBounds)
    ));
    let bad_alloc = support::module(&support::filter_manifest("y"), "filter", "")
        .replace("i32.const 1024)", "i32.const -8)");
    let mut instance = ExtInstance::new(&support::compile(&bad_alloc).unwrap()).unwrap();
    assert!(matches!(
        instance.filter(&BTreeMap::new(), &Frame::solid(0), SECOND),
        Err(ExtError::OutOfBounds)
    ));
}
