gpui: Add `WindowKind::Overlay` for game and HUD overlays: always-on-top
windows that never become active, so showing, clicking or activating one
leaves focus where it was, even with `WindowOptions::focus` set. Overlays are
not limited by `inactive_frame_interval`. On macOS an overlay is a
non-activating panel above full-screen apps and on every Space. On Windows it
is a topmost `WS_EX_NOACTIVATE` pop-up, and `OverlayOptions::taskbar` chooses
whether it gets a taskbar button; it can't be zoomed, because Win32 maximizes
only by activating. Linux, the web and iOS reject overlays with
`OverlayNotSupportedError`.
