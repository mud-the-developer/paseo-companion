//! The character's right-click menu: open the settings folder, start with Windows, quit.

use companion_core::i18n::Lang;
use windows_sys::Win32::{
    Foundation::{HWND, POINT},
    System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW},
    UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, MF_CHECKED, MF_SEPARATOR, MF_STRING, PostMessageW, PostQuitMessage, SetForegroundWindow,
        TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
    },
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "paseo-companion";

const SETTINGS: usize = 1;
const AUTOSTART: usize = 2;
const QUIT: usize = 3;

/// Shows the menu at the cursor and does what was picked.
pub fn show(hwnd: HWND, lang: Lang) {
    let ko = lang == Lang::Ko;
    let label = |en: &str, k: &str| crate::wide(if ko { k } else { en });
    unsafe {
        let m = CreatePopupMenu();
        if m.is_null() {
            return;
        }
        AppendMenuW(m, MF_STRING, SETTINGS, label("Open settings folder", "설정 폴더 열기").as_ptr());
        let on = autostart();
        AppendMenuW(m, MF_STRING | if on { MF_CHECKED } else { 0 }, AUTOSTART, label("Start with Windows", "Windows 시작 시 실행").as_ptr());
        AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
        AppendMenuW(m, MF_STRING, QUIT, label("Quit", "종료").as_ptr());
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        // the menu closes on a click elsewhere only if its owner is in front
        SetForegroundWindow(hwnd);
        let picked = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_BOTTOMALIGN, p.x, p.y, 0, hwnd, std::ptr::null()) as usize;
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(m);
        match picked {
            SETTINGS => {
                if let Some(dir) = crate::config_dir() {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
                }
            }
            AUTOSTART => set_autostart(!on),
            QUIT => PostQuitMessage(0),
            _ => {}
        }
    }
}

fn run_key(access: u32) -> Option<HKEY> {
    let mut k: HKEY = std::ptr::null_mut();
    (unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, crate::wide(RUN_KEY).as_ptr(), 0, access, &mut k) } == 0).then_some(k)
}

/// Whether Windows starts the companion at sign-in.
fn autostart() -> bool {
    let Some(k) = run_key(KEY_READ) else { return false };
    let name = crate::wide(RUN_VALUE);
    let found = unsafe { RegQueryValueExW(k, name.as_ptr(), std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut()) } == 0;
    unsafe { RegCloseKey(k) };
    found
}

fn set_autostart(on: bool) {
    let Some(k) = run_key(KEY_WRITE) else { return };
    let name = crate::wide(RUN_VALUE);
    unsafe {
        if on {
            if let Ok(exe) = std::env::current_exe() {
                let v = crate::wide(&format!("\"{}\"", exe.display()));
                RegSetValueExW(k, name.as_ptr(), 0, REG_SZ, v.as_ptr().cast(), (v.len() * 2) as u32);
            }
        } else {
            RegDeleteValueW(k, name.as_ptr());
        }
        RegCloseKey(k);
    }
}
