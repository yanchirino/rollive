mod support;

use rollive_ext::{ExtError, ExtensionCatalog};

#[test]
fn installs_replaces_and_removes_extensions() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("extensions");
    let mut catalog = ExtensionCatalog::open(&folder).unwrap();
    assert_eq!(catalog.dir(), folder);
    assert_eq!(catalog.manifests().len(), 0);
    let gradient = catalog.install(&support::example("gradient")).unwrap();
    assert_eq!(gradient.id, support::GRADIENT_ID);
    catalog.install(&support::example("invert")).unwrap();
    let names: Vec<String> = catalog.manifests().into_iter().map(|m| m.name).collect();
    assert_eq!(names, ["Degradado", "Invertir"]);
    assert!(folder.join("rollive.gradient.wat").is_file());

    let wasm = dir.path().join("gradient.wasm");
    std::fs::copy(support::example("gradient"), &wasm).unwrap();
    catalog.install(&wasm).unwrap();
    assert!(folder.join("rollive.gradient.wasm").is_file());
    assert!(!folder.join("rollive.gradient.wat").exists());
    catalog
        .install(&folder.join("rollive.gradient.wasm"))
        .unwrap();

    assert!(catalog.get(support::INVERT_ID).is_some());
    catalog.remove(support::INVERT_ID).unwrap();
    assert!(catalog.get(support::INVERT_ID).is_none());
    assert!(matches!(
        catalog.remove(support::INVERT_ID),
        Err(ExtError::NotInstalled(_))
    ));
    let reopened = ExtensionCatalog::open(&folder).unwrap();
    assert_eq!(reopened.manifests().len(), 1);
}

#[test]
fn rejects_files_that_are_not_extensions() {
    let dir = tempfile::tempdir().unwrap();
    let mut catalog = ExtensionCatalog::open(dir.path()).unwrap();
    let text = dir.path().join("notes.txt");
    std::fs::write(&text, "hello").unwrap();
    assert!(matches!(
        catalog.install(&text),
        Err(ExtError::UnsupportedFile)
    ));
    let broken = dir.path().join("broken.wat");
    std::fs::write(&broken, "(module").unwrap();
    assert!(catalog.install(&broken).is_err());
}

#[test]
fn rescanning_skips_broken_and_repeated_files() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::copy(support::example("invert"), dir.path().join("a.wat")).unwrap();
    std::fs::copy(support::example("invert"), dir.path().join("b.wat")).unwrap();
    std::fs::write(dir.path().join("c.wasm"), "(module").unwrap();
    std::fs::write(dir.path().join("d.txt"), "ignored").unwrap();
    let mut catalog = ExtensionCatalog::open(dir.path()).unwrap();
    assert_eq!(catalog.manifests().len(), 1);
    std::fs::remove_file(dir.path().join("a.wat")).unwrap();
    std::fs::remove_file(dir.path().join("b.wat")).unwrap();
    catalog.rescan().unwrap();
    assert_eq!(catalog.manifests().len(), 0);
    assert!(format!("{catalog:?}").contains("ExtensionCatalog"));
}
