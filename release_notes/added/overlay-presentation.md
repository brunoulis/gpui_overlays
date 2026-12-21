gpui: Add `OverlayOptions::presentation`. `OverlayPresentation::Immediate`
shows an overlay's frames as soon as the compositor can, without waiting for
the display's refresh, which with `Window::request_early_frame` lowers the
latency of overlays that redraw when data arrives. On macOS it turns off the
Metal layer's display sync. Windows already presents overlays this way, so
both values behave alike there. The default, `Synced`, keeps today's behavior.
