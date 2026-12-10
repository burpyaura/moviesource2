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

Getting `cd: pikashow-tui: No such file or directory` or `could not find
Cargo.toml`? You are not inside the cloned repo. Clone it and enter the folder
first:

```bash
pkg update -y
pkg install -y rust git mpv

git clone https://github.com/burpyaura/moviesource2.git
cd moviesource2/pikashow-tui

cargo build            # debug build (recommended on a phone)
./target/debug/pikashow-tui --demo
```

One-shot helper (installs packages, builds, prints the run command):

```bash
cd moviesource2
bash scripts/setup-termux.sh
```

Notes:

- Use `cargo build` (debug) on Termux. `--release` enables LTO and is slow /
  memory-heavy on a phone.
- Playback: `pkg install mpv`, then the TUI launches `mpv` with the stream URL.
- If `rustls`/`ring` fails to compile, install `pkg install openssl` and switch
  the `reqwest` feature in `pikashow-tui/Cargo.toml` from `rustls-tls` to
  `native-tls`.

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
