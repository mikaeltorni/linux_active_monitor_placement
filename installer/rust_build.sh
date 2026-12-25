#!/usr/bin/env bash
# Build the Rust helpers for the installer. This stays in Bash because it must
# work before any binary exists.

# Pinned rustup release. Plain constants on purpose: the environment must not be
# able to weaken the checksum verification.
AMP_RUSTUP_VERSION=1.29.3
AMP_RUSTUP_SHA256_X86_64=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
AMP_RUSTUP_SHA256_AARCH64=9f608c142e0e38a78957d0661ba1dfaf0b6fb37184cfaa4b9a0aa57af6184282

# Run a command as the target user with their Rust tools on PATH.
# Parameters: $@ - command and arguments. Returns: the command's status.
amp_run_rust() {
  printf 'command=%s\n' "$*" >&2
  local status=0
  run_as_target env PATH="$TARGET_HOME/.cargo/bin:$PATH" "$@" || status=$?
  printf '%s\n' "$status" >&2
  return "$status"
}

# Download the pinned rustup installer, verify it and install a minimal toolchain.
# Parameters: $1 - work directory owned by the target user. Returns: zero on success, nonzero on any download, checksum or setup failure.
amp_bootstrap_rust() {
  printf 'work=%s\n' "$1" >&2
  local work="$1" machine checksum url
  machine="$(uname -m)"
  case "$machine" in
    x86_64) checksum="$AMP_RUSTUP_SHA256_X86_64" ;;
    aarch64) checksum="$AMP_RUSTUP_SHA256_AARCH64" ;;
    *) printf 'Install Rust 1.75 or newer first: no pinned Rust installer for %s.\n1\n' "$machine" >&2; return 1 ;;
  esac
  url="https://static.rust-lang.org/rustup/archive/$AMP_RUSTUP_VERSION/$machine-unknown-linux-gnu/rustup-init"
  printf 'Cargo not found; downloading the Rust toolchain into %s/.cargo and %s/.rustup\n' "$TARGET_HOME" "$TARGET_HOME" >&2
  if command -v curl >/dev/null 2>&1; then
    run_as_target curl --proto '=https' --tlsv1.2 -fsSL "$url" -o "$work/rustup-init" || { printf '1\n' >&2; return 1; }
  else
    run_as_target wget --https-only -q "$url" -O "$work/rustup-init" || { printf '1\n' >&2; return 1; }
  fi
  if ! printf '%s  %s\n' "$checksum" "$work/rustup-init" | sha256sum -c --status -; then
    printf 'The downloaded Rust installer failed SHA-256 verification.\n1\n' >&2
    return 1
  fi
  run_as_target chmod 0755 "$work/rustup-init" || { printf '1\n' >&2; return 1; }
  run_as_target env CARGO_HOME="$TARGET_HOME/.cargo" RUSTUP_HOME="$TARGET_HOME/.rustup" \
    "$work/rustup-init" -y --default-toolchain stable --profile minimal --no-modify-path >&2 || { printf '1\n' >&2; return 1; }
  printf '0\n' >&2
  return 0
}

# Build both helpers and place them directly in a work directory.
# Without a C compiler, the build uses the static target and Rust's own linker.
# Parameters: $1 - work directory owned by the target user. Returns: zero on success, nonzero on failure.
amp_build_helpers() {
  printf 'work=%s\n' "$1" >&2
  local work="$1" target output="$1/target/release" name
  local -a build=(cargo build --quiet --release --locked --offline --manifest-path "$SCRIPT_DIR/Cargo.toml" --target-dir "$work/target")
  if ! amp_run_rust cargo --version >&2; then
    amp_bootstrap_rust "$work" || { printf '1\n' >&2; return 1; }
  fi
  if ! command -v cc >/dev/null 2>&1; then
    target="$(uname -m)-unknown-linux-musl"
    amp_run_rust rustup target add "$target" >&2 || { printf '1\n' >&2; return 1; }
    build=(env RUSTFLAGS='-C linker=rust-lld -C link-self-contained=yes' "${build[@]}" --target "$target")
    output="$work/target/$target/release"
  fi
  amp_run_rust "${build[@]}" >&2 || { printf '1\n' >&2; return 1; }
  for name in pin-window-to-active-monitor enabled-extensions-append; do
    run_as_target mv "$output/$name" "$work/$name" || { printf '1\n' >&2; return 1; }
  done
  printf '0\n' >&2
  return 0
}
