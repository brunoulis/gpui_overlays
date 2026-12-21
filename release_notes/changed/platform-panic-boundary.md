gpui: A panic inside a platform callback (window procedure, AppKit method,
dispatcher trampoline) no longer aborts the process. The first panic poisons
the process for good: later callbacks are skipped and GPUI stays dead until
the process restarts. macOS hides its windows. On Windows the message loop
exits, the thread's windows are hidden, and `Application::run` returns
without running shutdown (no quit observers, and no waiting on window
teardown). Dropping the app afterwards still runs `Drop` impls, including
GPUI's window drops and the application's own, outside the boundary. Register
`set_platform_panic_hook` to observe the panic; wrap host calls into GPUI in
`platform_panic_boundary`. It only takes effect with `panic = "unwind"`.
