#![allow(
    unsafe_code,
    reason = "the engine asks the running application object for methods only reachable through \
              the Objective-C runtime"
)]

use std::cell::Cell;
use std::ffi::CStr;
use std::sync::OnceLock;

use objc2::runtime::{AnyClass, AnyObject, AnyProtocol, Bool, Imp, Sel};
use objc2::{class, ffi, msg_send, sel};

const PROTOCOLS: [&CStr; 3] = [c"CrAppProtocol", c"CrAppControlProtocol", c"CefAppProtocol"];
const GETTER_TYPES: &CStr = c"B@:";
const SETTER_TYPES: &CStr = c"v@:B";
const SEND_EVENT_TYPES: &CStr = c"v@:@";

type SendEvent = unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject);

thread_local! {
    static HANDLING_SEND_EVENT: Cell<bool> = const { Cell::new(false) };
}

static ORIGINAL_SEND_EVENT: OnceLock<SendEvent> = OnceLock::new();
static ADOPTED: OnceLock<()> = OnceLock::new();

extern "C-unwind" fn is_handling_send_event(_this: *mut AnyObject, _cmd: Sel) -> Bool {
    Bool::new(HANDLING_SEND_EVENT.get())
}

extern "C-unwind" fn set_handling_send_event(_this: *mut AnyObject, _cmd: Sel, handling: Bool) {
    HANDLING_SEND_EVENT.set(handling.as_bool());
}

extern "C-unwind" fn send_event(this: *mut AnyObject, cmd: Sel, event: *mut AnyObject) {
    let was = HANDLING_SEND_EVENT.replace(true);
    if let Some(original) = ORIGINAL_SEND_EVENT.get() {
        // SAFETY: the implementation this one replaced, called with its own arguments.
        unsafe { original(this, cmd, event) };
    }
    HANDLING_SEND_EVENT.set(was);
}

/// The engine expects the shared application to track whether it is inside `sendEvent:`. The
/// window toolkit created it with its own class, which key-value observing may already have
/// subclassed behind its back, so the methods are added to that class in place rather than
/// through a new subclass. Must run on the main thread before the engine starts.
pub fn adopt_engine_protocols() {
    ADOPTED.get_or_init(|| {
        // SAFETY: returns the process' application object, creating it if needed.
        let app: *mut AnyObject = unsafe { msg_send![class!(NSApplication), sharedApplication] };
        if app.is_null() {
            return;
        }
        // SAFETY: `class` on a live object returns its public class, never null.
        let class: *const AnyClass = unsafe { msg_send![app, class] };
        let class = class.cast_mut();
        // SAFETY: `class` is a registered class; every implementation matches the type encoding
        // it is added with, and the replaced `sendEvent:` keeps calling the one it replaced.
        unsafe {
            for protocol in PROTOCOLS.into_iter().filter_map(AnyProtocol::get) {
                ffi::class_addProtocol(class, protocol);
            }
            let getter: Imp = std::mem::transmute::<_, Imp>(
                is_handling_send_event as extern "C-unwind" fn(_, _) -> _,
            );
            let setter: Imp = std::mem::transmute::<_, Imp>(
                set_handling_send_event as extern "C-unwind" fn(_, _, _),
            );
            let sender: Imp =
                std::mem::transmute::<_, Imp>(send_event as extern "C-unwind" fn(_, _, _));
            ffi::class_addMethod(
                class,
                sel!(isHandlingSendEvent),
                getter,
                GETTER_TYPES.as_ptr(),
            );
            ffi::class_addMethod(
                class,
                sel!(setHandlingSendEvent:),
                setter,
                SETTER_TYPES.as_ptr(),
            );
            if let Some(original) =
                ffi::class_replaceMethod(class, sel!(sendEvent:), sender, SEND_EVENT_TYPES.as_ptr())
                    .or_else(|| inherited_send_event(class))
            {
                let _ = ORIGINAL_SEND_EVENT.set(std::mem::transmute::<Imp, SendEvent>(original));
            }
        }
    });
}

/// `class_replaceMethod` returns nothing when the class only inherited the method; the
/// superclass' implementation is then the one to keep calling.
unsafe fn inherited_send_event(class: *mut AnyClass) -> Option<Imp> {
    // SAFETY: `class` is a registered class.
    unsafe {
        let superclass = ffi::class_getSuperclass(class);
        let method = ffi::class_getInstanceMethod(superclass, sel!(sendEvent:));
        if method.is_null() {
            return None;
        }
        ffi::method_getImplementation(method)
    }
}
