//! English or Korean. The language comes from (in order) the `PASEO_COMPANION_LANGUAGE` variable, the config file's
//! `language`, and the system locale.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    Ko,
}

/// `setting` is "auto", "ko" or "en"; `env` the override variable; `locale` the system's ("ko_KR.UTF-8", "ko-KR").
#[must_use]
pub fn pick(env: Option<&str>, setting: &str, locale: &str) -> Lang {
    let choice = env.filter(|e| !e.trim().is_empty()).unwrap_or(setting).trim().to_ascii_lowercase();
    match choice.as_str() {
        "ko" => Lang::Ko,
        "en" => Lang::En,
        _ if locale.to_ascii_lowercase().starts_with("ko") => Lang::Ko,
        _ => Lang::En,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_variable_beats_the_setting_which_beats_the_locale() {
        assert_eq!(pick(Some("en"), "ko", "ko_KR.UTF-8"), Lang::En);
        assert_eq!(pick(None, "ko", "en_US"), Lang::Ko);
        assert_eq!(pick(None, "auto", "ko-KR"), Lang::Ko);
        assert_eq!(pick(Some(""), "auto", "en-US"), Lang::En);
    }
}
