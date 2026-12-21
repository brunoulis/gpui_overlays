gpui: A panic inside a platform callback (window procedure, AppKit method,
dispatcher trampoline) no longer aborts the process. The first panic poisons
the process: later callbacks are skipped, macOS windows are hidden, and on
Windows the message loop exits and `Application::run` returns without running
shutdown (no quit observers, no window teardown). Register
`set_platform_panic_hook` to observe the panic. It only takes effect with
`panic = "unwind"`.
