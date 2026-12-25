//! Monitor lookup and window position calculation.

use crate::trace::trace;

/// A rectangle in desktop coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

/// Find the monitor that contains a point.
///
/// Parameters: `monitors` - monitor rectangles; `x`, `y` - point to find.
/// Returns: the last matching monitor, or `None` when the point is off screen.
pub fn monitor_at(monitors: &[Rect], x: i64, y: i64) -> Option<Rect> {
    trace("monitor_at parameters", &(monitors, x, y));
    let result = monitors
        .iter()
        .rev()
        .find(|m| x >= m.x && x < m.x + m.width && y >= m.y && y < m.y + m.height)
        .copied();
    trace("monitor_at result", &result);
    result
}

/// Clamp one window coordinate to a monitor, letting the far edge win.
///
/// Parameters: `position` - wanted coordinate; `size` - window size; `start` - monitor origin; `length` - monitor size.
/// Returns: the clamped coordinate, or `position` when the window size is unknown.
fn clamp_axis(position: i64, size: i64, start: i64, length: i64) -> i64 {
    trace("clamp_axis parameters", &(position, size, start, length));
    let result = if size > 0 {
        position.max(start).min(start + length - size)
    } else {
        position
    };
    trace("clamp_axis result", &result);
    result
}

/// Place a window on another monitor at the same relative position.
///
/// Parameters: `window` - current window rectangle; `current` - its monitor; `target` - destination monitor.
/// Returns: the new window origin.
pub fn moved_origin(window: Rect, current: Rect, target: Rect) -> (i64, i64) {
    trace("moved_origin parameters", &(window, current, target));
    let x = target.x + window.x - current.x;
    let y = target.y + window.y - current.y;
    let result = (
        clamp_axis(x, window.width, target.x, target.width),
        clamp_axis(y, window.height, target.y, target.height),
    );
    trace("moved_origin result", &result);
    result
}
