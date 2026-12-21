//! A process-wide boundary that keeps panics from crossing platform callback
//! entry points (window procedures, AppKit methods, dispatcher trampolines).
//!
//! The first panic poisons the process: later boundary calls skip their
//! closure, because the application state may be half updated. Poisoning is
//! process-wide and permanent: GPUI stays dead until the process restarts, and
//! running the app again, on the same thread or a new one, doesn't revive it.
//! The boundary only takes effect with `panic = "unwind"`.

use std::{
    any::Any,
    panic::{AssertUnwindSafe, catch_unwind},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

/// A panic caught at a platform callback boundary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlatformPanic {
    /// The panic message, or a placeholder for a non-string payload.
    pub message: String,
    /// Always `None` for now: `catch_unwind` does not carry the location, and
    /// the process-wide panic hook belongs to the host.
    pub location: Option<String>,
}

type Hook = Arc<dyn Fn(&PlatformPanic) + Send + Sync>;

static POISONED: AtomicBool = AtomicBool::new(false);
static HOOK: Mutex<Option<Hook>> = Mutex::new(None);
static LISTENER: Mutex<Option<fn()>> = Mutex::new(None);

/// Registers a platform-internal function called once, when the process is
/// poisoned and before the host's hook. It must not run GPUI code; macOS uses
/// it to enqueue hiding its windows, and Windows to wake its message loop.
#[doc(hidden)]
pub fn set_platform_poison_listener(listener: fn()) {
    *LISTENER.lock().unwrap_or_else(|e| e.into_inner()) = Some(listener);
}

/// Registers the function called once, with the first caught panic.
///
/// The hook runs synchronously on the panicking thread, which can be any thread,
/// possibly inside an OS callback. It must not call into GPUI: hand the panic to
/// the host's own code, for example over a channel, and return.
pub fn set_platform_panic_hook(hook: impl Fn(&PlatformPanic) + Send + Sync + 'static) {
    *HOOK.lock().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(hook));
}

/// Whether a platform callback has panicked in this process.
pub fn platform_poisoned() -> bool {
    POISONED.load(Ordering::SeqCst)
}

fn payload_message(payload: &(dyn Any + Send)) -> String {
    if let Some(message) = payload.downcast_ref::<&str>() {
        (*message).to_owned()
    } else if let Some(message) = payload.downcast_ref::<String>() {
        message.clone()
    } else {
        "<non-string panic payload>".to_owned()
    }
}

/// Runs `f`; returns `fallback()` if it panics or the process is poisoned.
///
/// GPUI wraps its own platform callbacks in this boundary. A host that calls
/// into GPUI from its own callbacks, such as `ApplicationHandle::update` or a
/// closure it queues on the main thread, wraps each call too, or routes it
/// through GPUI's foreground executor, whose tasks run inside the boundary.
/// Otherwise a panic there unwinds into the host, or aborts at an `extern "C"`
/// frame. Once [`platform_poisoned`] is true, or the hook has fired, stop
/// calling into GPUI.
pub fn platform_panic_boundary<R>(fallback: impl FnOnce() -> R, f: impl FnOnce() -> R) -> R {
    if platform_poisoned() {
        return fallback();
    }
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(result) => result,
        Err(payload) => {
            if !POISONED.swap(true, Ordering::SeqCst) {
                let panic = PlatformPanic {
                    message: payload_message(payload.as_ref()),
                    location: None,
                };
                let listener = *LISTENER.lock().unwrap_or_else(|e| e.into_inner());
                if let Some(listener) = listener {
                    let _ = catch_unwind(listener);
                }
                let hook = HOOK.lock().unwrap_or_else(|e| e.into_inner()).clone();
                if let Some(hook) = hook {
                    // A panicking hook must not escape the boundary either.
                    let _ = catch_unwind(AssertUnwindSafe(|| hook(&panic)));
                }
            }
            fallback()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    static SERIAL: Mutex<()> = Mutex::new(());
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    static LISTENED: AtomicUsize = AtomicUsize::new(0);
    static LAST: Mutex<String> = Mutex::new(String::new());

    fn reset_for_test() {
        POISONED.store(false, Ordering::SeqCst);
        *HOOK.lock().unwrap() = None;
        *LISTENER.lock().unwrap() = None;
        LISTENED.store(0, Ordering::SeqCst);
        CALLS.store(0, Ordering::SeqCst);
        LAST.lock().unwrap().clear();
    }

    fn counting_hook() {
        set_platform_panic_hook(|panic| {
            CALLS.fetch_add(1, Ordering::SeqCst);
            *LAST.lock().unwrap() = panic.message.clone();
        });
    }

    #[test]
    fn boundary_returns_closure_result() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        assert_eq!(platform_panic_boundary(|| 0, || 7), 7);
        assert!(!platform_poisoned());
    }

    #[test]
    fn panic_returns_fallback_poisons_and_calls_hook_once() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        counting_hook();
        assert_eq!(platform_panic_boundary(|| 0, || panic!("boom")), 0);
        assert!(platform_poisoned());
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(*LAST.lock().unwrap(), "boom");
        // A second panic cannot happen through the boundary (it is skipped).
        assert_eq!(platform_panic_boundary(|| 0, || panic!("again")), 0);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn poisoned_boundary_skips_closure() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        platform_panic_boundary(|| (), || panic!("first"));
        let mut ran = false;
        platform_panic_boundary(|| (), || ran = true);
        assert!(!ran);
    }

    #[test]
    fn panicking_hook_does_not_abort() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        set_platform_panic_hook(|_| panic!("hook panic"));
        assert_eq!(platform_panic_boundary(|| 3, || panic!("boom")), 3);
        assert!(platform_poisoned());
    }

    #[test]
    fn poison_listener_runs_once_before_the_hook() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        reset_for_test();
        set_platform_poison_listener(|| {
            // The hook has not run yet.
            assert_eq!(CALLS.load(Ordering::SeqCst), 0);
            LISTENED.fetch_add(1, Ordering::SeqCst);
        });
        counting_hook();
        platform_panic_boundary(|| (), || panic!("first"));
        platform_panic_boundary(|| (), || panic!("second"));
        assert_eq!(LISTENED.load(Ordering::SeqCst), 1);
        assert_eq!(CALLS.load(Ordering::SeqCst), 1);
    }
}
