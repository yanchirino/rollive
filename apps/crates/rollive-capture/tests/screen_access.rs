use std::cell::Cell;

use rollive_capture::{CaptureError, ScreenAccess};

#[test]
fn a_refused_capture_asks_the_system_once_however_often_it_retries() {
    let access = ScreenAccess::new();
    let asked = Cell::new(0);
    let ask = || {
        asked.set(asked.get() + 1);
        false
    };
    for _ in 0..5 {
        assert!(matches!(
            access.check(|| false, ask),
            Err(CaptureError::ScreenDenied)
        ));
    }
    assert_eq!(asked.get(), 1);
    assert!(access.denied());

    assert!(access.check(|| true, ask).is_ok());
    assert!(!access.denied());
    assert!(access.check(|| false, ask).is_err());
    assert_eq!(asked.get(), 1);
}

#[test]
fn a_granted_capture_never_asks() {
    let access = ScreenAccess::new();
    assert!(access.check(|| true, || panic!("asked")).is_ok());
    assert!(!access.denied());
    assert!(ScreenAccess::new().check(|| false, || true).is_ok());
}
