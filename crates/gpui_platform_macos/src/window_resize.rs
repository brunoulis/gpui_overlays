//! Interactive resize of app-drawn window edges. Everything is in AppKit screen
//! coordinates: origin at the bottom left, `y` growing upward.

use gpui::{Bounds, Point, ResizeEdge, Size};

/// A resize started by `start_window_resize`, running until the left button goes up.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ResizeDrag {
    pub edge: ResizeEdge,
    pub start_frame: Bounds<f64>,
    pub start_mouse: Point<f64>,
}

/// The frame after dragging `edge` from `start_mouse` to `mouse`. The edge opposite to the
/// dragged one stays fixed, also when `min` stops the size from shrinking further.
pub(crate) fn resize_frame(
    edge: ResizeEdge,
    start: Bounds<f64>,
    start_mouse: Point<f64>,
    mouse: Point<f64>,
    min: Size<f64>,
) -> Bounds<f64> {
    // -1: the left/bottom side moves, 1: the right/top side moves, 0: neither.
    let (horizontal, vertical): (i8, i8) = match edge {
        ResizeEdge::Top => (0, 1),
        ResizeEdge::TopRight => (1, 1),
        ResizeEdge::Right => (1, 0),
        ResizeEdge::BottomRight => (1, -1),
        ResizeEdge::Bottom => (0, -1),
        ResizeEdge::BottomLeft => (-1, -1),
        ResizeEdge::Left => (-1, 0),
        ResizeEdge::TopLeft => (-1, 1),
    };
    let (dx, dy) = (mouse.x - start_mouse.x, mouse.y - start_mouse.y);
    let (mut origin, mut extent) = (start.origin, start.size);
    if horizontal != 0 {
        extent.width = (start.size.width + f64::from(horizontal) * dx).max(min.width);
        if horizontal < 0 {
            origin.x = start.origin.x + start.size.width - extent.width;
        }
    }
    if vertical != 0 {
        extent.height = (start.size.height + f64::from(vertical) * dy).max(min.height);
        if vertical < 0 {
            origin.y = start.origin.y + start.size.height - extent.height;
        }
    }
    Bounds::new(origin, extent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, size};

    const MIN: Size<f64> = Size {
        width: 20.,
        height: 20.,
    };

    fn start() -> Bounds<f64> {
        Bounds::new(point(0., 0.), size(100., 100.))
    }

    fn drag(edge: ResizeEdge, dx: f64, dy: f64, min: Size<f64>) -> Bounds<f64> {
        resize_frame(
            edge,
            start(),
            point(50., 50.),
            point(50. + dx, 50. + dy),
            min,
        )
    }

    #[test]
    fn right_edge_grows_width_only() {
        assert_eq!(
            drag(ResizeEdge::Right, 30., 0., MIN),
            Bounds::new(point(0., 0.), size(130., 100.))
        );
    }

    #[test]
    fn left_edge_moves_origin_and_shrinks() {
        assert_eq!(
            drag(ResizeEdge::Left, 30., 0., MIN),
            Bounds::new(point(30., 0.), size(70., 100.))
        );
    }

    #[test]
    fn top_edge_grows_height_keeps_origin() {
        assert_eq!(
            drag(ResizeEdge::Top, 0., 20., MIN),
            Bounds::new(point(0., 0.), size(100., 120.))
        );
    }

    #[test]
    fn bottom_edge_moves_origin_down() {
        assert_eq!(
            drag(ResizeEdge::Bottom, 0., -20., MIN),
            Bounds::new(point(0., -20.), size(100., 120.))
        );
    }

    #[test]
    fn corner_combines_both_axes() {
        assert_eq!(
            drag(ResizeEdge::TopLeft, 10., 20., MIN),
            Bounds::new(point(10., 0.), size(90., 120.))
        );
    }

    #[test]
    fn min_size_clamps_without_moving_opposite_edge() {
        let frame = drag(ResizeEdge::Left, 95., 0., MIN);
        assert_eq!(frame.size.width, 20.);
        assert_eq!(frame.origin.x + frame.size.width, 100.);
        let frame = drag(ResizeEdge::Bottom, 0., 95., MIN);
        assert_eq!(frame.size.height, 20.);
        assert_eq!(frame.origin.y + frame.size.height, 100.);
    }
}
