#[cfg(target_os = "macos")]
const SYSTEM_VERSION_PLIST: &str = "/System/Library/CoreServices/SystemVersion.plist";
#[cfg(target_os = "macos")]
const PRODUCT_VERSION_KEY: &str = "<key>ProductVersion</key>";
#[cfg(target_os = "macos")]
const CONSTANT_BIT_RATE_MACOS: u32 = 13;

/// VideoToolbox offers constant bit rate on Apple Silicon from macOS 13 on.
pub(crate) fn constant_bit_rate_by_default() -> bool {
    #[cfg(target_os = "macos")]
    {
        cfg!(target_arch = "aarch64")
            && std::fs::read_to_string(SYSTEM_VERSION_PLIST)
                .ok()
                .and_then(|plist| macos_major(&plist))
                .is_some_and(|major| major >= CONSTANT_BIT_RATE_MACOS)
    }
    #[cfg(not(target_os = "macos"))]
    {
        false
    }
}

#[cfg(target_os = "macos")]
fn macos_major(plist: &str) -> Option<u32> {
    let after = &plist[plist.find(PRODUCT_VERSION_KEY)? + PRODUCT_VERSION_KEY.len()..];
    let value = after.split("<string>").nth(1)?.split('<').next()?;
    value.split('.').next()?.trim().parse().ok()
}
