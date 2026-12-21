//! Keeps panics from unwinding into AppKit or GCD, where they would abort the
//! host process. Wrap the body of every method registered on an Objective-C
//! class, and every C callback handed to the OS, with `guarded!`.

use std::sync::atomic::{AtomicBool, Ordering};

static WINDOWS_HIDDEN: AtomicBool = AtomicBool::new(false);

/// Runs `$body`, returning `$fallback` if it panics or GPUI is already
/// poisoned. `return` inside `$body` returns from the body, as before.
macro_rules! guarded {
    ($fallback:expr, $body:block) => {
        ::gpui::platform_panic_boundary(
            || {
                crate::panic_guard::hide_windows_once();
                $fallback
            },
            || $body,
        )
    };
}

/// Hides the GPUI windows once, from the main queue. Windows stay alive:
/// their state may be half updated, so they are not closed. This never touches
/// `App` state.
pub(crate) fn hide_windows_once() {
    if !WINDOWS_HIDDEN.swap(true, Ordering::SeqCst) {
        crate::window::hide_gpui_windows_on_main_queue();
    }
}
