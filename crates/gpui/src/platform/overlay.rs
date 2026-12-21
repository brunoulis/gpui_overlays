use thiserror::Error;

/// Options for a [`WindowKind::Overlay`](crate::WindowKind::Overlay) window.
///
/// An overlay floats above normal windows, including full-screen apps, and never becomes the
/// active (key) window, so the window the user is working in keeps its focus. It is meant for
/// game and HUD overlays. Overlays are not throttled while inactive, because they never become
/// active.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OverlayOptions {
    /// Whether the window appears in the taskbar. Only Windows has a taskbar; other platforms
    /// ignore it.
    pub taskbar: TaskbarPresence,
    /// When the overlay's frames reach the screen.
    pub presentation: OverlayPresentation,
}

/// When an overlay's frames reach the screen.
///
/// Windows presents every window with sync interval 0, which the compositor
/// shows at its next composition, so on Windows both values behave like
/// [`Immediate`](Self::Immediate).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverlayPresentation {
    /// Frames reach the screen at the display's next refresh.
    #[default]
    Synced,
    /// Frames reach the screen as soon as the compositor can show them, without
    /// waiting for the display's refresh. Use it for overlays that redraw when
    /// data arrives, together with
    /// [`Window::request_early_frame`](crate::Window::request_early_frame). It
    /// doesn't lower the latency of an overlay that animates every frame.
    ///
    /// On macOS this turns off the Metal layer's display sync.
    Immediate,
}

/// Whether an overlay window appears in the Windows taskbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskbarPresence {
    /// The window has a taskbar button, grouped with the application's other windows.
    #[default]
    Grouped,
    /// The window has no taskbar button and is left out of Alt+Tab.
    Hidden,
}

/// Returned when the current platform has no overlay window implementation.
#[derive(Debug, Error)]
#[error("overlay windows are not supported on this platform")]
pub struct OverlayNotSupportedError;
