gpui: Foreground tasks spawned through an `App` are dropped instead of run once
the app is released. A window's close handler that runs after an embedder drops
the app no longer panics with "app was released before async operation completed".
Awaiting a plain `Task` of a released app now panics with "Task polled after
completion"; await `Task::fallible()` instead where the app may be gone.
