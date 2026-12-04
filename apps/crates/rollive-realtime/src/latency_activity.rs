#[cfg(target_os = "macos")]
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

#[cfg(target_os = "macos")]
const REASON: &str = "Live output";

/// Keeps the system from throttling the app (App Nap, timer coalescing) while it is held.
#[derive(Debug, Default)]
pub struct LatencyActivity {
    #[cfg(target_os = "macos")]
    token: Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>,
    #[cfg(not(target_os = "macos"))]
    held: bool,
}

impl LatencyActivity {
    pub fn set_active(&mut self, active: bool) {
        if active == self.is_active() {
            return;
        }
        #[cfg(target_os = "macos")]
        if active {
            let options = NSActivityOptions::UserInitiated | NSActivityOptions::LatencyCritical;
            self.token = Some(
                NSProcessInfo::processInfo()
                    .beginActivityWithOptions_reason(options, &NSString::from_str(REASON)),
            );
        } else {
            self.end();
        }
        #[cfg(not(target_os = "macos"))]
        {
            self.held = active;
        }
    }

    pub fn is_active(&self) -> bool {
        #[cfg(target_os = "macos")]
        return self.token.is_some();
        #[cfg(not(target_os = "macos"))]
        return self.held;
    }

    #[cfg(target_os = "macos")]
    #[allow(unsafe_code, reason = "ends an activity begun by this value")]
    fn end(&mut self) {
        if let Some(token) = self.token.take() {
            // SAFETY: the token came from `beginActivityWithOptions_reason` and ends only once.
            unsafe { NSProcessInfo::processInfo().endActivity(&token) };
        }
    }
}

impl Drop for LatencyActivity {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        self.end();
    }
}
