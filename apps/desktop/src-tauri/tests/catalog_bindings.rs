#![cfg(feature = "ts")]

use std::path::PathBuf;

use rollive_desktop::catalog::{OPERATIONS, operation_map};

#[test]
fn export_bindings_operation_map() {
    let dir = PathBuf::from(std::env::var("TS_RS_EXPORT_DIR").unwrap());
    std::fs::write(dir.join("OperationMap.ts"), operation_map(OPERATIONS)).unwrap();
}
