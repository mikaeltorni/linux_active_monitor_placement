# Active Monitor Placement — GNOME multi-monitor window placement

This repository is part of [Mt_stack](https://github.com/mikaeltorni/mt_stack), a collection of independent Linux setup projects.

Active Monitor Placement is a GNOME multi-monitor window placement extension for users who
want new windows to open on the display under the pointer.

[![Last commit](https://img.shields.io/github/last-commit/mikaeltorni/linux_active_monitor_placement)](https://github.com/mikaeltorni/linux_active_monitor_placement/commits/feat/linux_active_monitor_placement_standalone-placement)
[![Commit activity](https://img.shields.io/github/commit-activity/m/mikaeltorni/linux_active_monitor_placement)](https://github.com/mikaeltorni/linux_active_monitor_placement/graphs/commit-activity)
[![Issues](https://img.shields.io/github/issues/mikaeltorni/linux_active_monitor_placement)](https://github.com/mikaeltorni/linux_active_monitor_placement/issues)

[Installation](#install) · [Verification](#verify) · [MIT license](LICENSE.md)

[Linux Workspaces Setup](https://github.com/mikaeltorni/linux_workspaces_setup) manages explicit app-to-monitor rules. [Linux Monitor & Window Hotkeys](https://github.com/mikaeltorni/linux_monitor_window_hotkeys) moves an existing window using shortcuts.

## Quick start

Run as the desktop user with GNOME Shell, Bash, Python 3, and the GNOME settings tools.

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

The Ubuntu 24.04.5 GNOME 46 X11 workstation VM detected the installed extension and confirmed it was active.

Window rules with an explicit monitor take precedence. The X11 helper moves an existing window to the monitor under the pointer.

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
the tools are missing.

## Requirements

- **Tested on:** Ubuntu 24.04.5 LTS (x86_64) with GNOME Shell 46 on X11 — the workstation VM used for verification.
- GNOME Shell 45–50 (extension `metadata.json`); the window-placement helper uses `xdotool` and `xrandr` on X11 and is a silent no-op on Wayland

## Install

Run `bash install.sh` from this checkout as the desktop user. The installer
uses the bundled, MIT-licensed framework and needs Bash, Python 3, and the GNOME
settings tools. The extension declares support for GNOME Shell 45–50.
The installer deploys the extension and enables its UUID
`active-monitor-placement@local` while preserving the other enabled extensions.
GNOME may need to pick up the new extension at the next session start.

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

Use `--config NAME` with a selection preset supplied to the shared installer.
The component has no nested configuration screen. The shared installer also
accepts `--auth`, `--list-configurable-components`,
`--list-select-configure-components`, `--list-component-config-values`, and
`--configure-component ID` (empty/advanced listings for this atomic owner);
the `--flag=value` forms are equivalent. The default installation requires no
authenticated downloads. Installer environment overrides:
`TARGET_USER` / `TARGET_HOME_OVERRIDE` select the target account and home;
`ISC_COMPONENT_LIB_DIR` / `ISC_FUNCTIONS_DIR` point at a framework checkout for
development; `AMP_POLICY_JS` is used only by the Node policy tests.

The installed `~/.local/bin/pin-window-to-active-monitor.sh [WINDOW_ID]` helper
uses `xdotool` and `xrandr` on X11. Without an ID it uses the focused window.

## Verify

Run `bash tests/test_standalone.sh` and `python3 tests/test_menu_cancel.py` to
check setup and cancellation with an isolated home. Run the placement-policy
tests with Node.js.

```bash
AMP_POLICY_JS="$PWD/extension/placementPolicy.js" \
  node --experimental-default-type=module tests/test_placement_policy.mjs
```

## Environment variables

Environment variables owned by this repository (all prefixed `AMP_`):

| Variable | Default | Where read | Meaning |
| --- | --- | --- | --- |
| `AMP_POLICY_JS` | unset | `tests/test_placement_policy.mjs` (`process.env.AMP_POLICY_JS`) | Path to `extension/placementPolicy.js`; used only by the Node placement-policy tests. |

The installer does not write any of these into the user's system (no shell rc
files, `/etc/environment`, or systemd `Environment=` lines), so there is
nothing to overwrite on the target system. `TARGET_USER`,
`TARGET_HOME_OVERRIDE`, `ISC_FUNCTIONS_DIR`, `ISC_COMPONENT_LIB_DIR` and the
other `ISC_*` variables are shared installer-framework knobs owned by
`linux_installation_scripts_functions` / the stack convention, not by this
repository, and are intentionally left unchanged. Test-only fixtures
(`AMP_SETTINGS`, `AMP_EFFECTS` in `tests/test_standalone.sh`) are prefixed for
the same reason.

[MIT license](LICENSE.md) · [Disclaimer](DISCLAIMER.md) · [Provenance](PROVENANCE.md)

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
