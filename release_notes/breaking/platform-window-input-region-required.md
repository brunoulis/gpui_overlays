gpui: `PlatformWindow::set_input_region` no longer has a default. Custom
backends must implement it, with an explicit no-op if they can't restrict
pointer input.
