//! Calls to `xdotool` and `xrandr`, and parsing of their output.

use std::os::unix::fs::PermissionsExt;
use std::process::{Command, Stdio};

use crate::geometry::Rect;
use crate::trace::trace;

/// Check whether a program can be run from `PATH`.
///
/// Parameters: `program` - program name.
/// Returns: true when an executable file with that name exists.
pub fn has_program(program: &str) -> bool {
    trace("has_program parameters", &program);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let result = std::env::split_paths(&path).any(|directory| {
        directory
            .join(program)
            .metadata()
            .is_ok_and(|data| data.is_file() && data.permissions().mode() & 0o111 != 0)
    });
    trace("has_program result", &result);
    result
}

/// Run a program and collect what it prints.
///
/// Parameters: `program` - program name; `args` - its arguments.
/// Returns: its stdout, or empty text when it cannot be started.
fn output_of(program: &str, args: &[&str]) -> String {
    trace("output_of parameters", &(program, args));
    let result = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
        .unwrap_or_default();
    trace("output_of result", &result);
    result
}

/// Read one number from `NAME=VALUE` lines.
///
/// Parameters: `text` - lines printed by `xdotool --shell`; `name` - value name.
/// Returns: the number, or `None` when it is missing or invalid.
fn shell_number(text: &str, name: &str) -> Option<i64> {
    trace("shell_number parameters", &(text, name));
    let result = text
        .lines()
        .filter_map(|line| line.split_once('='))
        .find(|(key, _)| *key == name)
        .and_then(|(_, value)| value.trim().parse().ok());
    trace("shell_number result", &result);
    result
}

/// Find the focused window.
///
/// Parameters: none.
/// Returns: the window ID, or empty text when no window has focus.
pub fn active_window() -> String {
    trace("active_window parameters", &"none");
    let result = output_of("xdotool", &["getactivewindow"]).trim().to_owned();
    trace("active_window result", &result);
    result
}

/// Find the mouse pointer.
///
/// Parameters: none.
/// Returns: the pointer position, or `None` when it is unavailable.
pub fn pointer() -> Option<(i64, i64)> {
    trace("pointer parameters", &"none");
    let text = output_of("xdotool", &["getmouselocation", "--shell"]);
    let result = shell_number(&text, "X").zip(shell_number(&text, "Y"));
    trace("pointer result", &result);
    result
}

/// Find a window's position and size.
///
/// Parameters: `window` - window ID.
/// Returns: the window rectangle with zero for an unknown size, or `None` when it has no position.
pub fn window_rect(window: &str) -> Option<Rect> {
    trace("window_rect parameters", &window);
    let text = output_of("xdotool", &["getwindowgeometry", "--shell", window]);
    let position = shell_number(&text, "X").zip(shell_number(&text, "Y"));
    let result = position.map(|(x, y)| Rect {
        x,
        y,
        width: shell_number(&text, "WIDTH").unwrap_or(0),
        height: shell_number(&text, "HEIGHT").unwrap_or(0),
    });
    trace("window_rect result", &result);
    result
}

/// Parse a monitor geometry such as `3840/700x2160/390+0+2160`.
///
/// Parameters: `token` - one word from `xrandr --listmonitors`.
/// Returns: the monitor rectangle, or `None` when the word is not a geometry.
fn parse_monitor(token: &str) -> Option<Rect> {
    trace("parse_monitor parameters", &token);
    let parse = || {
        let (size, offsets) = token.split_once('+')?;
        let (x, y) = offsets.split_once('+')?;
        let (width, height) = size.split_once('x')?;
        Some(Rect {
            x: x.parse().ok()?,
            y: y.parse().ok()?,
            width: width.split_once('/')?.0.parse().ok()?,
            height: height.split_once('/')?.0.parse().ok()?,
        })
    };
    let result = parse();
    trace("parse_monitor result", &result);
    result
}

/// List the connected monitors.
///
/// Parameters: none.
/// Returns: monitor rectangles in `xrandr` order.
pub fn monitors() -> Vec<Rect> {
    trace("monitors parameters", &"none");
    let text = output_of("xrandr", &["--listmonitors"]);
    let result = text.split_whitespace().filter_map(parse_monitor).collect();
    trace("monitors result", &result);
    result
}

/// Ask the window manager to move a window, ignoring refusal.
///
/// Parameters: `window` - window ID; `x`, `y` - new origin.
/// Returns: nothing.
pub fn move_window(window: &str, x: i64, y: i64) {
    trace("move_window parameters", &(window, x, y));
    output_of(
        "xdotool",
        &["windowmove", window, &x.to_string(), &y.to_string()],
    );
    trace("move_window result", &());
}
