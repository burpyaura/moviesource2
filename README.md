# Moviesource2

A two-part project for a self-hosted AI-video library:

1. **Web app** — a [Next.js 16](https://nextjs.org) (App Router) + React 19
   frontend, styled with Tailwind CSS v4 and [shadcn/ui](https://ui.shadcn.com)
   (Radix) components. Runs on port **4000**.
2. **`pikashow-tui`** — a Rust terminal UI (ratatui) to browse, search and
   stream the video catalog from the command line, handing playback to an
   external player such as `mpv`.

```
.
├── src/                     # Next.js web app
│   ├── app/                 # App Router: layout.tsx, page.tsx, globals.css
│   ├── components/ui/       # shadcn/Radix UI primitives (~60 components)
│   ├── hooks/               # React hooks (use-mobile)
│   └── lib/utils.ts         # `cn()` class-merge helper
├── public/                  # Static assets
├── pikashow-tui/            # Rust terminal client (own crate + README)
│   ├── src/{main,app,ui,api,config}.rs
│   ├── config.example.toml
│   └── README.md
├── AGENTS.md                # Agent/environment rules for this repo
├── next.config.ts           # Next config (react compiler, allowed origins)
├── proxy.ts                 # Request proxy/middleware stub
├── tailwind.config.ts       # Tailwind v4 config
├── components.json          # shadcn config
├── package.json             # Web app scripts & deps
└── bun.lock                 # Bun lockfile
```

## Project status

- **Web app**: scaffolding is complete (Next.js 16, Tailwind v4, full shadcn/ui
  component set). `src/app/page.tsx` is still the default starter page — the
  catalog UI is not built yet.
- **`pikashow-tui`**: implemented and working (browse, search, details,
  external-player streaming), running in demo mode until real API endpoints are
  configured.

## Prerequisites

| Tool   | Version        | Used for                          |
| ------ | -------------- | --------------------------------- |
| Bun    | 1.x            | Web app install / scripts         |
| Node   | 20+            | Running Next.js                   |
| Rust   | stable (1.70+) | Building `pikashow-tui`           |
| mpv    | latest         | Playing streams from the TUI      |

## Quick start — web app

```bash
bun install
bun run dev --port 4000
```

Open the preview (the dev server binds port **4000**). Do not start the server
if it is already running in the sandbox.

## Quick start — terminal UI

```bash
cd pikashow-tui
cargo build --release
./target/release/pikashow-tui --demo     # bundled sample clips, no network
```

See [`pikashow-tui/README.md`](pikashow-tui/README.md) for keys and config.

## Run on Termux (Android)

No build required — the installer downloads a prebuilt `arm64` binary from the
latest GitHub release, verifies its SHA-256 checksum and installs it:

```bash
pkg install -y curl tar mpv
curl -fsSL https://raw.githubusercontent.com/burpyaura/moviesource2/master/install.sh | bash
pikashow-tui --demo
```

Installer options: `--version <tag>`, `--dir <path>`, `--uninstall`,
`--no-modify-path`, `--dry-run`.

### Build from source (optional)

```bash
pkg install -y rust git mpv
git clone https://github.com/burpyaura/moviesource2.git
cd moviesource2
bash scripts/setup-termux.sh
```

> **`cd: pikashow-tui: No such file or directory`?** That folder only exists
> inside the cloned repo (`moviesource2/pikashow-tui`), not in your home dir.

> **Build error `crate 'std' required to be available in rlib format`?** That
> is a broken/mismatched Rust toolchain (usually a leftover `~/.cargo` rustup
> install shadowing Termux's `pkg` rust), not a code problem. Run
> `bash scripts/doctor-termux.sh` to confirm, then:
>
> ```bash
> rm -rf ~/.cargo ~/.rustup
> pkg reinstall rust && hash -r
> cd ~/moviesource2/pikashow-tui && cargo clean && cargo build
> ```

On a phone prefer the **debug** build (`cargo build`). `--release` with LTO is
slow and memory-heavy on Termux.

## Android app (APK)

The repo also ships a native Android app (Java + Media3/ExoPlayer) with the same
browse / search / play experience and the bundled demo catalog. It does **not**
need Termux.

**Download (no build):**

1. Open the [latest release](https://github.com/burpyaura/moviesource2/releases/latest).
2. Download `pikashow-android.apk`.
3. Allow "Install unknown apps" for your browser/file manager and install.

**Build with GitHub Actions:** the `android` workflow uploads
`pikashow-android-apk` on every push that touches `android/` (or run it manually
from **Actions → android → Run workflow**). Tagged `v*` releases attach
`pikashow-android.apk` automatically.

Add these repository secrets to sign with a stable key (otherwise the APK is
signed with the debug key and updates need a reinstall):

| Secret | Value |
| --- | --- |
| `ANDROID_KEYSTORE_BASE64` | `base64 -w0 pikashow.jks` |
| `ANDROID_KEYSTORE_PASSWORD` | keystore password |
| `ANDROID_KEY_ALIAS` | key alias |
| `ANDROID_KEY_PASSWORD` | key password |

**Build locally:**

```bash
cd android
# Android SDK 34 + JDK 17 required; set ANDROID_HOME first
./gradlew assembleRelease
# -> app/build/outputs/apk/release/app-release.apk
```

The catalog lives in `android/app/src/main/assets/catalog.json` — edit it to
change the demo videos.

## Commands

### Web app (run from repo root)

| Command             | Description                                    |
| ------------------- | ---------------------------------------------- |
| `bun install`       | Install dependencies                           |
| `bun run dev`       | Start Next.js dev server (use `--port 4000`)   |
| `bun run build`     | Production build                               |
| `bun run start`     | Serve the production build                     |
| `bun run typecheck` | Type-check with `tsc --noEmit` (memory-capped) |

> The build command is only run on explicit request. `typecheck` is the
> standard post-change verification. ESLint is configured but its current
> ESLint 10 + `@eslint/eslintrc` setup errors out, so `typecheck` is the
> reliable check.

### Terminal UI (`pikashow-tui/`)

| Command                                | Description                            |
| -------------------------------------- | -------------------------------------- |
| `cargo build`                          | Debug build                            |
| `cargo build --release`                | Optimized build                        |
| `cargo run -- --demo`                  | Run in demo mode                       |
| `cargo run -- --config <path>`         | Run with a specific config file        |
| `./target/release/pikashow-tui --init-config` | Write an example config        |
| `./target/release/pikashow-tui --player mpv`  | Override the external player   |

See [`docs/COMMANDS.md`](docs/COMMANDS.md) for the full command reference.

## Environment variables

Create `.env` in the repo root (already git-ignored). Keys used by the app go
here; never commit secrets.

```dotenv
# Add your environment variables here
```

The TUI keeps its own settings in `~/.config/pikashow-tui/config.toml` (run
`pikashow-tui --init-config`), not in `.env`.

## Configuration highlights

- **Next.js** (`next.config.ts`): React Compiler on, images unoptimized in dev,
  remote images allowed from any host, dev origins allow-listed for the Ideavo
  preview iframe. `typescript.ignoreBuildErrors` and `eslint.ignoreDuringBuilds`
  are enabled — run `bun run typecheck` / lint separately.
- **Path aliases**: `@/*` → `src/*` (see `tsconfig.json`).
- **TUI** (`pikashow-tui/config.example.toml`): API base URL, endpoints,
  HMAC secrets, player command and UI accent.

## Git & workflow

- Default branch: `master`; remote: `origin`.
- Check status before committing: `git status`, `git diff`.
- Keep commits focused; do not commit `.env`, `node_modules`, `target/`, or
  build output (already ignored).
- The web app and the TUI are independent: web changes use `bun`, TUI changes
  use `cargo`.

## Troubleshooting

| Symptom                              | Fix                                                        |
| ------------------------------------ | ---------------------------------------------------------- |
| Preview blank in iframe              | Open in a new tab; check `allowedDevOrigins` in `next.config.ts` |
| Dev server stopped                   | Ask the user to restart it (do not auto-restart)           |
| `cargo` not found                    | `curl https://sh.rustup.rs -sSf \| sh` then `source ~/.cargo/env` |
| TUI shows no videos                  | It runs in demo mode by default; set `demo = false` and endpoints in config |
| Player does not open                 | Install `mpv` (`sudo apt install mpv`) or pass `--player`  |
