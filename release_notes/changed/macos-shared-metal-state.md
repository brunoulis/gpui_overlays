gpui_platform_macos: Use less memory per window. Windows share one Metal
device, command queue and set of pipelines, and `WindowKind::Overlay` windows
keep two drawables instead of three.
