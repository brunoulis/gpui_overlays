gpui: Foreground tasks spawned through an `App` are dropped instead of run once
the app is released. A window's close handler that runs after an embedder drops
the app no longer panics with "app was released before async operation completed".
