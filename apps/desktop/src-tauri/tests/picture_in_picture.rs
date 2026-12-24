//! Runs without the test harness because `WebKit` aborts when it starts off the main thread.
#![allow(unsafe_code, reason = "web view preferences are Objective-C objects")]

#[cfg(target_os = "macos")]
fn main() {
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSNumber, ns_string};
    use rollive_desktop::library::forbid_picture_in_picture;

    let class = AnyClass::get(c"WKPreferences").expect("WebKit is linked");
    let key = ns_string!("allowsPictureInPictureMediaPlayback");
    // SAFETY: a new `WKPreferences`, read and written through its own boolean key.
    let (before, after) = unsafe {
        let preferences: Retained<AnyObject> = msg_send![class, new];
        let () = msg_send![&*preferences, setValue: &*NSNumber::new_bool(true), forKey: key];
        let before: Retained<NSNumber> = msg_send![&*preferences, valueForKey: key];
        forbid_picture_in_picture(&preferences);
        let after: Retained<NSNumber> = msg_send![&*preferences, valueForKey: key];
        (before, after)
    };
    assert!(before.as_bool());
    assert!(!after.as_bool());
}

#[cfg(not(target_os = "macos"))]
fn main() {}
