//! Move a window to the monitor under the mouse pointer.
//!
//! Usage: `pin-window-to-active-monitor.sh [WINDOW_ID]` (default: the focused
//! window). The installed name keeps its `.sh` suffix because other projects
//! and custom shortcuts call it. Keyboard shortcuts do not move the pointer, so
//! it stays on the monitor in use when a new window opens somewhere else.
//!
//! The command always exits 0: without X11, `xdotool` or `xrandr` it explains
//! why on stderr and moves nothing.

mod desktop;
mod geometry;
mod trace;

use trace::trace;

/// Move the requested window when it is on another monitor than the pointer.
///
/// Parameters: `requested` - window ID, or empty text for the focused window.
/// Returns: the message to show, or `None` when the window is already in place.
fn pin_window(requested: String) -> Option<String> {
    trace("pin_window parameters", &requested);
    let result = try_pin_window(requested).unwrap_or_else(Some);
    trace("pin_window result", &result);
    result
}

/// Check each requirement in order, then move the window.
///
/// Parameters: `requested` - window ID, or empty text for the focused window.
/// Returns: the optional success message, or the reason nothing could be moved.
fn try_pin_window(requested: String) -> Result<Option<String>, String> {
    trace("try_pin_window parameters", &requested);
    for program in ["xdotool", "xrandr"] {
        if !desktop::has_program(program) {
            return Err(format!("{program} not found; nothing to do."));
        }
    }
    let id = if requested.is_empty() {
        desktop::active_window()
    } else {
        requested
    };
    if id.is_empty() {
        return Err("no window to move.".to_owned());
    }
    let (pointer_x, pointer_y) = desktop::pointer().ok_or("could not get pointer location.")?;
    let window = desktop::window_rect(&id)
        .ok_or_else(|| format!("could not get window geometry for {id}."))?;
    let monitors = desktop::monitors();
    if monitors.is_empty() {
        return Err("could not parse monitor layout.".to_owned());
    }
    let center_x = window.x + window.width / 2;
    let center_y = window.y + window.height / 2;
    let (target, current) = geometry::monitor_at(&monitors, pointer_x, pointer_y)
        .zip(geometry::monitor_at(&monitors, center_x, center_y))
        .ok_or("could not determine monitor for pointer or window.")?;
    let result = if (target.x, target.y) == (current.x, current.y) {
        None
    } else {
        let (x, y) = geometry::moved_origin(window, current, target);
        desktop::move_window(&id, x, y);
        Some(format!(
            "moved window {id} to monitor at {},{} (pos {x},{y})",
            target.x, target.y
        ))
    };
    trace("try_pin_window result", &result);
    Ok(result)
}

/// Run the command and print its message on stderr.
///
/// Parameters: none.
/// Returns: nothing.
fn main() {
    trace("main parameters", &"none");
    let requested = std::env::args_os()
        .nth(1)
        .map(|id| id.to_string_lossy().into_owned())
        .unwrap_or_default();
    if let Some(message) = pin_window(requested) {
        eprintln!("pin-window-to-active-monitor: {message}");
    }
    trace("main result", &());
}
