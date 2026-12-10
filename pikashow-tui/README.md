# pikashow-tui

A fast terminal UI (Rust + ratatui) to browse and stream your AI video
library, in the spirit of `moviebox-tui`. It lists your catalog, lets you
search, shows details, and hands the stream URL to an external player such as
`mpv`.

```
┌ PIKASHOW TUI ─────────────────────────────── / search ┐
│ ▸ Big Buck Bunny        2008 · 9m 56s                 │
│   Sintel                2010 · 14m 48s                │
│   Elephants Dream       2006 · 10m 53s                │
│   ...                                                  │
└────────────────────────────────────────────────────────┘
 6 videos   / search  j/k move  Enter details  p play  q quit
```

## Build

```bash
cargo build --release
./target/release/pikashow-tui --demo
```

Requires an external player for playback (`mpv` recommended):

```bash
sudo apt install mpv
```

## Termux (Android)

Install the prebuilt binary (no Rust, no build):

```bash
pkg install -y curl tar mpv
curl -fsSL https://raw.githubusercontent.com/burpyaura/moviesource2/master/install.sh | bash
pikashow-tui --demo
```

Build from source instead:

```bash
pkg install -y rust git mpv
git clone https://github.com/burpyaura/moviesource2.git
cd moviesource2/pikashow-tui
cargo build                    # debug build: fast and light on a phone
./target/debug/pikashow-tui --demo
```

If `cargo build` fails with `crate 'std' required to be available in rlib
format`, the toolchain is broken — see `scripts/doctor-termux.sh` in the repo
and the fix in the root README.

## Keys

| Key            | Action                    |
| -------------- | ------------------------- |
| `/`            | search                    |
| `j` / `k`      | move selection            |
| `g` / `G`      | top / bottom              |
| `Enter`        | open details              |
| `p`            | play with external player |
| `r`            | refresh                   |
| `?`            | help                      |
| `Esc`          | back                      |
| `q`            | quit                      |

## Configuration

Generate an example config:

```bash
pikashow-tui --init-config
# writes ~/.config/pikashow-tui/config.toml (or pass --config PATH)
```

```toml
[api]
base_url = "https://manoda.co/"
demo = true            # true = bundled sample clips, no network
timeout_secs = 20
secret = "picashow-api-secret-2025"
secret_alt = "picashow-api-secret-key"

[api.endpoints]
list = "/api/videos"
search = "/api/videos/search?q={query}"
detail = "/api/videos/{id}"
stream = "/api/videos/{id}/stream"

[player]
command = "mpv"
args = ["--force-window=yes"]

[ui]
accent = "cyan"
```

Set `demo = false` and point the endpoints at your backend to use the live
catalog. Responses can be a bare array or wrapped in `data` / `videos` /
`results`; each item may use `id`/`video_id`, `title`/`name`,
`description`/`desc`, `duration`, `year`, `thumbnail`, and
`stream_url`/`url`/`stream`.

## About the API

The base URL (`https://manoda.co/`) and the two HMAC-SHA256 secrets were
recovered from `libpika.so` inside the app. The request signer in
`src/api.rs` sends `X-Timestamp` and `X-Signature` over
`METHOD\nPATH\nTIMESTAMP`. If your backend expects a different canonical
string, adjust `ApiClient::sign`.

The exact endpoint paths live inside the app's encrypted `classes0.jar`
(SecShell packer), so they are not statically recoverable — set them in the
config file. Everything else works out of the box in demo mode.
