gpui: `Window::set_input_region` now works on Windows and macOS, including
partial regions, so a game overlay can take clicks on its controls and let the
rest through to the game below. With rectangles, GPUI reads the cursor at about
60 Hz and switches the whole window between taking and passing input. A button
pressed inside the region keeps input in the window until it is released. The
web, iOS and Linux headless backends ignore input regions.
