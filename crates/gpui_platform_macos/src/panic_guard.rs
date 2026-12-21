//! Keeps panics from unwinding into AppKit or GCD, where they would abort the
//! host process. Wrap the body of every method registered on an Objective-C
//! class, and every C callback handed to the OS, with `guarded!`.

/// Runs `$body`, returning `$fallback` if it panics or GPUI is already
/// poisoned. `return` inside `$body` returns from the body, as before.
/// Windows are hidden by the poison listener, not here.
macro_rules! guarded {
    ($fallback:expr, $body:block) => {
        ::gpui::platform_panic_boundary(|| $fallback, || $body)
    };
}
