use std::fs;

use rollive_setup::{Setup, SetupKind, SetupStore};
use serde_json::Value;

/// Imports a setup saved at `version`, as `patch` leaves a fresh one.
pub fn import_old(version: u32, patch: impl FnOnce(&mut Value)) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let store = SetupStore::open(dir.path().join("setups")).unwrap();
    let fresh = Setup::new("Viejo", SetupKind::Stream, "Escena");
    let mut value = serde_json::to_value(&fresh).unwrap();
    value["version"] = version.into();
    patch(&mut value);
    let file = dir.path().join("old.rollive");
    fs::write(&file, value.to_string()).unwrap();
    let setup = store.import(&file).unwrap();
    assert_eq!(setup.version, fresh.version);
    setup
}
