gpui_platform_windows: Don't skip a second refresh when the vsync thread wakes
late. On fast displays the rest of the refresh can take under a millisecond,
which was mistaken for a sleeping monitor and answered by waiting another whole
interval.
