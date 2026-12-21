gpui_platform_macos: Add an embedded mode for hosts such as Flutter that own
`NSApplication`, its delegate and the main run loop. Create it with
`gpui_platform::embedded()` or `MacPlatform::new_embedded()` and start it with
`Application::run_embedded`. GPUI keeps receiving screen, keyboard layout,
sleep and wake notifications, and skips quitting, restarting, menus, the Dock
menu, opening URLs, reopening, activation, hiding, the activation policy and
the app-wide appearance with a warning.
