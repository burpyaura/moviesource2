#!/usr/bin/env bash
# Diagnose a broken Rust toolchain on Termux/Android.
# Usage:  bash scripts/doctor-termux.sh
set -uo pipefail

if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
export PATH="$HOME/.cargo/bin:$PATH"

sec() { printf '\n\033[1;36m== %s ==\033[0m\n' "$*"; }
run() { printf '\033[2m$ %s\033[0m\n' "$*"; "$@" 2>&1 | sed 's/^/  /'; }

sec "System"
run uname -a
printf '  PREFIX=%s\n' "${PREFIX:-<unset>}"
if [ -n "${PREFIX:-}" ] && [[ "$PREFIX" == *com.termux* ]]; then
  echo "  Termux: yes"
else
  echo "  Termux: no"
fi

sec "Rust binaries"
run bash -c 'which -a cargo rustc 2>/dev/null'
run cargo --version
run rustc --version

sec "Environment"
printf '  PATH=%s\n' "$PATH"
printf '  RUSTUP_TOOLCHAIN=%s\n' "${RUSTUP_TOOLCHAIN:-<unset>}"
printf '  RUSTFLAGS=%s\n' "${RUSTFLAGS:-<unset>}"
printf '  CARGO_BUILD_TARGET=%s\n' "${CARGO_BUILD_TARGET:-<unset>}"

sec "Conflicting installs"
for d in "$HOME/.cargo" "$HOME/.rustup"; do
  if [ -d "$d" ]; then echo "  present: $d"; else echo "  absent:  $d"; fi
done

sec "Sysroot / std libraries"
if command -v rustc >/dev/null 2>&1; then
  SYSROOT="$(rustc --print sysroot 2>/dev/null)"
  echo "  sysroot: $SYSROOT"
  found=0
  for lib in "$SYSROOT"/lib/rustlib/*/lib; do
    [ -d "$lib" ] || continue
    n=$(find "$lib" -maxdepth 1 -name '*.rlib' 2>/dev/null | wc -l | tr -d ' ')
    echo "  $lib: $n .rlib files"
    [ "$n" -gt 0 ] && found=1
  done
  [ "$found" -eq 1 ] || echo "  PROBLEM: no .rlib files found (std not installed)"
fi

sec "Compile probe"
TMP="$(mktemp -d)"; printf 'fn main(){}\n' > "$TMP/t.rs"
if rustc "$TMP/t.rs" -o "$TMP/t" 2>&1 | sed 's/^/  /'; then
  [ -x "$TMP/t" ] && echo "  OK: hello-world compiles" || echo "  PROBLEM: compile failed"
fi
rm -rf "$TMP"

sec "Disk"
run df -h "$HOME"

printf '\n\033[1;36m== Suggested fix ==\033[0m\n'
cat <<'EOF'
  If "no .rlib files" or the compile probe failed:
    rm -rf ~/.cargo ~/.rustup
    pkg reinstall rust
    hash -r
    cd ~/moviesource2/pikashow-tui && cargo clean && cargo build

  Or skip building entirely and use the prebuilt binary:
    curl -fsSL https://raw.githubusercontent.com/burpyaura/moviesource2/master/install.sh | bash
EOF
