gpui: `Window::start_window_resize` now resizes the window on macOS, as it
already did on Windows and Linux. It follows the mouse from app-drawn edges, including
borderless and non-activating overlay windows, and stops at the window's minimum size.
