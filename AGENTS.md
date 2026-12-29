# Active monitor placement

## Installer performance

On targeted updates, reuse prerequisites only after their owner's detection
check confirms they are current. For missing, stale or uncertain results,
run the relevant setup and verify again. Honor explicit updates and reinstalls.
Check the placement helper and extension separately before rebuilding.

Group compatible Rust targets in one `cargo build --locked` per workspace
and profile. Show progress and lock waits on stderr. Measure link-time
optimization costs before changing release settings.

Check clean and repeated installs in isolation. For overlapping builds,
verify shared cache behavior and final artifacts. Simulate detection and
build failures to ensure stale outputs cannot signal success.
