gpui: `OverlayOptions` has a new field, `presentation`. Struct literals and
patterns that list every field must now include it: set
`presentation: OverlayPresentation::Synced` to keep the previous behavior, or
end the literal with `..Default::default()`.
