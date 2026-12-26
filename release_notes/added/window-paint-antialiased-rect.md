gpui: Add `Window::paint_antialiased_rect` and
`Window::paint_antialiased_outline`, which fill and stroke rounded rectangles
without rounding their edges to device pixels first. Bars and meters that grow
by less than a pixel per frame move smoothly with them, at a fraction of the
cost of a `Path`.
