// SPDX-License-Identifier: GPL-3.0-or-later

//! The window's frame, which rust-glass leaves to Windows unless it is told otherwise.
//!
//! Our launcher draws its own: no title bar, thin lines in the corner to minimise and close, and a
//! margin along the edges that resizes it. That needs winit's handle, which rust-glass does not
//! expose — so we build against the copy in `launcher/rust-glass`, patched for `Context::window`.
//! Everything here takes the handle from the context on the frame that asks for it; nothing is kept
//! between frames beyond the parts of the frame being dragged.

use rust_glass::prelude::*;
use rust_glass::winit::window::{ResizeDirection, Window};

/// How far into the window a press starts a resize rather than a click.
pub const EDGE: f32 = 6.0;
/// The corner Windows would give away to a resize; kept narrow, so the launcher's rounded corner
/// stays clickable.
const CORNER: f32 = 12.0;

/// Removes the frame Windows would draw. Runs before the first frame, so none is ever shown.
pub fn claim(window: &Window) {
    window.set_decorations(false);
}

/// What the pointer is doing at an edge of the window.
pub fn edge_at(screen: Rect, pointer: Option<Vec2>) -> Option<ResizeDirection> {
    let Some(pointer) = pointer else { return None };
    let (l, r) = (pointer.x <= screen.left() + EDGE, pointer.x >= screen.right() - EDGE);
    let (t, b) = (pointer.y <= screen.top() + EDGE, pointer.y >= screen.bottom() - EDGE);
    let corner_l = pointer.x <= screen.left() + CORNER;
    let corner_r = pointer.x >= screen.right() - CORNER;
    let corner_t = pointer.y <= screen.top() + CORNER;
    let corner_b = pointer.y >= screen.bottom() - CORNER;
    match (l, r, t, b) {
        (true, _, true, _) if corner_l && corner_t => Some(ResizeDirection::NorthWest),
        (_, true, true, _) if corner_r && corner_t => Some(ResizeDirection::NorthEast),
        (true, _, _, true) if corner_l && corner_b => Some(ResizeDirection::SouthWest),
        (_, true, _, true) if corner_r && corner_b => Some(ResizeDirection::SouthEast),
        (true, ..) => Some(ResizeDirection::West),
        (_, true, ..) => Some(ResizeDirection::East),
        (_, _, true, _) => Some(ResizeDirection::North),
        (_, _, _, true) => Some(ResizeDirection::South),
        _ => None,
    }
}

/// Moves the window while the bar is held.
pub fn drag(window: Option<&Window>) {
    if let Some(window) = window {
        let _ = window.drag_window();
    }
}
/// Draws the new edge from where the pointer takes it.
pub fn resize(window: Option<&Window>, direction: ResizeDirection) {
    if let Some(window) = window {
        let _ = window.drag_resize_window(direction);
    }
}

/// Shrinks the window to the task bar.
pub fn minimise(window: Option<&Window>) {
    if let Some(window) = window {
        window.set_minimized(true);
    }
}
