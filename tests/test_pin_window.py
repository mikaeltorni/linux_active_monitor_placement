"""Check the pin-window command against fake xdotool and xrandr programs."""
import os
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[1]
DEFAULT_COMMAND = ROOT / "scripts/pin-window-to-active-monitor.sh"
COMMAND = os.environ.get("AMP_PIN_COMMAND", str(DEFAULT_COMMAND))
PREFIX = "pin-window-to-active-monitor: "
MONITORS = """Monitors: 3
 0: +*DP-4 3840/700x2160/390+0+2160  DP-4
 1: +DP-2 1920/520x1080/290+0+0  DP-2
 2: +HDMI-1 1280/300x1024/270+3840+2160  HDMI-1
"""
XDOTOOL = """#!/bin/sh
case "$1" in
  getactivewindow) printf '%s' "$FAKE_ACTIVE" ;;
  getmouselocation) printf '%s' "$FAKE_POINTER" ;;
  getwindowgeometry) [ -n "$FAKE_WINDOW" ] || exit 1; printf '%s' "$FAKE_WINDOW" ;;
  windowmove) printf '%s\\n' "$*" >> "$FAKE_MOVES" ;;
esac
"""
XRANDR = """#!/bin/sh
printf '%s' "$FAKE_MONITORS"
"""


def shell_values(**values):
    """Format values like xdotool --shell.

    Parameters: values - names and numbers to print.
    Returns: one NAME=VALUE line per value.
    """
    print(f"values={values}")
    result = "".join(f"{name}={value}\n" for name, value in values.items())
    print(result)
    return result


def run_case(pointer, window, *, args=("77",), active="", monitors=MONITORS, tools=("xdotool", "xrandr")):
    """Run the command once with fake desktop tools.

    Parameters: pointer - fake pointer output; window - fake geometry output; args - command arguments; active - focused window id; monitors - fake xrandr output; tools - fake programs to provide.
    Returns: exit code, stdout, stderr without its prefix, and recorded moves.
    """
    print(f"pointer={pointer!r} window={window!r} args={args} active={active!r} monitors={monitors!r} tools={tools}")
    with TemporaryDirectory() as directory:
        home = Path(directory)
        programs = home / "bin"
        programs.mkdir()
        for name in ("grep",):
            (programs / name).symlink_to(f"/usr/bin/{name}")
        for name, source in (("xdotool", XDOTOOL), ("xrandr", XRANDR)):
            if name in tools:
                (programs / name).write_text(source)
                (programs / name).chmod(0o755)
        moves = home / "moves"
        env = {
            "HOME": directory, "PATH": str(programs), "FAKE_ACTIVE": active,
            "FAKE_POINTER": pointer, "FAKE_WINDOW": window,
            "FAKE_MONITORS": monitors, "FAKE_MOVES": str(moves),
        }
        command = [COMMAND, *args]
        if COMMAND.endswith(".sh") and Path(COMMAND).read_bytes()[:2] == b"#!":
            command.insert(0, "/usr/bin/bash")
        done = subprocess.run(command, env=env, capture_output=True, text=True, timeout=10)
        result = (done.returncode, done.stdout, done.stderr.removeprefix(PREFIX).strip(),
                  moves.read_text().strip() if moves.exists() else "")
    print(result)
    return result


def main():
    """Check every public outcome of the command.

    Parameters: none.
    Returns: None.
    """
    print("parameters=none")
    main_pointer = shell_values(X=100, Y=2300, SCREEN=0, WINDOW=5)
    side_pointer = shell_values(X=4000, Y=2300, SCREEN=0, WINDOW=5)
    window = shell_values(WINDOW=77, X=50, Y=60, WIDTH=800, HEIGHT=600, SCREEN=0)
    moved = "moved window 77 to monitor at 0,2160 (pos 50,2220)"
    clamped = shell_values(WINDOW=77, X=1100, Y=900, WIDTH=800, HEIGHT=100, SCREEN=0)
    oversized = shell_values(WINDOW=77, X=0, Y=0, WIDTH=1900, HEIGHT=1070, SCREEN=0)
    left_edge = shell_values(WINDOW=77, X=-20, Y=-10, WIDTH=800, HEIGHT=600, SCREEN=0)
    sizeless = shell_values(X=-0, Y=5)
    cases = {
        "moves": (run_case(main_pointer, window), moved, "windowmove 77 50 2220"),
        "focused window": (run_case(main_pointer, window, args=(), active="77\n"), moved, "windowmove 77 50 2220"),
        "clamps right": (run_case(side_pointer, clamped), "moved window 77 to monitor at 3840,2160 (pos 4320,3060)", "windowmove 77 4320 3060"),
        "oversized": (run_case(side_pointer, oversized), "moved window 77 to monitor at 3840,2160 (pos 3220,2114)", "windowmove 77 3220 2114"),
        "clamps left": (run_case(main_pointer, left_edge), "moved window 77 to monitor at 0,2160 (pos 0,2160)", "windowmove 77 0 2160"),
        "no size": (run_case(main_pointer, sizeless), "moved window 77 to monitor at 0,2160 (pos 0,2165)", "windowmove 77 0 2165"),
        "same monitor": (run_case(shell_values(X=10, Y=10), window), "", ""),
        "no xdotool": (run_case(main_pointer, window, tools=("xrandr",)), "xdotool not found; nothing to do.", ""),
        "no xrandr": (run_case(main_pointer, window, tools=("xdotool",)), "xrandr not found; nothing to do.", ""),
        "no window": (run_case(main_pointer, window, args=()), "no window to move.", ""),
        "no pointer": (run_case("", window), "could not get pointer location.", ""),
        "closed window": (run_case(main_pointer, ""), "could not get window geometry for 77.", ""),
        "no monitors": (run_case(main_pointer, window, monitors="Monitors: 0\n"), "could not parse monitor layout.", ""),
        "off screen": (run_case(shell_values(X=9000, Y=9000), window), "could not determine monitor for pointer or window.", ""),
    }
    for name, (actual, message, moves) in cases.items():
        assert actual == (0, "", message, moves), (name, actual, message, moves)
    print(f"PASS: {len(cases)} pin-window outcomes")
    print(None)


if __name__ == "__main__":
    main()
