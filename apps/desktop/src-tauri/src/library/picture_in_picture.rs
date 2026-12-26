#![allow(
    unsafe_code,
    reason = "the web view hands its preferences over as Objective-C objects"
)]

use objc2::msg_send;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSNumber, ns_string};

/// Removes Picture in Picture from the players of `window`. Closing one can leave the web view deaf
/// to clicks, and its built-in controls ignore the `disablepictureinpicture` attribute.
pub fn disable_picture_in_picture(window: &tauri::WebviewWindow) -> tauri::Result<()> {
    window.with_webview(|webview| {
        let webview = webview.inner().cast::<AnyObject>();
        // SAFETY: Tauri passes a live `WKWebView` and runs this on the main thread.
        unsafe {
            let configuration: *mut AnyObject = msg_send![webview, configuration];
            let preferences: *mut AnyObject = msg_send![configuration, preferences];
            forbid_picture_in_picture(&*preferences);
        }
    })
}

/// Turns Picture in Picture off in a `WKPreferences`.
pub fn forbid_picture_in_picture(preferences: &AnyObject) {
    let off = NSNumber::new_bool(false);
    let key = ns_string!("allowsPictureInPictureMediaPlayback");
    // SAFETY: `WKPreferences` holds a boolean under this key, which the web view already set.
    unsafe {
        let () = msg_send![preferences, setValue: &*off, forKey: key];
    }
}
