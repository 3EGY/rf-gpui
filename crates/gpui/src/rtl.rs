//! Right-to-left layout. While it is on, every element is placed mirrored inside its parent (the first child of a row stands at
//! the right, a sidebar at the left goes to the right) and text aligned to one side is drawn at the other. The application turns
//! it on for a right-to-left interface language (Arabic, Hebrew, Persian); it is read at every layout, so the next frame after a
//! refresh is drawn the new way.
//!
//! What is not mirrored, as in CSS, where `left` and `right` keep their physical meaning on a right-to-left page: an absolutely
//! positioned element with a `left` or `right` offset of its own (a selection rectangle, a caret, a slider's thumb: places worked
//! out from the pointer or from measured text), what an element paints itself at coordinates it computes (glyphs, canvases), and a
//! window that asks to keep its layout left to right (`Window::keep_left_to_right`).
//!
//! Ported from rustyfiles PR 3326 by 3EGY, which patched the same three places in an older GPUI.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::TextAlign;

#[cfg(not(test))]
static LAYOUT_RTL: AtomicBool = AtomicBool::new(false);

// (one per test thread: the tests run side by side, and one that turns the layout right to left must not move another's
// elements)
#[cfg(test)]
thread_local! {
    static LAYOUT_RTL: AtomicBool = const { AtomicBool::new(false) };
}

/// Lays every window out right to left (true) or left to right (false). Refresh the windows after a change.
pub fn set_layout_rtl(on: bool) {
    #[cfg(not(test))]
    LAYOUT_RTL.store(on, Ordering::Relaxed);
    #[cfg(test)]
    LAYOUT_RTL.with(|l| l.store(on, Ordering::Relaxed));
}

/// Whether windows are laid out right to left (`set_layout_rtl`).
pub fn layout_rtl() -> bool {
    #[cfg(not(test))]
    return LAYOUT_RTL.load(Ordering::Relaxed);
    #[cfg(test)]
    return LAYOUT_RTL.with(|l| l.load(Ordering::Relaxed));
}

/// `align` as it is drawn in a right-to-left layout: left and right swap places, centre stays.
pub fn mirrored_text_align(align: TextAlign) -> TextAlign {
    match align {
        TextAlign::Left => TextAlign::Right,
        TextAlign::Right => TextAlign::Left,
        TextAlign::Center => TextAlign::Center,
    }
}

/// The x of a child's outer box of width `width` that stands at `x` inside a parent `container` wide, mirrored across the parent.
pub(crate) fn mirrored_x(x: f32, width: f32, container: f32) -> f32 {
    container - x - width
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_child_is_placed_mirrored_inside_its_parent() {
        // a 20 wide child at the left edge of a 100 wide parent goes to its right edge, and the other way round
        assert_eq!(mirrored_x(0.0, 20.0, 100.0), 80.0);
        assert_eq!(mirrored_x(80.0, 20.0, 100.0), 0.0);
        // a child as wide as its parent stays; one wider than its parent starts left of it (its far end is reached by scrolling)
        assert_eq!(mirrored_x(0.0, 100.0, 100.0), 0.0);
        assert_eq!(mirrored_x(0.0, 150.0, 100.0), -50.0);
    }

    #[test]
    fn left_and_right_alignment_swap() {
        assert_eq!(mirrored_text_align(TextAlign::Left), TextAlign::Right);
        assert_eq!(mirrored_text_align(TextAlign::Right), TextAlign::Left);
        assert_eq!(mirrored_text_align(TextAlign::Center), TextAlign::Center);
    }
}
