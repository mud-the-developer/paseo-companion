# paseo-companion

A small character that lives on your Windows desktop and shows what your [Paseo](https://paseo.sh) coding agents are doing.
When an agent asks for permission, the character raises its hand and you can **Allow** or **Deny** right there, without opening Paseo.

![The companion in each state](docs/preview.png)

- **Always in view:** it floats over your other windows, and you can drag it anywhere.
- **One mood for all your agents:** idle, working, asking, done, failed or offline. The most urgent one wins.
- **Answer permission requests** from the speech bubble. When several agents are waiting, step through them with 1/2, 2/2, …
- **Session dashboard:** click the character to see every session grouped by what needs you: needs approval, failed, working, recent.
- **Your own character:** drop in PNG frames per state ([art guide](docs/companion-art.md), in Korean). Without art, a drawn blob stands in.
- **Light:** native Rust and Win32. About 3 MB of private memory, and no CPU while nothing changes.
- **English and Korean** labels, picked from your Windows language.

<img src="docs/preview-dashboard.png" width="360" alt="The session dashboard">

## How it differs from Paseo's in-app pet plugins

Paseo plugins such as pets or agent offices live inside the Paseo window, in its sidebar or a panel.
paseo-companion is a separate desktop app, so it stays visible while Paseo is closed or behind other windows.
It talks to the Paseo daemon over the same WebSocket the Paseo app uses.

## Install

1. Download `paseo-companion.exe` and the three license files listed below from the [latest release](https://github.com/mud-the-developer/paseo-companion/releases/latest). If a `paseo-companion-windows-x64.zip` bundle is available, you can extract it instead.
   Put the files together in a folder such as `%LOCALAPPDATA%\Programs\paseo-companion\`.
2. Run it. The character appears near the bottom-right of your screen.
   On first run it writes `%APPDATA%\paseo-companion\config.toml`.
3. If your Paseo daemon is not on this PC, set its address in `config.toml` (see below) and restart the companion.
4. If the daemon has a password, click the character when it asks. Windows' credential dialog opens.
   The password is stored in Windows Credential Manager (`paseo-companion/paseo`), never in a file.

Right-click the character for a menu: **Character** (switch between your characters), **Open settings folder**, **Start with Windows**, **Quit**.

Windows SmartScreen may warn about an unsigned app the first time. Choose *More info → Run anyway*, or build it yourself (below).

## Configure

`%APPDATA%\paseo-companion\config.toml`. Every key is optional.

```toml
# The Paseo daemon's WebSocket, as the Paseo app connects to it.
# A daemon on this PC listens on ws://127.0.0.1:6767/ws.
# One on another machine behind TLS (for example over Tailscale) is wss://<host>/ws.
url = "ws://127.0.0.1:6767/ws"

# "auto" (follow Windows), "en" or "ko".
language = "auto"

# The character's size in pixels at 100 % display scale (32-400).
size = 128

# Draw everything bigger or smaller than the display scale (1.25 = 125 %).
scale = 1.0
```

The `PASEO_COMPANION_LANGUAGE` environment variable overrides `language`.

## Custom character

Put PNG frames in `%APPDATA%\paseo-companion\companion\<state>\000.png, 001.png, …`.
The states are `idle`, `working`, `ask`, `done`, `error`, and optionally `offline`, `drag` and `poke`.
An optional `companion.toml` there sets the size and the frame rate per state.
See [docs/companion-art.md](docs/companion-art.md) for sizes, baselines and tips.

To keep several characters, put each in its own folder under `%APPDATA%\paseo-companion\characters\`
(for example `characters\bunny\idle\000.png` and `characters\bunny\companion.toml`).
Right-click the character and pick one under **Character**; it changes at once and is remembered in `character.txt`.
**Default** uses the `companion` folder. The config's `size`, when set, wins over each character's own size.

## Build

You need Rust 1.85 or later (edition 2024) and Windows.

```powershell
cargo build --release
.\target\release\paseo-companion.exe
```

```powershell
cargo test
```

Render every state and the dashboard to PNG files without a desktop:

```powershell
cargo run --release --example preview -- preview.png
```

### Layout

| Path | What |
|---|---|
| `crates/core` | Pure logic, no I/O: Paseo's WebSocket messages, the companion's mood and dashboard buckets, config. |
| `crates/draw` | Software renderer (tiny-skia and ab_glyph): the character, its speech bubble, the dashboard. |
| `app` | The Windows app: layered windows, the Paseo connection (TLS through Windows' own schannel), the credential dialog, the menu. |

## Compatibility

Tested with Paseo 0.19 (WebSocket protocol version 1). Windows 10 and 11.

## License

The application is [MIT licensed](LICENSE). This is an independent project, not made by or affiliated with the Paseo team.

Keep `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt` and `RUST-COPYRIGHT.html` with the executable when redistributing it. To collect those files in `dist/` for a local Windows x64 build, use the same Rust toolchain, install its documentation with `rustup component add rust-docs`, then run `python scripts/collect_notices.py` with Python 3.
