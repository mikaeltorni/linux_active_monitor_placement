# Active Monitor Placement — GNOME multi-monitor window placement

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Active Monitor Placement is a GNOME multi-monitor window placement extension for users who
want new windows to open on the display under the pointer.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_active_monitor_placement)](https://github.com/mikaeltorni/linux_active_monitor_placement/commits/master)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_active_monitor_placement)](https://github.com/mikaeltorni/linux_active_monitor_placement/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_active_monitor_placement)](https://github.com/mikaeltorni/linux_active_monitor_placement/issues)

[Installation](#install) · [Environment variables](#environment-variables) · [FAQ](#gnome-multi-monitor-window-placement-faq) · [Verification](#verify) · [MIT license](LICENSE.md)

[Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup) manages explicit app-to-monitor rules. [Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) moves an existing window using shortcuts.

## What Active Monitor Placement does

- Opens new windows on the monitor where your pointer is.
- Leaves apps alone when you have pinned them to a monitor.
- Adds an X11 command that moves an existing window to the pointer's monitor.
- Works as soon as it is enabled, with nothing to configure.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11, the workstation VM used for verification.
- **Declared support:** GNOME Shell 45–50 (extension `metadata.json`).
- **Installer tools:** Bash, Python 3 and the GNOME settings tools. No root access, account or API key is needed.
- **Build tools:** the installer builds a small Rust command. It uses your Cargo 1.75 or newer. If Cargo is missing, it downloads a checksum-verified Rust toolchain into `~/.cargo` and `~/.rustup` (about 800 MB, x86_64 and ARM64, needs `curl` or `wget`). A C compiler is not required.
- **Optional:** `xdotool` and `xrandr` for the X11 window-moving command. It does nothing on Wayland.

## Quick start

Clone the repository and list its installer components:

```bash
git clone https://github.com/mikaeltorni/linux_active_monitor_placement.git
cd linux_active_monitor_placement
bash install.sh --list-components
```

Install the extension for the current desktop user and check the result:

```bash
bash install.sh --select active_monitor_placement
bash install.sh --detect
```

Then load the extension: on X11 press `Alt+F2`, type `r` and press Enter; on Wayland,
log out and back in. Open a new window to see it appear on the pointer's monitor.

To update later, run
`git pull && bash install.sh --reconfigure active_monitor_placement` and load the
extension again. You can also choose this project in the
[mt_stack](https://github.com/mikaeltorni/mt_stack) installer.

## Install

Run these commands from this checkout as the desktop user.
The installer deploys the extension and enables its UUID
`active-monitor-placement@local` while preserving the other enabled extensions.

| Command | Behavior |
| --- | --- |
| `bash install.sh` | Open the terminal selection menu, or use defaults without a terminal. |
| `bash install.sh --list-components` | List the `active_monitor_placement` component and its default state. |
| `bash install.sh --select active_monitor_placement` | Install the extension and helper. |
| `bash install.sh --default`, `bash install.sh --all` | Install the component without opening the menu. |
| `bash install.sh --detect` | Show whether the owned extension and helper files are present. |
| `bash install.sh --reconfigure active_monitor_placement` | Reapply installation. |
| `bash install.sh --uninstall active_monitor_placement` | Disable the extension and remove its files and helper. |
| `bash install.sh --export-selection` | Print the resolved selection as JSON. |
| `bash install.sh --help` | List shared installer flags, including configuration and advanced discovery. |

The installer changes only these things, all in your own account, so it needs no `sudo`:

- The extension in `~/.local/share/gnome-shell/extensions/active-monitor-placement@local/`.
- The command `~/.local/bin/pin-window-to-active-monitor.sh`.
- GNOME's list of enabled extensions.
- The Rust toolchain described in [Requirements](#requirements), only if you have no Cargo.

Uninstalling reverses the first three. It keeps the Rust toolchain and the cloned folder.

Use `--config NAME` with a selection file you have saved in `installation_configs/`.
The component has no nested configuration screen. The shared installer also
accepts `--auth`, `--list-configurable-components`,
`--list-select-configure-components`, `--list-component-config-values`, and
`--configure-component ID` (empty/advanced listings for this atomic owner);
the `--flag=value` forms are equivalent. The default installation requires no
authenticated downloads.

## How placement works

On `window-created`, the extension re-checks the new window at fixed delays
(150, 400, 900, 1600 ms) and moves it to the monitor under the pointer once
the placement settles. Skip-taskbar (utility) windows are never moved, and
apps with an explicit monitor pin in `~/.config/app-rules/user-rules.json`
(owned by `linux_workspaces_setup`; built-in exclusions include SmartGit,
GitKraken, MonkeyType, and Chrome PWAs) keep their pinned monitor. The
extension has **no gsettings schema of its own** — there are no extension
keys to configure, and it registers **no keyboard shortcuts**; the only
system key it touches is appending its UUID to `org.gnome.shell
enabled-extensions` (removed again on uninstall).

The X11 helper `~/.local/bin/pin-window-to-active-monitor.sh [WINDOW_ID]` uses
`xdotool` and `xrandr`: with an ID it pins that window, without one the
focused window; it clamps to the monitor work area, preserves the relative
position inside the monitor, and exits 0 as a silent no-op on Wayland or when
the tools are missing. For example, click a window to choose it, then move it to
the monitor the pointer is on 3 seconds later:

```bash
id=$(xdotool selectwindow); sleep 3
~/.local/bin/pin-window-to-active-monitor.sh "$id"
```

To move windows this way with a key press, add the command as a custom shortcut in
GNOME Settings under **Keyboard**.

## Environment variables

There is nothing you need to set. `AMP_DEBUG` is for the window-moving command. The
installer reads the other optional variables and does not save them:

| Variable | Default | What it does |
| --- | --- | --- |
| `TARGET_USER` | current user | Desktop account to install for. With `sudo`, the account that ran `sudo` is used instead |
| `AMP_DEBUG` | off | Set to `1` when running the window-moving command to print each step it takes |
| `ISC_CONFIG_NAME` | `default.json` | Selection file in `installation_configs/`; same as `--config` |
| `ISC_LOG_DIR` | `.log/` in the checkout | Folder for the shared installer log, `installer_components.log` |
| `ISC_LOG_LEVEL` | `debug` | Least important message to log: `verbose`, `debug`, `info`, `warn` or `error` |
| `XDG_STATE_HOME` | `~/.local/state` | Records of installed components go to `isc/receipts/` below this folder |
| `TARGET_HOME_OVERRIDE` | that user's home directory | Home directory to install into |
| `ISC_COMPONENT_LIB_DIR` / `ISC_FUNCTIONS_DIR` | bundled copy | Another copy of the installer support files, for development |

The extension has no stored settings or preferences window.

## GNOME multi-monitor window placement FAQ

### Which monitor gets a newly opened window?

The extension considers the monitor under the pointer when the window opens. Existing explicit app-to-monitor rules take precedence.

### Can I move an existing window with the same installer?

Yes. The installer deploys `~/.local/bin/pin-window-to-active-monitor.sh` for X11. Omit the ID to use the focused window.

### What do I need for the X11 helper?

The helper uses `xdotool` and `xrandr` in an X11 session. The GNOME Shell extension handles new-window placement separately.

### How do I check that the extension files were installed?

Run `bash install.sh --detect` from the checkout. It reports the status of the `active_monitor_placement` component.

### What does uninstall remove?

Run `bash install.sh --uninstall active_monitor_placement` to disable and remove the extension and its installed helper. This is the reverse of the selected component’s deployment.

### Why does a window still open on another monitor?

The app may have a monitor rule in `~/.config/app-rules/user-rules.json`, or be one of the built-in exclusions listed in [How placement works](#how-placement-works). If no window follows the pointer, load the extension again as described in [Quick start](#quick-start).

### Why is the extension enabled but not running?

GNOME may have all user extensions turned off, which this installer does not change. Run `gnome-extensions info active-monitor-placement@local` to see its state, and `gsettings set org.gnome.shell disable-user-extensions false` to allow user extensions.

### Do I need the related projects?

No, both are optional. [Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup) adds the per-app monitor rules this extension respects. [Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) adds shortcuts for moving windows you already have open.

## Verify

Run `bash tests/test_standalone.sh` and `python3 tests/test_menu_cancel.py` to
check setup and cancellation with an isolated home. The setup test needs Cargo.
Run `cargo test` and, after `cargo build --release`, `python3 tests/test_pin_window.py`
to check the Rust commands. Run the placement-policy
tests with Node.js.

```bash
AMP_POLICY_JS="$PWD/extension/placementPolicy.js" \
  node --experimental-default-type=module tests/test_placement_policy.mjs
```

## License

Active Monitor Placement uses the [MIT license](LICENSE.md) and comes with a [disclaimer](DISCLAIMER.md). [Provenance](PROVENANCE.md) records where the code came from.
