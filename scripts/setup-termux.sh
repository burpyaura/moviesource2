#!/usr/bin/env bash
# Build pikashow-tui from source on Termux (Android).
# Usage:  bash scripts/setup-termux.sh
#
# Prefer the prebuilt installer if you just want to run it:
#   curl -fsSL https://raw.githubusercontent.com/burpyaura/moviesource2/master/install.sh | bash
set -euo pipefail

say()  { printf '\n\033[1;36m==> %s\033[0m\n' "$*"; }
warn() { printf '\033[1;33mwarn\033[0m %s\n' "$*" >&2; }
die()  { printf '\n\033[1;31merror: %s\033[0m\n' "$*" >&2; exit 1; }

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"
[ -f pikashow-tui/Cargo.toml ] || die "run this from inside the moviesource2 repo (pikashow-tui/ not found)"

# --- packages ----------------------------------------------------------------
if command -v pkg >/dev/null 2>&1; then
  say "Installing Termux packages (rust, git, mpv, openssl)"
  pkg update -y
  pkg install -y rust git mpv openssl
  hash -r
else
  say "Not on Termux (no 'pkg' command) — skipping package install"
fi

# --- toolchain selection -----------------------------------------------------
# On Termux prefer the packaged rust in $PREFIX/bin. A rustup install in
# ~/.cargo shadows it and cannot find Termux's prebuilt std (the "required to
# be available in rlib format" errors).
if [ -n "${PREFIX:-}" ] && [ -x "$PREFIX/bin/rustc" ]; then
  export PATH="$PREFIX/bin:$PATH"
  if [ -d "$HOME/.rustup" ] || [ -x "$HOME/.cargo/bin/rustc" ]; then
    warn "A rustup install exists in \$HOME (~/.cargo, ~/.rustup). It can conflict"
    warn "with Termux rust. If the build fails, run:"
    warn "  rm -rf ~/.cargo ~/.rustup && pkg reinstall rust && hash -r"
  fi
elif [ -f "$HOME/.cargo/env" ]; then
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
  export PATH="$HOME/.cargo/bin:$PATH"
fi
hash -r
command -v cargo >/dev/null 2>&1 || die "cargo not found. Termux: pkg install rust. Others: https://rustup.rs"

# A rustup toolchain can shadow Termux's packaged rust and fail to find the
# prebuilt std/core rlibs. Detect that early with a tiny compile.
probe="$(mktemp -d)"
if ! printf 'fn main(){}\n' > "$probe/t.rs" || ! rustc "$probe/t.rs" -o "$probe/t" >"$probe/log" 2>&1; then
  warn "rustc cannot compile a trivial program — toolchain looks broken."
  sed 's/^/    /' "$probe/log" | head -20 >&2
  rm -rf "$probe"
  if [ -d "$HOME/.rustup" ] || [ -d "$HOME/.cargo" ]; then
    warn "Found a rustup install in \$HOME. It often conflicts with Termux's rust."
    warn "Fix with:  rm -rf ~/.cargo ~/.rustup && pkg reinstall rust && hash -r"
  else
    warn "Fix with:  pkg reinstall rust && hash -r"
  fi
  die "toolchain broken; see the fix above"
fi
rm -rf "$probe"
say "Toolchain OK ($(rustc --version))"

# --- build -------------------------------------------------------------------
cd pikashow-tui
say "Building pikashow-tui (debug build; may take several minutes)"
if ! cargo build 2>&1 | tee /tmp/pikashow-build.log; then
  if grep -q 'required to be available in rlib format' /tmp/pikashow-build.log; then
    warn "Build failed because the Rust standard library (.rlib) is missing."
    warn "This is a broken/mismatched toolchain, not a code error. Fix with:"
    warn "  rm -rf ~/.cargo ~/.rustup"
    warn "  pkg reinstall rust && hash -r"
    warn "  cd pikashow-tui && cargo clean && cargo build"
  fi
  die "build failed (full log: /tmp/pikashow-build.log)"
fi

BIN="$PWD/target/debug/pikashow-tui"
[ -x "$BIN" ] || die "build did not produce $BIN"

say "Done. Launch with:"
printf '  %s --demo\n' "$BIN"
printf '  %s --player mpv\n' "$BIN"
if [ -n "${PREFIX:-}" ] && [[ "$PREFIX" == *com.termux* ]]; then
  printf '\nOptional: install so you can run just "%s"\n' "pikashow-tui"
  printf '  install -m 755 %s "$PREFIX/bin/pikashow-tui"\n' "$BIN"
fi
