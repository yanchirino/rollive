use super::camera_facts::CameraFacts;
use super::extension_approval::ExtensionApproval;
#[cfg(target_os = "macos")]
use super::extension_list::parse_extension_list;

/// Set at build time by a signed release build.
const SIGNING_TEAM: Option<&str> = option_env!("APPLE_DEVELOPMENT_TEAM");
#[cfg(target_os = "macos")]
const EXTENSIONS_TOOL: &str = "systemextensionsctl";
#[cfg(target_os = "macos")]
const LIST: &str = "list";

/// The facts of this machine and build; the system is only asked once the build is signed.
pub fn facts(active: bool) -> CameraFacts {
    let supported = cfg!(target_os = "macos");
    let signed = SIGNING_TEAM.is_some_and(|team| !team.is_empty());
    let approval = if supported && signed {
        approval()
    } else {
        ExtensionApproval::Missing
    };
    CameraFacts {
        supported,
        signed,
        approval,
        active,
    }
}

#[cfg(target_os = "macos")]
fn approval() -> ExtensionApproval {
    std::process::Command::new(EXTENSIONS_TOOL)
        .arg(LIST)
        .output()
        .map_or(ExtensionApproval::Missing, |out| {
            parse_extension_list(&String::from_utf8_lossy(&out.stdout))
        })
}

#[cfg(not(target_os = "macos"))]
fn approval() -> ExtensionApproval {
    ExtensionApproval::Missing
}
