gpui: Add `Window::request_early_frame`, which delivers a window's pending
frame as soon as the current update returns instead of at the next refresh.
Use it after notifying views about data pushed from outside GPUI, such as
telemetry for an overlay, to cut its latency to the screen. A window still
presents at most once per refresh interval, and without pending frame demand
the call does nothing. macOS 14+ and Windows draw early. Older macOS, Linux,
the web and iOS deliver the frame at the next refresh.
