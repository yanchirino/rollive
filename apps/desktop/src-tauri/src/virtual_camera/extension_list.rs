use super::extension_approval::ExtensionApproval;

/// Bundle identifier of the camera extension inside the app.
pub const EXTENSION_ID: &str = "com.rollive.app.camera";
const ENABLED: &str = "[activated enabled]";
const WAITING: &str = "waiting for user";

/// Reads the extension's line of `systemextensionsctl list`.
pub fn parse_extension_list(listing: &str) -> ExtensionApproval {
    let Some(line) = listing.lines().find(|l| l.contains(EXTENSION_ID)) else {
        return ExtensionApproval::Missing;
    };
    if line.contains(ENABLED) {
        ExtensionApproval::Enabled
    } else if line.contains(WAITING) {
        ExtensionApproval::AwaitingApproval
    } else {
        ExtensionApproval::Missing
    }
}
