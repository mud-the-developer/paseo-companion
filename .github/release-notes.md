A desktop character for [Paseo](https://paseo.sh) on Windows. It shows what your coding agents are doing, and lets you answer their permission requests from a speech bubble.

**Install:** extract `paseo-companion-windows-x64.zip` and run `paseo-companion.exe`. Keep `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt` and `RUST-COPYRIGHT.html` with the executable when redistributing it.
It connects to a Paseo daemon on this PC (`ws://127.0.0.1:6767/ws`) unless you set `url` in `%APPDATA%\paseo-companion\config.toml`.
Right-click the character to switch **Character**, open the settings folder, start with Windows, or quit.
New in 0.2.0: keep several characters in `%APPDATA%\paseo-companion\characters\` and switch between them from the right-click menu.

The exe is not code-signed, so SmartScreen may warn the first time. Check it against `SHA256SUMS.txt`, or build it from source with `cargo build --release`.

See the [README](https://github.com/mud-the-developer/paseo-companion#readme) for configuration and custom characters.
