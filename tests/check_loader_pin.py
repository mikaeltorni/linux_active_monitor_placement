"""Verify the vendored framework pin and manifest sha256 verification."""
import hashlib
import json
import os
from pathlib import Path
import subprocess

root = Path(__file__).resolve().parents[1]
support = root / '.installer-support'
manifest = json.loads((support / 'manifest.json').read_text())
for name, expected in manifest['files'].items():
    assert hashlib.sha256((support / name).read_bytes()).hexdigest() == expected, name
PIN = '33d7d1306ec15a46ac11523c540008efc132af08'
support_files = [path for path in sorted(support.rglob('*')) if path.is_file() and '__pycache__' not in path.parts]
loader_source = (support / 'component_loader.sh').read_text()
runtime_source = (support / 'component_runtime.sh').read_text()
# Entry-file content may live in sibling support modules, so substring
# assertions search across all of .installer-support, equally strict.
assert f'ISC_FUNCTIONS_PINNED_REF="{PIN}"' in loader_source, 'component_loader.sh must pin ISC_FUNCTIONS_PINNED_REF to the commit SHA'
assert 'ISC_FUNCTIONS_REF="${ISC_FUNCTIONS_REF:-$ISC_FUNCTIONS_PINNED_REF}"' in loader_source, 'component_loader.sh must default ISC_FUNCTIONS_REF to the pinned commit SHA'
assert any(PIN in path.read_text(errors='replace') for path in support_files), 'pinned ref not found in any .installer-support file'
assert '_isc_verify_file_sha256' in loader_source, 'loader must verify downloads against manifest.json'
assert any('_isc_download_verified' in path.read_text(errors='replace') for path in support_files), 'support modules must download+verify the menu engine before sourcing'
assert 'linux_installation_scripts_functions/${ref}/component_menu.sh' in runtime_source, 'runtime must build the menu download URL from the selected ref'
assert 'ref="${ISC_FUNCTIONS_REF:-$ISC_FUNCTIONS_PINNED_REF}"' in runtime_source, 'runtime must default the menu ref to the pinned commit SHA'
assert any(f'ISC_FUNCTIONS_PINNED_REF:-{PIN}' in path.read_text(errors='replace') for path in support.glob('component_runtime*.sh')), 'pinned ref not found in runtime support modules'
assert any('_isc_verify_file_sha256 "$manifest"' in path.read_text(errors='replace') and 'component_menu.sh' in path.read_text(errors='replace') for path in support_files), 'runtime must sha256-verify the downloaded menu before sourcing'
probe = r'''
set -u
SUPPORT="$1"
PIN="$2"
source "$SUPPORT/component_loader.sh"
rc=0
[[ "${ISC_FUNCTIONS_PINNED_REF:-}" == "$PIN" ]] || rc=1
[[ "${ISC_FUNCTIONS_REF:-}" == "$PIN" ]] || rc=1
MANIFEST="$SUPPORT/manifest.json"
_isc_verify_file_sha256 "$MANIFEST" "$SUPPORT/component_menu.sh" component_menu.sh >/dev/null 2>&1 || rc=1
if _isc_verify_file_sha256 "$MANIFEST" "$SUPPORT/component_menu.sh" component_runtime.sh >/dev/null 2>&1; then rc=1; fi
TMP="$(mktemp -d)"
cp "$SUPPORT/component_menu.sh" "$TMP/tampered.sh"
printf '# tampered\n' >> "$TMP/tampered.sh"
if _isc_verify_file_sha256 "$MANIFEST" "$TMP/tampered.sh" component_menu.sh >/dev/null 2>&1; then rc=1; fi
printf '{"files": {}}' > "$TMP/no-pin.json"
if _isc_verify_file_sha256 "$TMP/no-pin.json" "$SUPPORT/component_menu.sh" component_menu.sh >/dev/null 2>&1; then rc=1; fi
if _isc_verify_file_sha256 "$TMP/missing.json" "$SUPPORT/component_menu.sh" component_menu.sh >/dev/null 2>&1; then rc=1; fi
resolved="$(_isc_resolve_verify_manifest "$TMP/cache" 2>/dev/null)" || rc=1
[[ "$resolved" == "$MANIFEST" ]] || rc=1
rm -rf "$TMP"
printf 'rc=%s\n' "$rc"
exit "$rc"
'''
probe_env = {key: value for key, value in os.environ.items() if key != 'ISC_FUNCTIONS_REF'}
probe_result = subprocess.run(['bash', '-c', probe, 'probe', str(support), PIN], capture_output=True, text=True, env=probe_env)
assert probe_result.returncode == 0, (probe_result.returncode, probe_result.stdout, probe_result.stderr)
print('PASS: loader pins the framework commit SHA and sha256-verifies against manifest.json fail-closed')
