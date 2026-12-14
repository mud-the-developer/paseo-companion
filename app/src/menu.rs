//! The character's right-click menu: pick a character, open the settings or characters folder, start with Windows,
//! quit.

use companion_core::i18n::Lang;
use windows_sys::Win32::{
    Foundation::{HWND, POINT},
    System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ, RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW},
    UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, MF_CHECKED, MF_GRAYED, MF_POPUP, MF_SEPARATOR, MF_STRING, PostMessageW, PostQuitMessage,
        SetForegroundWindow, TPM_BOTTOMALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu, WM_NULL,
    },
};

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "paseo-companion";

const SETTINGS: usize = 1;
const AUTOSTART: usize = 2;
const QUIT: usize = 3;
const CHARACTERS_DIR: usize = 4;
/// The `companion` folder's art; the characters follow from `FIRST_CHARACTER`.
const DEFAULT_CHARACTER: usize = 99;
const FIRST_CHARACTER: usize = 100;

/// Shows the menu at the cursor and does what was picked.
pub fn show(hwnd: HWND, lang: Lang) {
    let ko = lang == Lang::Ko;
    let label = |en: &str, k: &str| crate::wide(if ko { k } else { en });
    unsafe {
        let m = CreatePopupMenu();
        if m.is_null() {
            return;
        }
        // the character submenu: the companion folder's art, then each folder in characters\
        let names = crate::characters::list();
        let chosen = crate::characters::chosen();
        let sub = CreatePopupMenu();
        if !sub.is_null() {
            let check = |on: bool| if on { MF_CHECKED } else { 0 };
            AppendMenuW(sub, MF_STRING | check(chosen.is_none()), DEFAULT_CHARACTER, label("Default (companion folder)", "기본 (companion 폴더)").as_ptr());
            if !names.is_empty() {
                AppendMenuW(sub, MF_SEPARATOR, 0, std::ptr::null());
            }
            for (i, n) in names.iter().enumerate() {
                AppendMenuW(sub, MF_STRING | check(chosen.as_deref() == Some(n.as_str())), FIRST_CHARACTER + i, crate::wide(n).as_ptr());
            }
            if names.is_empty() {
                AppendMenuW(
                    sub,
                    MF_STRING | MF_GRAYED,
                    0,
                    label("Put character folders in the characters folder", "characters 폴더에 캐릭터 폴더를 넣으세요").as_ptr(),
                );
            }
            AppendMenuW(sub, MF_SEPARATOR, 0, std::ptr::null());
            AppendMenuW(sub, MF_STRING, CHARACTERS_DIR, label("Open characters folder", "캐릭터 폴더 열기").as_ptr());
            AppendMenuW(m, MF_STRING | MF_POPUP, sub as usize, label("Character", "캐릭터").as_ptr());
            AppendMenuW(m, MF_SEPARATOR, 0, std::ptr::null());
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
        DestroyMenu(m); // and its submenu with it
        match picked {
            DEFAULT_CHARACTER => {
                crate::characters::choose(None);
                crate::companion::reload_art();
            }
            i if i >= FIRST_CHARACTER && i - FIRST_CHARACTER < names.len() => {
                crate::characters::choose(Some(&names[i - FIRST_CHARACTER]));
                crate::companion::reload_art();
            }
            CHARACTERS_DIR => {
                if let Some(dir) = crate::characters::ensure_root() {
                    let _ = std::process::Command::new("explorer.exe").arg(&dir).spawn();
                }
            }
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
