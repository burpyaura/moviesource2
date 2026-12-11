# Command reference

All commands, grouped by area. Run web-app commands from the repo root and TUI
commands from `pikashow-tui/` unless noted.

## 1. Setup

```bash
# Web app dependencies
bun install

# Rust toolchain (once)
curl https://sh.rustup.rs -sSf | sh -s -- -y --profile minimal
source "$HOME/.cargo/env"

# External player for the TUI
sudo apt install mpv ffmpeg
```

## 1b. Termux / Android

### Install prebuilt (recommended, no build)

```bash
pkg install -y curl tar mpv
curl -fsSL https://raw.githubusercontent.com/burpyaura/moviesource2/master/install.sh | bash
pikashow-tui --demo
```

Installer flags (pass after `bash -s --`):

```bash
curl -fsSL .../install.sh | bash -s -- --version v0.1.0
curl -fsSL .../install.sh | bash -s -- --dir "$HOME/bin"
curl -fsSL .../install.sh | bash -s -- --uninstall
curl -fsSL .../install.sh | bash -s -- --dry-run
```

What it does: detects Termux/Linux + arch, resolves the latest release, downloads
`pikashow-tui_Android_arm64.tar.gz`, verifies `SHA256SUMS`, installs to
`$PREFIX/bin`, and adds it to `PATH`.

### Build from source

```bash
pkg update -y
pkg install -y rust git mpv openssl
git clone https://github.com/burpyaura/moviesource2.git
cd moviesource2
bash scripts/setup-termux.sh
```

Or manually:

```bash
cd moviesource2/pikashow-tui
cargo build                       # debug build (recommended on a phone)
./target/debug/pikashow-tui --demo
```

### Troubleshooting

`cd: pikashow-tui: No such file or directory` / `could not find Cargo.toml` —
you are not inside the cloned repo. The folder is `moviesource2/pikashow-tui`.

`error: crate 'std' required to be available in rlib format` (and the same for
`core`, `alloc`, `libc`, …) — broken/mismatched Rust toolchain, usually a
leftover rustup `~/.cargo` shadowing Termux's `pkg` rust. Diagnose then fix:

```bash
bash scripts/doctor-termux.sh

rm -rf ~/.cargo ~/.rustup
pkg reinstall rust && hash -r
cd ~/moviesource2/pikashow-tui && cargo clean && cargo build
```

Other notes:

- Use `cargo build` (debug) on Termux; `--release` enables LTO and is slow /
  memory-heavy on a phone.
- Playback: `pkg install mpv`, then the TUI launches `mpv` with the stream URL.
- If `rustls`/`ring` fails to compile, install `pkg install openssl` and switch
  the `reqwest` feature in `pikashow-tui/Cargo.toml` from `rustls-tls` to
  `native-tls`.

### Releases

Tagging `v*` (e.g. `git tag v0.1.0 && git push origin v0.1.0`) runs
`.github/workflows/release.yml`, which builds Android arm64 + Linux x86_64/arm64
binaries plus the Android APK, generates `SHA256SUMS` and publishes a GitHub
Release. The installer consumes the binary assets; the APK is attached as
`pikashow-android.apk`.

## 1c. Android APK

The native app lives in `android/` (Java, minSdk 21, targetSdk 34, Media3
ExoPlayer). It bundles the demo catalog and needs no Termux.

### Download / CI build

```bash
# Latest release (sideload)
# https://github.com/burpyaura/moviesource2/releases/latest -> pikashow-android.apk

# Trigger a CI APK build (also runs on pushes touching android/)
gh workflow run android.yml
gh run list --workflow=android.yml
gh run download <run-id> -n pikashow-android-apk
```

Artifacts are also downloadable from the Actions UI. Tagged `v*` pushes attach
the APK to the release.

### Build locally

```bash
export ANDROID_HOME="$HOME/android-sdk"   # SDK 34 + build-tools 34
cd android
./gradlew --no-daemon assembleRelease
# -> app/build/outputs/apk/release/app-release.apk
```

### Signing

`app/build.gradle` signs the release with a keystore when
`ANDROID_KEYSTORE_FILE` is set, otherwise it falls back to the debug key.
For stable CI signing add the secrets below; the workflows decode the keystore
to `$RUNNER_TEMP/pikashow.jks`:

```bash
keytool -genkeypair -v -keystore pikashow.jks -alias pikashow \
  -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 pikashow.jks   # -> ANDROID_KEYSTORE_BASE64
```

Secrets: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`,
`ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`.

### Install the APK

```bash
adb install -r app/build/outputs/apk/release/app-release.apk
```

On a phone: allow "Install unknown apps" for the file manager, then open the
`.apk`. If an update is rejected, uninstall the old build (the signing key
changed).

## 2. Web app (Next.js)

```bash
bun run dev --port 4000   # dev server on port 4000
bun run build             # production build (explicit request only)
bun run start             # serve the production build
bun run typecheck         # tsc --noEmit (standard verification)
```

Useful direct invocations:

```bash
bun x next dev --port 4000
bun x next build
bun x tsc --noEmit
```

> Lint: `bun x eslint .` is wired via `eslint.config.mjs`, but the current
> ESLint 10 + `@eslint/eslintrc` combination errors out ("property 'react'
> closes the circle"). Use `bun run typecheck` as the reliable check until the
> ESLint config is migrated to flat config.

## 3. Terminal UI (`pikashow-tui`)

```bash
cd pikashow-tui

cargo build                       # debug build
cargo build --release             # optimized build
cargo run -- --demo               # demo mode (bundled clips)
cargo run -- --config ./my.toml   # custom config
cargo check                       # fast compile check
cargo fmt                         # format
cargo clippy                      # lints
```

Binary flags:

```bash
./target/release/pikashow-tui --help
./target/release/pikashow-tui --version
./target/release/pikashow-tui --demo
./target/release/pikashow-tui --player mpv
./target/release/pikashow-tui --config /path/to/config.toml
./target/release/pikashow-tui --init-config   # writes ~/.config/pikashow-tui/config.toml
```

TUI keyboard shortcuts:

| Key         | Action                    |
| ----------- | ------------------------- |
| `/`         | search                    |
| `j` / `↓`   | move down                 |
| `k` / `↑`   | move up                   |
| `g` / `G`   | jump to top / bottom      |
| `Enter`     | open details              |
| `p`         | play with external player |
| `r`         | refresh                   |
| `?`         | help                      |
| `Esc`       | back                      |
| `q`         | quit                      |

## 4. Git

```bash
git status
git diff
git log --oneline -10
git add <paths>
git commit -m "message"
git push origin master
```

- Default branch: `master`
- Remote: `origin` (GitHub: `burpyaura/moviesource2`)
- Never commit `.env`, `node_modules/`, `pikashow-tui/target/`, or build output.

## 5. Diagnostics

```bash
# Check what is listening on the dev port
ss -ltnp | grep 4000

# Verify the APK tooling (if inspecting builds)
apksigner verify -v --print-certs app.apk
jadx --version
```

## 6. Environment

```bash
# .env (repo root, git-ignored)
# Add your environment variables here

# TUI config
pikashow-tui --init-config
cat ~/.config/pikashow-tui/config.toml
```
