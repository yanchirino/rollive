#![allow(dead_code, reason = "each test file uses part of the helpers")]

use std::path::PathBuf;

use rollive_ext::{LoadedExtension, sandbox_engine};

pub const GRADIENT_ID: &str = "rollive.gradient";
pub const INVERT_ID: &str = "rollive.invert";

pub fn example(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../extensions")
        .join(name)
        .join(format!("{name}.wat"))
}

pub fn load(name: &str) -> LoadedExtension {
    let bytes = std::fs::read(example(name)).unwrap();
    LoadedExtension::compile(&sandbox_engine().unwrap(), &bytes).unwrap()
}

/// A module exporting `manifest` as its manifest at offset 16, `alloc` handing out offset 1024
/// and `body` as the entry point named `entry`.
pub fn module(manifest: &str, entry: &str, body: &str) -> String {
    let escaped = manifest.replace('"', "\\\"");
    format!(
        r#"(module
  (memory (export "memory") 1)
  (data (i32.const 16) "{escaped}")
  (func (export "rollive_manifest") (result i64)
    (i64.or (i64.shl (i64.const 16) (i64.const 32)) (i64.const {len})))
  (func (export "alloc") (param i32) (result i32) i32.const 1024)
  (func (export "{entry}") (param i32 i32 i32 i64) {body}))"#,
        len = manifest.len()
    )
}

pub fn filter_manifest(id: &str) -> String {
    format!(r#"{{"abi":1,"id":"{id}","name":"Test","version":"1","kind":{{"type":"filter"}}}}"#)
}

pub fn source_manifest(id: &str, width: u32, height: u32) -> String {
    let kind = format!(r#"{{"type":"source","width":{width},"height":{height},"fps":10}}"#);
    format!(r#"{{"abi":1,"id":"{id}","name":"Test","version":"1","kind":{kind}}}"#)
}

pub fn compile(wat: &str) -> Result<LoadedExtension, rollive_ext::ExtError> {
    LoadedExtension::compile(&sandbox_engine().unwrap(), wat.as_bytes())
}
