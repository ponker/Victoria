// SPDX-License-Identifier: GPL-3.0-or-later

//! The window's language: `tools/launcher_i18n/<code>.json` maps the English text to a translation, exactly as
//! the Tk launcher reads it. `t` returns the translation, or the English text when there is none.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{OnceLock, RwLock};

/// The languages the window offers: `""` follows Windows, then the translated ones.
pub const LANGUAGES: [(&str, &str); 6] = [
    ("", "System"),
    ("en", "English"),
    ("fr", "Français"),
    ("es", "Español"),
    ("pt", "Português"),
    ("de", "Deutsch"),
];

fn strings() -> &'static RwLock<HashMap<String, String>> {
    static STRINGS: OnceLock<RwLock<HashMap<String, String>>> = OnceLock::new();
    STRINGS.get_or_init(|| RwLock::new(HashMap::new()))
}

fn supported(code: &str) -> bool {
    matches!(code, "en" | "fr" | "es" | "pt" | "de")
}

/// The language to show: the setting when it names one, else the system's when it is translated, else English.
pub fn pick_language(setting: &str, system: &str) -> String {
    if supported(setting) {
        setting.to_string()
    } else if supported(system) {
        system.to_string()
    } else {
        "en".to_string()
    }
}

/// The user's language as a two-letter code; `""` when nothing says.
pub fn system_language() -> String {
    #[cfg(windows)]
    {
        let primary =
            unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3FF;
        let code = match primary {
            0x09 => "en",
            0x0C => "fr",
            0x0A => "es",
            0x16 => "pt",
            0x07 => "de",
            _ => "",
        };
        if !code.is_empty() {
            return code.to_string();
        }
    }
    for name in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        let value = std::env::var(name).unwrap_or_default();
        if !value.is_empty() && value != "C" && value != "POSIX" {
            return value.split(':').next().unwrap_or("").chars().take(2).collect::<String>().to_lowercase();
        }
    }
    String::new()
}

/// Loads the translations for `setting` (`""` follows the system) from the repository's `tools/launcher_i18n`.
pub fn set_language(repo: &Path, setting: &str) {
    let language = pick_language(setting, &system_language());
    let mut map = strings().write().unwrap_or_else(|e| e.into_inner());
    map.clear();
    if language == "en" {
        return;
    }
    let path = repo
        .join("tools")
        .join("launcher_i18n")
        .join(format!("{language}.json"));
    let Ok(text) = std::fs::read_to_string(path) else {
        return;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return;
    };
    let Some(object) = value.as_object() else {
        return;
    };
    for (key, value) in object {
        if let Some(value) = value.as_str() {
            if !value.is_empty() {
                map.insert(key.clone(), value.to_string());
            }
        }
    }
}

/// `text` in the window's language, or English when it has no translation.
pub fn t(text: &str) -> String {
    strings()
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .get(text)
        .cloned()
        .unwrap_or_else(|| text.to_string())
}

/// The language names as (value, label) for the Settings list.
pub fn options() -> Vec<(String, String)> {
    LANGUAGES
        .iter()
        .map(|(code, name)| {
            let label = if code.is_empty() {
                t("System")
            } else {
                name.to_string()
            };
            (code.to_string(), label)
        })
        .collect()
}
