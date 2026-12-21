//! Partial input regions on window servers that route a click by window, not by
//! the part of the window under the cursor (Windows and macOS). Backends read the
//! cursor periodically and let the whole window take or pass input; this decides when.

use crate::{Bounds, Pixels, Point, point, px};

/// Decides whether a window takes pointer input, given its input region and the cursor.
#[doc(hidden)]
pub struct InputRegionTracker {
    region: Option<Vec<Bounds<Pixels>>>,
    /// A button went down inside the region; input stays until it is released.
    grabbed: bool,
    /// What the native window was last told. `None` until the first update.
    accepting: Option<bool>,
    button_was_down: bool,
}

impl InputRegionTracker {
    /// `None` takes all input, `Some(&[])` none, and rectangles only input inside them.
    pub fn new(region: Option<&[Bounds<Pixels>]>) -> Self {
        Self {
            region: region.map(<[_]>::to_vec),
            grabbed: false,
            accepting: None,
            button_was_down: false,
        }
    }

    /// True only with rectangles: the backend must read the cursor periodically.
    pub fn needs_tracking(&self) -> bool {
        self.region.as_ref().is_some_and(|rects| !rects.is_empty())
    }

    /// Takes the cursor in logical window coordinates (`None` if unknown) and
    /// whether any mouse button is down. Returns `Some(accept)` only when the
    /// native window must change, and always on the first call.
    pub fn update(&mut self, cursor: Option<Point<Pixels>>, button_down: bool) -> Option<bool> {
        let pressed = button_down && !self.button_was_down;
        self.button_was_down = button_down;
        let accept = match self.region.as_deref() {
            None => {
                self.grabbed = false;
                true
            }
            Some([]) => {
                self.grabbed = false;
                false
            }
            Some(rects) => {
                let inside =
                    cursor.is_some_and(|cursor| rects.iter().any(|rect| rect.contains(&cursor)));
                // The press reached this window only if it was already taking input.
                if !button_down {
                    self.grabbed = false;
                } else if pressed && inside && self.accepting == Some(true) {
                    self.grabbed = true;
                }
                inside || self.grabbed
            }
        };
        (self.accepting != Some(accept)).then(|| {
            self.accepting = Some(accept);
            accept
        })
    }

    /// Replaces the region. A grab in progress lasts until the button is released.
    pub fn set_region(&mut self, region: Option<&[Bounds<Pixels>]>) {
        self.region = region.map(<[_]>::to_vec);
    }
}

/// Converts a screen cursor position to logical window coordinates, from the
/// window's current origin on that screen and its scale factor.
#[doc(hidden)]
pub fn cursor_to_window(
    cursor_screen: Point<f64>,
    window_origin_screen: Point<f64>,
    scale: f32,
) -> Point<Pixels> {
    let scale = f64::from(scale);
    point(
        px(((cursor_screen.x - window_origin_screen.x) / scale) as f32),
        px(((cursor_screen.y - window_origin_screen.y) / scale) as f32),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::size;

    fn rect() -> Bounds<Pixels> {
        Bounds::new(point(px(10.), px(10.)), size(px(20.), px(20.)))
    }

    fn at(x: f32, y: f32) -> Option<Point<Pixels>> {
        Some(point(px(x), px(y)))
    }

    #[test]
    fn none_always_accepts() {
        let mut tracker = InputRegionTracker::new(None);
        assert!(!tracker.needs_tracking());
        assert_eq!(tracker.update(at(500., 500.), false), Some(true));
        assert_eq!(tracker.update(None, true), None);
    }

    #[test]
    fn empty_never_accepts() {
        let mut tracker = InputRegionTracker::new(Some(&[]));
        assert!(!tracker.needs_tracking());
        assert_eq!(tracker.update(at(15., 15.), false), Some(false));
        assert_eq!(tracker.update(at(15., 15.), true), None);
    }

    #[test]
    fn inside_accepts_outside_passes_through() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert!(tracker.needs_tracking());
        assert_eq!(tracker.update(at(15., 15.), false), Some(true));
        assert_eq!(tracker.update(at(15., 16.), false), None);
        assert_eq!(tracker.update(at(40., 40.), false), Some(false));
    }

    #[test]
    fn edges_are_half_open() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert_eq!(tracker.update(at(10., 10.), false), Some(true));
        assert_eq!(tracker.update(at(30., 30.), false), Some(false));
    }

    #[test]
    fn press_inside_keeps_input_while_dragging_out() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert_eq!(tracker.update(at(15., 15.), false), Some(true));
        assert_eq!(tracker.update(at(15., 15.), true), None);
        assert_eq!(tracker.update(at(40., 40.), true), None);
        assert_eq!(tracker.update(at(40., 40.), false), Some(false));
    }

    #[test]
    fn press_outside_does_not_grab() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert_eq!(tracker.update(at(40., 40.), true), Some(false));
        assert_eq!(tracker.update(at(15., 15.), true), Some(true));
        // The press began outside, so holding the button over the region doesn't start a grab.
        assert_eq!(tracker.update(at(15., 15.), true), None);
        assert_eq!(tracker.update(at(40., 40.), true), Some(false));
    }

    #[test]
    fn region_change_keeps_grab_until_release() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert_eq!(tracker.update(at(15., 15.), false), Some(true));
        assert_eq!(tracker.update(at(15., 15.), true), None);
        let elsewhere = Bounds::new(point(px(100.), px(100.)), size(px(10.), px(10.)));
        tracker.set_region(Some(&[elsewhere]));
        assert_eq!(tracker.update(at(15., 15.), true), None);
        assert_eq!(tracker.update(at(15., 15.), false), Some(false));
        assert_eq!(tracker.update(at(105., 105.), false), Some(true));
    }

    #[test]
    fn fixed_region_ends_grab() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert_eq!(tracker.update(at(15., 15.), false), Some(true));
        assert_eq!(tracker.update(at(15., 15.), true), None);
        // Nothing tracks the cursor with a fixed region, so a grab could never end.
        tracker.set_region(Some(&[]));
        assert_eq!(tracker.update(at(15., 15.), true), Some(false));
    }

    #[test]
    fn unknown_cursor_passes_through() {
        let mut tracker = InputRegionTracker::new(Some(&[rect()]));
        assert_eq!(tracker.update(None, false), Some(false));
    }

    #[test]
    fn cursor_conversion_uses_window_scale() {
        assert_eq!(
            cursor_to_window(point(300., 300.), point(100., 100.), 2.0),
            point(px(100.), px(100.))
        );
    }

    #[test]
    fn cursor_conversion_uses_current_frame() {
        let cursor = point(300., 300.);
        assert_eq!(
            cursor_to_window(cursor, point(100., 100.), 1.0),
            point(px(200.), px(200.))
        );
        assert_eq!(
            cursor_to_window(cursor, point(250., 150.), 1.0),
            point(px(50.), px(150.))
        );
    }
}
