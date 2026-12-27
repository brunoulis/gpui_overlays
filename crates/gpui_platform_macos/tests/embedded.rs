//! Runs GPUI inside a host that owns `NSApplication`, its delegate and the run loop, as Flutter
//! does. A binary of its own because AppKit needs the main thread.

#[cfg(target_os = "macos")]
fn main() {
    embedded::main();
}

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
mod embedded {
    use core_foundation_sys::runloop::{CFRunLoopRunInMode, kCFRunLoopDefaultMode};
    use futures::channel::oneshot;
    use gpui::{AppContext as _, EmptyView, Platform as _, WindowAppearance, WindowOptions};
    use gpui_platform_macos::MacPlatform;
    use objc2::{
        ClassType, MainThreadMarker, msg_send,
        rc::Retained,
        runtime::{AnyObject, ClassBuilder, NSObject, Sel},
        sel,
    };
    use objc2_app_kit::NSApplication;
    use objc2_foundation::{NSNotificationCenter, NSString, NSUInteger};
    use std::{
        cell::Cell,
        rc::Rc,
        sync::atomic::{AtomicBool, Ordering},
        time::{Duration, Instant},
    };

    static TERMINATE_REQUESTED: AtomicBool = AtomicBool::new(false);
    const NS_TERMINATE_CANCEL: NSUInteger = 0;

    fn fail(reason: &str) -> ! {
        eprintln!("embedded: {reason}");
        std::process::exit(1);
    }

    fn check(ok: bool, reason: &str) {
        if !ok {
            fail(reason);
        }
    }

    /// Turns the host's run loop until `done` holds. The deadline only reports a hang.
    fn pump_until(mut done: impl FnMut() -> bool, what: &str) {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !done() {
            if Instant::now() > deadline {
                fail(&format!("timed out waiting for {what}"));
            }
            pump_once();
        }
    }

    fn post_screen_parameters_change() {
        // SAFETY: posts a notification with no object on the default center.
        unsafe {
            NSNotificationCenter::defaultCenter().postNotificationName_object(
                &NSString::from_str("NSApplicationDidChangeScreenParametersNotification"),
                None,
            );
        }
    }

    fn pump_once() {
        // SAFETY: called on the main thread with the run loop's own default mode.
        unsafe { CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.01, 0) };
    }

    // Cancels termination so a stray `terminate:` is reported instead of exiting with 0.
    extern "C-unwind" fn should_terminate(_: &AnyObject, _: Sel, _: *mut AnyObject) -> NSUInteger {
        TERMINATE_REQUESTED.store(true, Ordering::SeqCst);
        NS_TERMINATE_CANCEL
    }

    fn new_test_delegate() -> Retained<AnyObject> {
        let mut builder = ClassBuilder::new(c"TestDelegate", NSObject::class())
            .unwrap_or_else(|| fail("TestDelegate is already registered"));
        // SAFETY: the function matches `applicationShouldTerminate:`, which takes the
        // application and returns an `NSApplicationTerminateReply` (an `NSUInteger`).
        unsafe {
            builder.add_method(
                sel!(applicationShouldTerminate:),
                should_terminate as extern "C-unwind" fn(_, _, _) -> _,
            );
        }
        let class = builder.register();
        // SAFETY: `new` on an `NSObject` subclass returns a retained, initialized instance.
        unsafe { msg_send![class, new] }
    }

    pub(crate) fn main() {
        let mtm = MainThreadMarker::new().unwrap_or_else(|| fail("not on the main thread"));

        // The host creates the application and its delegate before GPUI exists.
        let app = NSApplication::sharedApplication(mtm);
        let delegate = new_test_delegate();
        // SAFETY: `delegate` outlives the test, and AppKit only sends it the optional
        // delegate selectors it responds to.
        unsafe {
            let _: () = msg_send![&app, setDelegate: &*delegate];
        }
        app.finishLaunching();

        let platform = Rc::new(MacPlatform::new_embedded());
        let gpui_app = gpui::Application::with_platform(platform.clone());

        let launched = Rc::new(Cell::new(false));
        let (frame_tx, mut frame_rx) = oneshot::channel();
        let handle = gpui_app.run_embedded({
            let launched = launched.clone();
            move |cx| {
                launched.set(true);
                let window = cx.open_window(WindowOptions::default(), move |window, cx| {
                    window.on_next_frame(move |_, _| {
                        let _ = frame_tx.send(());
                    });
                    cx.new(|_| EmptyView)
                });
                cx.foreground_executor()
                    .spawn(async move {
                        if let Err(error) = window.await {
                            fail(&format!("open_window failed: {error:#}"));
                        }
                    })
                    .detach();
            }
        });

        // Replaces the handler the app installed at launch, so the test sees the platform's
        // screen observer fire.
        let screens_changed = Rc::new(Cell::new(0));
        platform.on_displays_changed(Box::new({
            let screens_changed = screens_changed.clone();
            move || screens_changed.set(screens_changed.get() + 1)
        }));
        // From here on the app owns the only reference, so dropping its handle drops the platform.
        drop(platform);

        check(launched.get(), "run_embedded returned before launching");
        check(!app.isRunning(), "run_embedded called [NSApp run]");

        // SAFETY: `delegate` is a getter with no arguments on the live application.
        let current_delegate: *const AnyObject = unsafe { msg_send![&app, delegate] };
        check(
            std::ptr::eq(current_delegate, &*delegate),
            "GPUI replaced the host's application delegate",
        );
        check(
            app.class() == NSApplication::class(),
            "GPUI replaced the host's application class",
        );

        pump_until(
            || match frame_rx.try_recv() {
                Ok(frame) => frame.is_some(),
                Err(_) => fail("the window was dropped before its first frame"),
            },
            "the window's first frame",
        );

        let before = screens_changed.get();
        post_screen_parameters_change();
        pump_until(|| screens_changed.get() > before, "GPUI's screen observer");

        handle.update(|cx| cx.quit());
        // `quit` is deferred to the main queue; one turn delivers it if it was sent.
        pump_once();
        check(
            !TERMINATE_REQUESTED.load(Ordering::SeqCst),
            "cx.quit() asked the host application to terminate",
        );

        handle.update(|cx| cx.set_window_appearance(Some(WindowAppearance::Dark)));
        // SAFETY: `appearance` is a getter with no arguments on the live application.
        let appearance: *const AnyObject = unsafe { msg_send![&app, appearance] };
        check(
            appearance.is_null(),
            "set_window_appearance changed the host application's appearance",
        );

        // Close GPUI's window first: its close handler needs the app to still be alive.
        handle.update(|cx| {
            for window in cx.windows() {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            }
        });
        pump_until(
            || handle.update(|cx| cx.windows().is_empty()),
            "the window to close",
        );
        pump_once();

        // The host drops GPUI while the observer's work is still queued on the main queue.
        let before = screens_changed.get();
        post_screen_parameters_change();
        drop(handle);
        // The platform owns the counter's callback, so this shows the platform is gone.
        check(
            Rc::strong_count(&screens_changed) == 1,
            "dropping the handle did not drop the platform",
        );
        pump_once();
        check(
            screens_changed.get() == before,
            "queued observer work ran after the platform was dropped",
        );
        check(
            !gpui::platform_poisoned(),
            "queued observer work panicked after the platform was dropped",
        );

        app.stop(None);
        std::process::exit(0);
    }
}
