#!/usr/bin/env bash
# pikashow-tui installer (Termux / Linux)
#
#   curl -fsSL https://raw.githubusercontent.com/burpyaura/moviesource2/master/install.sh | bash
#
# Downloads the prebuilt binary from the latest GitHub release, verifies its
# SHA-256 checksum and installs it. No Rust toolchain or build step required.
#
# Options:
#   --version <tag>   install a specific release tag (default: latest)
#   --dir <path>      install to a custom directory
#   --uninstall       remove an installed binary
#   --no-modify-path  do not touch shell profile files
#   --dry-run         print what would happen, write nothing
set -euo pipefail

REPO="burpyaura/moviesource2"
BIN_NAME="pikashow-tui"
VERSION=""
CUSTOM_DIR=""
UNINSTALL=0
MODIFY_PATH=1
DRY_RUN=0

C_BLUE=$'\033[1;34m'; C_GREEN=$'\033[1;32m'; C_YELLOW=$'\033[1;33m'
C_RED=$'\033[1;31m'; C_DIM=$'\033[2m'; C_RESET=$'\033[0m'

log()  { printf '%s==>%s %s\n' "$C_BLUE" "$C_RESET" "$*"; }
ok()   { printf '%s  ok%s %s\n' "$C_GREEN" "$C_RESET" "$*"; }
warn() { printf '%swarn%s %s\n' "$C_YELLOW" "$C_RESET" "$*" >&2; }
err()  { printf '%serror%s %s\n' "$C_RED" "$C_RESET" "$*" >&2; }
die()  { err "$*"; exit 1; }

while [ $# -gt 0 ]; do
  case "$1" in
    --version) VERSION="${2:?--version needs a tag}"; shift 2 ;;
    --version=*) VERSION="${1#*=}"; shift ;;
    --dir) CUSTOM_DIR="${2:?--dir needs a path}"; shift 2 ;;
    --dir=*) CUSTOM_DIR="${1#*=}"; shift ;;
    --uninstall) UNINSTALL=1; shift ;;
    --no-modify-path) MODIFY_PATH=0; shift ;;
    --dry-run) DRY_RUN=1; shift ;;
    -h|--help)
      sed -n '2,18p' "$0" | sed 's/^# \{0,1\}//'
      exit 0 ;;
    *) warn "ignoring unknown argument: $1"; shift ;;
  esac
done

# --- platform detection ------------------------------------------------------
OS="$(uname -s)"
ARCH="$(uname -m)"

is_termux=0
if [ -n "${PREFIX:-}" ] && [[ "$PREFIX" == *com.termux* ]]; then
  is_termux=1
fi

case "$ARCH" in
  aarch64|arm64) ARCH_NORM="arm64" ;;
  x86_64|amd64)  ARCH_NORM="x86_64" ;;
  armv7l|armv8l) ARCH_NORM="armv7" ;;
  *)             ARCH_NORM="$ARCH" ;;
esac

if [ "$is_termux" -eq 1 ]; then
  [ "$ARCH_NORM" = "arm64" ] || die "Termux builds are arm64 only (found $ARCH)."
  ASSET="${BIN_NAME}_Android_arm64.tar.gz"
  INSTALL_DIR="${CUSTOM_DIR:-$PREFIX/bin}"
elif [ "$OS" = "Linux" ]; then
  case "$ARCH_NORM" in
    x86_64) ASSET="${BIN_NAME}_Linux_x86_64.tar.gz" ;;
    arm64)  ASSET="${BIN_NAME}_Linux_arm64.tar.gz" ;;
    *)      die "unsupported Linux architecture: $ARCH" ;;
  esac
  INSTALL_DIR="${CUSTOM_DIR:-$HOME/.local/bin}"
else
  die "unsupported platform: $OS ($ARCH). Use 'cargo install --path pikashow-tui' instead."
fi

TARGET_BIN="$INSTALL_DIR/$BIN_NAME"

# --- uninstall ---------------------------------------------------------------
if [ "$UNINSTALL" -eq 1 ]; then
  if [ -e "$TARGET_BIN" ]; then
    log "Removing $TARGET_BIN"
    [ "$DRY_RUN" -eq 1 ] || rm -f "$TARGET_BIN"
    ok "uninstalled"
  else
    warn "no installed binary at $TARGET_BIN"
  fi
  exit 0
fi

command -v curl >/dev/null 2>&1 || die "curl is required. Install it: pkg install curl"
command -v tar  >/dev/null 2>&1 || die "tar is required.  Install it: pkg install tar"

if [ "$is_termux" -eq 1 ]; then log "Platform: ${OS} ${ARCH} (Termux)"; else log "Platform: ${OS} ${ARCH}"; fi
log "Asset:    $ASSET"

# --- resolve release ---------------------------------------------------------
if [ -z "$VERSION" ]; then
  log "Resolving latest release…"
  # Prefer the redirect from /releases/latest (no API rate limits).
  loc="$(curl -fsSI "https://github.com/$REPO/releases/latest" 2>/dev/null \
    | tr -d '\r' | awk -F': ' 'tolower($1)=="location"{print $2}' | tail -1)"
  if [ -n "$loc" ]; then
    VERSION="${loc##*/}"
  fi
  if [ -z "$VERSION" ]; then
    VERSION="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
      | grep '"tag_name":' | head -1 | sed -E 's/.*"tag_name": *"([^"]+)".*/\1/')" || true
  fi
  if [ -z "$VERSION" ]; then
    err "Could not find a published release for $REPO."
    err "Build from source instead:"
    err "  pkg install -y rust git && git clone https://github.com/$REPO.git"
    err "  cd moviesource2/pikashow-tui && cargo build"
    exit 1
  fi
fi
ok "release $VERSION"

BASE_URL="https://github.com/$REPO/releases/download/$VERSION"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

log "Downloading $ASSET"
curl -fsSL "$BASE_URL/$ASSET" -o "$TMP_DIR/$ASSET" \
  || die "download failed: $BASE_URL/$ASSET"

# --- verify checksum ---------------------------------------------------------
if curl -fsSL "$BASE_URL/SHA256SUMS" -o "$TMP_DIR/SHA256SUMS" 2>/dev/null; then
  expected="$(grep " $ASSET\$" "$TMP_DIR/SHA256SUMS" | awk '{print $1}')"
  if [ -n "$expected" ]; then
    if command -v sha256sum >/dev/null 2>&1; then
      actual="$(sha256sum "$TMP_DIR/$ASSET" | awk '{print $1}')"
    else
      actual="$(shasum -a 256 "$TMP_DIR/$ASSET" | awk '{print $1}')"
    fi
    [ "$expected" = "$actual" ] || die "checksum mismatch (expected $expected, got $actual)"
    ok "checksum verified"
  else
    warn "no checksum entry for $ASSET; skipping verification"
  fi
else
  warn "SHA256SUMS not available; skipping verification"
fi

# --- install -----------------------------------------------------------------
log "Extracting"
tar -C "$TMP_DIR" -xzf "$TMP_DIR/$ASSET"
[ -f "$TMP_DIR/$BIN_NAME" ] || die "archive did not contain $BIN_NAME"

log "Installing to $INSTALL_DIR"
if [ "$DRY_RUN" -eq 1 ]; then
  ok "dry-run: would install $TARGET_BIN"
else
  mkdir -p "$INSTALL_DIR"
  install -m 755 "$TMP_DIR/$BIN_NAME" "$TARGET_BIN" 2>/dev/null \
    || { cp "$TMP_DIR/$BIN_NAME" "$TARGET_BIN" && chmod 755 "$TARGET_BIN"; }
  ok "installed $TARGET_BIN"
fi

# --- PATH hint ---------------------------------------------------------------
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *)
    if [ "$MODIFY_PATH" -eq 1 ] && [ "$DRY_RUN" -eq 0 ]; then
      profile=""
      if [ "$is_termux" -eq 1 ]; then
        profile="$HOME/.bashrc"
      elif [ -f "$HOME/.zshrc" ]; then
        profile="$HOME/.zshrc"
      elif [ -f "$HOME/.bashrc" ]; then
        profile="$HOME/.bashrc"
      fi
      if [ -n "$profile" ]; then
        printf '\n# added by pikashow-tui installer\nexport PATH="%s:$PATH"\n' "$INSTALL_DIR" >> "$profile"
        ok "added $INSTALL_DIR to PATH in $profile (restart the shell or run: source $profile)"
      fi
    else
      warn "$INSTALL_DIR is not on your PATH. Add it:"
      warn "  export PATH=\"$INSTALL_DIR:\$PATH\""
    fi
    ;;
esac

printf '\n'
ok "Done. Run:"
printf '  %s%s%s --demo\n' "$C_DIM" "$BIN_NAME" "$C_RESET"
printf '  %s%s%s --player mpv\n' "$C_DIM" "$BIN_NAME" "$C_RESET"
