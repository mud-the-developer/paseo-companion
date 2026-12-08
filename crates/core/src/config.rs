//! `config.toml` in `%APPDATA%\paseo-companion`. Every key is optional; a missing or broken file means the defaults.

use serde::Deserialize;

/// Where Paseo's daemon listens when nothing else is set: its own default, on this machine.
pub const DEFAULT_URL: &str = "ws://127.0.0.1:6767/ws";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Config {
    /// "auto", "ko" or "en".
    pub language: String,
    /// The Paseo daemon's WebSocket, as the Paseo app connects to it: `ws://127.0.0.1:6767/ws` for a daemon on this
    /// machine, `wss://<host>/ws` for one behind TLS. The password is not here: the companion asks for it once and
    /// keeps it in the system's credential store.
    pub url: String,
    /// The character's size in pixels at 100 % (the art's `companion.toml` may set it too; this wins when set).
    pub size: Option<f32>,
    /// How much bigger than the display's scale everything is drawn (1.25 = 125 %); unset: 100 %.
    pub scale: Option<f32>,
}

impl Default for Config {
    fn default() -> Self {
        Self { language: "auto".into(), url: DEFAULT_URL.into(), size: None, scale: None }
    }
}

impl Config {
    /// The config in `text`; an error when it does not parse (the caller keeps the defaults and may say why).
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(no_bom(text)).map_err(|e| e.to_string())
    }
}

/// `text` without the byte-order mark some Windows editors put at the start of a UTF-8 file (TOML refuses it).
fn no_bom(text: &str) -> &str {
    text.strip_prefix('\u{feff}').unwrap_or(text)
}

/// The art folder's `companion.toml`: the character's size and, per state, how its frames play.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Art {
    pub size: f32,
    pub idle: Anim,
    pub working: Anim,
    pub ask: Anim,
    pub done: Anim,
    pub error: Anim,
    pub offline: Anim,
    pub drag: Anim,
    pub poke: Anim,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default)]
pub struct Anim {
    pub fps: f32,
    #[serde(rename = "loop")]
    pub looped: bool,
    /// How long a state that plays once stays (done, error, poke), in ms.
    pub hold_ms: u64,
}

impl Default for Anim {
    fn default() -> Self {
        Self { fps: 6.0, looped: true, hold_ms: 0 }
    }
}

impl Default for Art {
    fn default() -> Self {
        let once = |fps, hold_ms| Anim { fps, looped: false, hold_ms };
        Self {
            size: 128.0,
            idle: Anim::default(),
            working: Anim { fps: 8.0, ..Anim::default() },
            ask: Anim::default(),
            done: once(12.0, 3000),
            error: once(10.0, 4000),
            offline: Anim { fps: 2.0, ..Anim::default() },
            drag: Anim::default(),
            poke: once(12.0, 900),
        }
    }
}

impl Art {
    /// The art's settings in `text`; the defaults when it does not parse.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        toml::from_str(no_bom(text)).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_means_defaults() {
        assert_eq!(Config::parse("").unwrap(), Config::default());
        assert_eq!(Config::default().url, DEFAULT_URL);
    }

    #[test]
    fn partial_files_keep_the_other_defaults() {
        let c = Config::parse(
            "language = \"ko\"
url = \"wss://h/ws\"
",
        )
        .unwrap();
        assert_eq!(c.language, "ko");
        assert_eq!(c.url, "wss://h/ws");
        assert_eq!(c.size, None);
    }

    #[test]
    fn art_settings_fall_back_to_their_defaults() {
        let a = Art::parse(
            "size = 96
[done]
fps = 20
",
        );
        assert_eq!(a.size, 96.0);
        assert_eq!(a.done.fps, 20.0);
        assert!(a.idle.looped);
        assert_eq!(Art::parse("broken =").size, 128.0);
    }

    #[test]
    fn a_byte_order_mark_is_ignored() {
        let c = Config::parse("\u{feff}url = \"wss://h/ws\"\n").unwrap();
        assert_eq!(c.url, "wss://h/ws");
        assert_eq!(Art::parse("\u{feff}size = 96\n").size, 96.0);
    }

    #[test]
    fn broken_files_are_an_error() {
        assert!(Config::parse("language = ").is_err());
    }
}
