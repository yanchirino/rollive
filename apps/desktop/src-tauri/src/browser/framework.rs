#![allow(
    unsafe_code,
    reason = "the framework loader takes its path as a raw C string"
)]

use cef::Settings;

/// Name of the helper app the packaging step places next to the engine framework.
#[cfg(target_os = "macos")]
pub const HELPER_NAME: &str = "Rollive Helper";
#[cfg(target_os = "macos")]
const FRAMEWORK: &str = "Chromium Embedded Framework.framework";

/// Where the engine framework and its helper app live on macOS: inside the app bundle, or in
/// the development bundle nearest above a development build or its tests.
#[cfg(target_os = "macos")]
fn frameworks_dir() -> Option<std::path::PathBuf> {
    const DEV_FRAMEWORKS: &str = "Rollive.app/Contents/Frameworks";
    const FROM_HELPER: &str = "../../..";
    const FROM_APP: &str = "../Frameworks";
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    let mut candidates = if exe.to_string_lossy().contains(HELPER_NAME) {
        vec![dir.join(FROM_HELPER)]
    } else {
        vec![dir.join(FROM_APP)]
    };
    candidates.extend(
        dir.ancestors()
            .map(|ancestor| ancestor.join(DEV_FRAMEWORKS)),
    );
    candidates
        .into_iter()
        .find(|candidate| candidate.join(FRAMEWORK).exists())?
        .canonicalize()
        .ok()
}

#[cfg(target_os = "macos")]
static FRAMEWORKS: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();

/// Loads the engine framework once; macOS loads it at run time and it stays loaded for the whole
/// process.
#[cfg(target_os = "macos")]
fn loaded_frameworks_dir() -> Option<&'static std::path::Path> {
    FRAMEWORKS
        .get_or_init(|| {
            use std::os::unix::ffi::OsStrExt;
            const BINARY: &str = "Chromium Embedded Framework";
            let dir = frameworks_dir()?;
            let path = dir.join(FRAMEWORK).join(BINARY);
            let binary = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
            // SAFETY: `binary` is a NUL-terminated path that outlives the call.
            let loaded = cef::load_library(Some(unsafe { &*binary.as_ptr() }));
            (loaded == 1).then_some(dir)
        })
        .as_deref()
}

/// Whether the engine runtime is present and loaded in this process.
#[cfg(target_os = "macos")]
pub fn ready() -> bool {
    loaded_frameworks_dir().is_some()
}

/// Windows and Linux link the engine library directly, so a running process already has it.
#[cfg(not(target_os = "macos"))]
pub fn ready() -> bool {
    true
}

/// Points the engine at its framework, at the helper that runs all its child processes and at
/// the bundle holding both, whose identifier the helper derives its own from to reach this
/// process.
#[cfg(target_os = "macos")]
pub fn locate(settings: &mut Settings) {
    use std::path::Path;
    let Some(dir) = loaded_frameworks_dir() else {
        return;
    };
    let framework = dir.join(FRAMEWORK);
    let helper = dir
        .join(format!("{HELPER_NAME}.app"))
        .join("Contents/MacOS")
        .join(HELPER_NAME);
    if let Some(bundle) = dir.parent().and_then(Path::parent) {
        settings.main_bundle_path = bundle.to_string_lossy().as_ref().into();
    }
    settings.framework_dir_path = framework.to_string_lossy().as_ref().into();
    settings.browser_subprocess_path = helper.to_string_lossy().as_ref().into();
}

/// Windows and Linux start child processes from the app's own executable, next to the runtime.
#[cfg(not(target_os = "macos"))]
pub fn locate(_settings: &mut Settings) {}
