# paseo-companion

A Windows desktop character for Paseo (paseo.sh). It shows what the daemon's agents are doing and answers their permission requests. See README.md.

## Layout

- `crates/core`: pure logic with no I/O and `unsafe_code = "forbid"`. Covers Paseo's WebSocket messages (`paseo.rs`), the mood, the bubble and the dashboard buckets (`companion.rs`), `config.rs` and `i18n.rs`. Everything is unit-tested.
- `crates/draw`: tiny-skia and ab_glyph rendering. Covers the character (PNG frames, or a drawn stand-in when there is no art), the speech bubble and the dashboard.
- `app`: the Win32 app.
  - `companion.rs`: layered windows, drag, clicks and the dashboard.
  - `paseo.rs`: the WebSocket thread, TLS via native-tls/schannel, and the CredUI password prompt. The password is stored in Credential Manager under `paseo-companion/paseo`.
  - `menu.rs`: the right-click menu.
  - `main.rs`: config loading and the message loop.

## Checks

```powershell
cargo fmt --all --check
cargo clippy --release --all-targets -- -D warnings
cargo test --release
cargo run --release --example preview -- preview.png   # renders every state and the dashboard offline
```

CI (`.github/workflows/ci.yml`) runs the same checks on windows-latest.

## Releasing

1. Bump `version` in the root `Cargo.toml`.
2. Commit and push.
3. Push a `vX.Y.Z` tag. `.github/workflows/release.yml` builds the exe on GitHub and publishes it with `SHA256SUMS.txt`.

Do not upload a locally built exe: it embeds local file paths in its panic messages.

## Rules

- Keep it light: a few MB of RAM and no CPU while idle. Frames are drawn only when something changes.
- Never commit a personal daemon URL, password, or character art. Real people or other works' characters can only live in a user's `%APPDATA%\paseo-companion\companion`.
- Sample data in tests, previews and docs uses made-up project names.
