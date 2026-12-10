#!/usr/bin/env bash
# Set up and build pikashow-tui on Termux (Android).
# Usage:  bash scripts/setup-termux.sh
set -euo pipefail

say() { printf '\n\033[1;36m==> %s\033[0m\n' "$*"; }
die() { printf '\n\033[1;31merror: %s\033[0m\n' "$*" >&2; exit 1; }

# --- 1. Verify we are inside the repo ---------------------------------------
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"
[ -f pikashow-tui/Cargo.toml ] || die "run this script from inside the moviesource2 repo (pikashow-tui/ not found)"

# --- 2. Install dependencies via Termux pkg ---------------------------------
if command -v pkg >/dev/null 2>&1; then
  say "Installing Termux packages (rust, git, mpv)"
  pkg update -y
  pkg install -y rust git mpv
else
  say "Not on Termux (no 'pkg' command) — skipping package install"
fi

# Make cargo available whether it came from rustup (~/.cargo) or a package.
if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi
export PATH="$HOME/.cargo/bin:$PATH"
command -v cargo >/dev/null 2>&1 || die "cargo not found. Install Rust: pkg install rust (Termux) or https://rustup.rs"

# --- 3. Build ----------------------------------------------------------------
cd pikashow-tui
say "Building pikashow-tui (this can take a few minutes on a phone)"
# Debug build is much faster/lighter than release (no LTO) and fine for use.
cargo build

BIN="$PWD/target/debug/pikashow-tui"
[ -x "$BIN" ] || die "build did not produce $BIN"

say "Done. Launch with:"
printf '  %s --demo\n' "$BIN"
printf '  %s --player mpv        # play via mpv\n' "$BIN"
