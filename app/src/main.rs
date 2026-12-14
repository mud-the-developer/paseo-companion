//! paseo-companion: a character on your desktop that shows what your Paseo agents do, and lets you answer their
//! permission requests without opening Paseo. One small per-pixel-alpha window, a WebSocket to the Paseo daemon, and
//! nothing else running: a few MB of memory, no CPU while nothing changes.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod characters;
mod companion;
#[cfg(windows)]
mod menu;
#[cfg(windows)]
mod paseo;

#[cfg(not(windows))]
fn main() {
    eprintln!("paseo-companion runs on Windows for now.");
    std::process::exit(1);
}

#[cfg(windows)]
fn main() {
    use companion_core::i18n;
    use windows_sys::Win32::UI::{
        HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext},
        WindowsAndMessaging::{DispatchMessageW, GetMessageW, MSG, TranslateMessage},
    };

    if !single_instance() {
        return; // one character is enough
    }
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let config = load_config();
    let lang = i18n::pick(std::env::var("PASEO_COMPANION_LANGUAGE").ok().as_deref(), &config.language, &locale());
    if !companion::start(&config, lang) {
        return;
    }
    let mut m: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

/// The settings in `config.toml`; on first run a commented one is written, so there is a file to edit.
#[cfg(windows)]
fn load_config() -> companion_core::config::Config {
    use companion_core::config::Config;
    let Some(dir) = config_dir() else { return Config::default() };
    let file = dir.join("config.toml");
    match std::fs::read_to_string(&file) {
        Ok(text) => Config::parse(&text).unwrap_or_default(),
        Err(_) => {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&file, DEFAULT_CONFIG);
            Config::default()
        }
    }
}

#[cfg(windows)]
const DEFAULT_CONFIG: &str = r#"# paseo-companion settings. Restart the companion after a change (right click > Quit, then start it again).

# The Paseo daemon's WebSocket. A daemon on this PC listens on ws://127.0.0.1:6767/ws;
# one on another machine (behind TLS, for example over Tailscale) is wss://<host>/ws.
# The daemon password, if it has one, is asked for once and kept in Windows Credential Manager.
url = "ws://127.0.0.1:6767/ws"

# "auto" (follow Windows), "en" or "ko".
language = "auto"

# The character's size in pixels at 100 % display scale (32-400).
# size = 128

# Draw everything bigger or smaller than the display scale (1.25 = 125 %).
# scale = 1.0
"#;

/// `s` as a NUL-terminated UTF-16 string.
#[cfg(windows)]
pub(crate) fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// The system's language tag ("ko-KR").
#[cfg(windows)]
pub(crate) fn locale() -> String {
    let mut buf = [0u16; 85];
    let n = unsafe { windows_sys::Win32::Globalization::GetUserDefaultLocaleName(buf.as_mut_ptr(), 85) };
    String::from_utf16_lossy(&buf[..(n.max(1) - 1) as usize])
}

/// False when another paseo-companion runs in this session.
#[cfg(windows)]
fn single_instance() -> bool {
    use windows_sys::Win32::{Foundation::GetLastError, System::Threading::CreateMutexW};
    let name = wide("Local\\paseo-companion");
    let h = unsafe { CreateMutexW(std::ptr::null(), 1, name.as_ptr()) };
    !h.is_null() && unsafe { GetLastError() } != 183 // ERROR_ALREADY_EXISTS; the handle lives as long as the process
}

/// `%APPDATA%\paseo-companion`: the config, the character's spot and the art folder.
#[cfg(windows)]
pub(crate) fn config_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA").map(|a| std::path::PathBuf::from(a).join("paseo-companion"))
}

/// The config's `scale`, kept sane.
#[cfg(windows)]
pub(crate) fn ui_factor(fixed: Option<f32>) -> f32 {
    fixed.unwrap_or(1.0).clamp(0.5, 3.0)
}

#[cfg(windows)]
pub(crate) fn named<F: FnOnce() + Send + 'static>(name: &str, f: F) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new().name(name.into()).spawn(f).expect("a thread")
}
