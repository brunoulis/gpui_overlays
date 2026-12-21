gpui: `WindowKind` has a new `Overlay` variant, and the enum isn't
`#[non_exhaustive]`, so exhaustive `match`es on `WindowKind` stop compiling.
Add an arm for `WindowKind::Overlay(_)`; custom backends that can't show
overlays return `gpui::overlay::OverlayNotSupportedError` from `open_window`.
