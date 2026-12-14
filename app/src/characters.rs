//! Several characters side by side: each folder in `%APPDATA%\paseo-companion\characters\` is one (laid out like the
//! `companion` folder: `companion.toml` and a folder of PNG frames per state). The right-click menu picks one; the
//! choice is kept in `character.txt`. With no choice, or when the chosen folder is gone, the `companion` folder is used.

use std::path::PathBuf;

fn root() -> Option<PathBuf> {
    crate::config_dir().map(|d| d.join("characters"))
}

fn choice_file() -> Option<PathBuf> {
    crate::config_dir().map(|d| d.join("character.txt"))
}

/// The characters in the `characters` folder, by name.
#[must_use]
pub fn list() -> Vec<String> {
    let Some(root) = root() else { return Vec::new() };
    let Ok(dirs) = std::fs::read_dir(root) else { return Vec::new() };
    let mut names: Vec<String> =
        dirs.filter_map(Result::ok).filter(|e| e.path().is_dir() && looks_like_art(&e.path())).filter_map(|e| e.file_name().into_string().ok()).collect();
    names.sort_by_key(|n| n.to_lowercase());
    names
}

/// A character folder has its settings file or at least the idle state.
fn looks_like_art(dir: &std::path::Path) -> bool {
    dir.join("companion.toml").is_file() || dir.join("idle").is_dir()
}

/// The chosen character, if it is still there.
#[must_use]
pub fn chosen() -> Option<String> {
    let name = std::fs::read_to_string(choice_file()?).ok()?;
    let name = name.trim().trim_start_matches('\u{feff}').to_string();
    (!name.is_empty() && root()?.join(&name).is_dir()).then_some(name)
}

/// Where the art comes from now: the chosen character's folder, else the `companion` folder.
#[must_use]
pub fn art_dir() -> Option<PathBuf> {
    match chosen() {
        Some(name) => root().map(|r| r.join(name)),
        None => crate::config_dir().map(|d| d.join("companion")),
    }
}

/// Keeps the choice; None goes back to the `companion` folder.
pub fn choose(name: Option<&str>) {
    let Some(f) = choice_file() else { return };
    match name {
        Some(n) => {
            if let Some(dir) = f.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            let _ = std::fs::write(f, n);
        }
        None => {
            let _ = std::fs::remove_file(f);
        }
    }
}

/// Makes the `characters` folder and returns it, for "Open characters folder".
pub fn ensure_root() -> Option<PathBuf> {
    let r = root()?;
    std::fs::create_dir_all(&r).ok()?;
    Some(r)
}
