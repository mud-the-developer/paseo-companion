A desktop character for [Paseo](https://paseo.sh) on Windows. It shows what your coding agents are doing, and lets you answer their permission requests from a speech bubble.

**Install:** download `paseo-companion.exe`, put it anywhere, and run it.
It connects to a Paseo daemon on this PC (`ws://127.0.0.1:6767/ws`) unless you set `url` in `%APPDATA%\paseo-companion\config.toml`.
Right-click the character for **Open settings folder**, **Start with Windows** and **Quit**.

The exe is not code-signed, so SmartScreen may warn the first time. Check it against `SHA256SUMS.txt`, or build it from source with `cargo build --release`.

See the [README](https://github.com/mud-the-developer/paseo-companion#readme) for configuration and custom characters.
