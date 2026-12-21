gpui: `PlatformWindow` has a new required method, `request_early_frame`.
Custom backends must implement it, with an explicit no-op if their frames can
only arrive at the next refresh.
