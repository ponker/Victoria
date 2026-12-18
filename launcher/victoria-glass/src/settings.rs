// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's settings: the same `launcher.json` the Tk launcher keeps in `%APPDATA%\Leonida`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const EXPECTED_EXE: &str = "game_scarlett_master.exe";

pub const RESOLUTIONS: [&str; 7] = ["", "2160", "1440", "1080", "720", "540", "480"];
pub const DLSS_MODES: [&str; 5] = ["", "quality", "balanced", "performance", "ultra"];
pub const PRESENT_SCALES: [&str; 3] = ["", "fit", "stretch"];
pub const FG_LIMITS: [&str; 5] = ["", "30", "40", "60", "0"];
pub const LANGUAGES: [&str; 6] = ["", "en", "fr", "es", "pt", "de"];
pub const ASPECTS: [&str; 5] = ["", "auto", "21:9", "32:9", "16:10"];

/// `auto` or a number, optionally with a second one after `:`, `x` or `/` (`scripts/play-d3d12.ps1`'s pattern).
fn valid_aspect(text: &str) -> bool {
    fn number(text: &str) -> bool {
        let (whole, fraction) = match text.split_once('.') {
            Some((whole, fraction)) => (whole, Some(fraction)),
            None => (text, None),
        };
        !whole.is_empty()
            && whole.chars().all(|c| c.is_ascii_digit())
            && fraction.is_none_or(|f| !f.is_empty() && f.chars().all(|c| c.is_ascii_digit()))
    }
    text == "auto"
        || number(text)
        || text
            .split_once([':', 'x', '/'])
            .is_some_and(|(a, b)| number(a) && number(b))
}

/// Part of a card's name, or `#<index>`: letters, digits, spaces and `# . ( ) + - _`.
pub(crate) fn valid_adapter(text: &str) -> bool {
    crate::cards::valid_adapter(text)
}

/// Launcher-only appearance preferences, stored alongside the existing settings.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlassSettings {
    pub frost: f32,
    pub refraction: f32,
    pub highlight: f32,
    pub tint: f32,
    /// Where the light stands, across and down the window from its top left. The rim brightens on the
    /// side facing it and the highlight lands on that side, so glass reads as lit rather than drawn.
    #[serde(skip)]
    pub light: (f32, f32),
    /// How much the edge catches the light. `highlight` strokes the old hairline rim; this is the
    /// whole bevel.
    pub rim: f32,
    /// How far the colour splits across the bevel: warm on the outside, cool within.
    pub fringe: f32,
    /// Where the highlight falls between the middle (0) and the lit rim (1), and how bright it is (1).
    pub specular: (f32, f32),
}

impl Default for GlassSettings {
    fn default() -> Self {
        Self {
            frost: 0.94,
            refraction: 0.48,
            highlight: 0.55,
            tint: 0.46,
            light: (0.5, 0.22),
            rim: 0.44,
            fringe: 0.10,
            specular: (0.85, 0.10),
        }
    }
}

impl GlassSettings {
    fn from_json(value: Option<&serde_json::Value>) -> Self {
        let mut glass: Self = value.cloned().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
        glass.frost = glass.frost.clamp(0.0, 1.0);
        glass.refraction = glass.refraction.clamp(0.0, 1.0);
        glass.highlight = glass.highlight.clamp(0.0, 1.0);
        glass.tint = glass.tint.clamp(0.0, 0.8);
        glass.light = (glass.light.0.clamp(0.0, 1.0), glass.light.1.clamp(0.0, 1.0));
        glass.rim = glass.rim.clamp(0.0, 1.0);
        glass.fringe = glass.fringe.clamp(0.0, 0.6);
        glass.specular = (glass.specular.0.clamp(0.0, 1.0), glass.specular.1.clamp(0.0, 1.0));
        glass
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub game_dir: String,
    pub data_dir: String,
    pub mods_dir: String,
    pub dlss: bool,
    pub ray_tracing: bool,
    pub hardware_rt: bool,
    pub smooth_motion: bool,
    pub precompile: bool,
    pub precompile_all: bool,
    pub skip_intro: bool,
    pub use_eight_pipeline_workers: bool,
    pub series_x: bool,
    pub quality: bool,
    pub resolution: String,
    pub capture: bool,
    pub log: bool,
    pub series_s: bool,
    pub dlss_mode: String,
    pub frame_gen: i32,
    pub no_frame_gen: bool,
    pub fsr_frame_gen: bool,
    pub fg_limit: String,
    pub aspect: String,
    pub present_scale: String,
    pub adapter: String,
    pub last_switches: String,
    pub background: String,
    pub glass: GlassSettings,
    pub check_updates: bool,
    pub language: String,
    pub dred: bool,
    pub advanced: String,
    pub kbm_binds: String,
    pub fetch_needed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            game_dir: String::new(),
            data_dir: String::new(),
            mods_dir: String::new(),
            dlss: true,
            ray_tracing: false,
            hardware_rt: false,
            smooth_motion: false,
            precompile: true,
            precompile_all: false,
            skip_intro: true,
            use_eight_pipeline_workers: false,
            series_x: false,
            quality: false,
            resolution: String::new(),
            capture: false,
            log: false,
            series_s: false,
            dlss_mode: String::new(),
            frame_gen: 0,
            no_frame_gen: false,
            fsr_frame_gen: false,
            fg_limit: String::new(),
            aspect: String::new(),
            present_scale: String::new(),
            adapter: String::new(),
            last_switches: String::new(),
            background: String::new(),
            glass: GlassSettings::default(),
            check_updates: true,
            language: String::new(),
            dred: false,
            advanced: String::new(),
            kbm_binds: String::new(),
            fetch_needed: true,
        }
    }
}

impl Settings {
    /// The pairs the Tk launcher's `normalise` enforces.
    pub fn normalise(&mut self) {
        if self.series_s {
            self.series_x = false;
        }
        if !self.precompile {
            self.precompile_all = false;
        }
        if !matches!(self.frame_gen, 0 | 2 | 3 | 4 | 5 | 6) {
            self.frame_gen = 0;
        }
        if !ASPECTS.contains(&self.aspect.as_str()) && !valid_aspect(&self.aspect) {
            self.aspect.clear();
        }
        if !valid_adapter(&self.adapter) {
            self.adapter.clear();
        }
        if !RESOLUTIONS.contains(&self.resolution.as_str()) {
            self.resolution.clear();
        }
        if !DLSS_MODES.contains(&self.dlss_mode.as_str()) {
            self.dlss_mode.clear();
        }
        if !PRESENT_SCALES.contains(&self.present_scale.as_str()) {
            self.present_scale.clear();
        }
        if !FG_LIMITS.contains(&self.fg_limit.as_str()) {
            self.fg_limit.clear();
        }
        if !LANGUAGES.contains(&self.language.as_str()) {
            self.language.clear();
        }
    }

    pub fn load() -> Self {
        let Ok(text) = fs::read_to_string(config_path()) else {
            return Self::default();
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return Self::default();
        };
        let Some(object) = value.as_object() else {
            return Self::default();
        };
        let text = |key: &str| {
            object
                .get(key)
                .and_then(serde_json::Value::as_str)
                .map(str::to_string)
        };
        let flag = |key: &str, default: bool| {
            object
                .get(key)
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(default)
        };
        let mut settings = Self {
            game_dir: text("game_dir").unwrap_or_default(),
            data_dir: text("data_dir").unwrap_or_default(),
            mods_dir: text("mods_dir").unwrap_or_default(),
            dlss: flag("dlss", true),
            ray_tracing: flag("ray_tracing", false),
            hardware_rt: flag("hardware_rt", false),
            smooth_motion: flag("smooth_motion", false),
            precompile: flag("precompile", true),
            precompile_all: flag("precompile_all", false),
            skip_intro: flag("skip_intro", true),
            use_eight_pipeline_workers: flag("use_eight_pipeline_workers", false),
            series_x: flag("series_x", false),
            quality: flag("quality", false),
            resolution: text("resolution").unwrap_or_default(),
            capture: flag("capture", false),
            log: flag("log", false),
            series_s: flag("series_s", false),
            dlss_mode: text("dlss_mode").unwrap_or_default(),
            frame_gen: object
                .get("frame_gen")
                .and_then(serde_json::Value::as_i64)
                .and_then(|n| i32::try_from(n).ok())
                .unwrap_or(0),
            no_frame_gen: flag("no_frame_gen", false),
            fsr_frame_gen: flag("fsr_frame_gen", false),
            fg_limit: text("fg_limit").unwrap_or_default(),
            aspect: text("aspect").unwrap_or_default(),
            present_scale: text("present_scale").unwrap_or_default(),
            adapter: text("adapter").unwrap_or_default(),
            last_switches: text("last_switches").unwrap_or_default(),
            background: text("background").unwrap_or_default(),
            glass: GlassSettings::from_json(object.get("glass")),
            check_updates: flag("check_updates", true),
            language: text("language").unwrap_or_default(),
            dred: flag("dred", false),
            advanced: text("advanced").unwrap_or_default(),
            kbm_binds: text("kbm_binds").unwrap_or_default(),
            fetch_needed: flag("fetch_needed", true),
        };
        settings.aspect = settings.aspect.trim().to_string();
        settings.adapter = settings.adapter.trim().to_string();
        settings.normalise();
        settings
    }

    pub fn save(&self) -> Result<(), String> {
        let path = config_path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        let mut text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        text.push('\n');
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// The folder whose `data` subfolder is the root: the setting, else the one LARP runs on.
    ///
    /// The runtime moved from `Leonida\d3d12` to `Victoria\Larp\data`, and `play-larp.ps1` passes the
    /// latter as `-Data` (see [`larp_data_root`]). What sits in there is already `7952987A\saves`, i.e.
    /// what the old `d3d12` folder *contained*, so it is the profile itself: [`saves_root`] appends
    /// another `data`, which is why the live folder is handed back as its own parent.
    ///
    /// [`saves_root`]: crate::saves::saves_root
    pub fn data_root(&self) -> PathBuf {
        let dir = self.data_dir.trim();
        if !dir.is_empty() {
            return PathBuf::from(dir);
        }
        let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("."));
        let live = base.join("Victoria").join("Larp").join("data");
        // `Victoria\Larp\data` is the profile; its parent plays the part `Leonida\d3d12` used to.
        if live.join(crate::saves::TITLE_DIR).is_dir() {
            return live.parent().map(Path::to_path_buf).unwrap_or(live);
        }
        base.join("Leonida").join("d3d12")
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Leonida")
}

pub fn config_path() -> PathBuf {
    config_dir().join("launcher.json")
}

pub fn logs_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Victoria")
        .join("Larp")
        .join("logs")
}

pub fn captures_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Leonida")
        .join("captures")
}

pub fn game_exe_present(folder: &str) -> bool {
    !folder.trim().is_empty() && PathBuf::from(folder.trim()).join(EXPECTED_EXE).is_file()
}

pub fn mods_dir_of(settings: &Settings, repo: &std::path::Path) -> PathBuf {
    let dir = settings.mods_dir.trim();
    if dir.is_empty() {
        repo.join("mods")
    } else {
        PathBuf::from(dir)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn glass_preferences_keep_defaults_for_old_files_and_bound_saved_values() {
        assert_eq!(GlassSettings::from_json(None), GlassSettings::default());
        let value = serde_json::json!({"frost": 0.4, "refraction": 5.0, "tint": -0.1});
        let glass = GlassSettings::from_json(Some(&value));
        assert_eq!(glass.frost, 0.4);
        assert_eq!(glass.refraction, 1.0);
        assert_eq!(glass.tint, 0.0);
        assert_eq!(glass.highlight, GlassSettings::default().highlight);
        assert_eq!(GlassSettings::from_json(Some(&serde_json::to_value(glass).unwrap())), glass);
    }

    use super::*;

    #[test]
    fn normalise_drops_what_the_script_would_refuse() {
        let mut settings = Settings {
            series_s: true,
            series_x: true,
            precompile: false,
            precompile_all: true,
            frame_gen: 7,
            resolution: "9999".into(),
            dlss_mode: "ultra".into(),
            aspect: "banana".into(),
            adapter: "bad!".into(),
            present_scale: "fit".into(),
            fg_limit: "144".into(),
            ..Settings::default()
        };
        settings.normalise();
        assert!(!settings.series_x);
        assert!(!settings.precompile_all);
        assert_eq!(settings.frame_gen, 0);
        assert!(settings.resolution.is_empty());
        assert_eq!(settings.dlss_mode, "ultra");
        assert!(settings.aspect.is_empty());
        assert!(settings.adapter.is_empty());
        assert_eq!(settings.present_scale, "fit");
        assert!(settings.fg_limit.is_empty());
    }

    #[test]
    fn aspect_and_adapter_patterns() {
        for good in ["auto", "16", "21:9", "1.5x2.0", "32/9"] {
            assert!(valid_aspect(good), "{good}");
        }
        for bad in ["16:", ":9", "1.", "banana", "16:9:3"] {
            assert!(!valid_aspect(bad), "{bad}");
        }
        assert!(valid_adapter("NVIDIA GeForce RTX 2080 Ti"));
        assert!(valid_adapter("#1"));
        assert!(!valid_adapter("bad!"));
    }

    #[test]
    fn the_defaults_match_the_tk_launcher() {
        let settings = Settings::default();
        assert!(settings.dlss);
        assert!(settings.precompile);
        assert!(settings.check_updates);
        assert!(settings.fetch_needed);
        assert_eq!(settings.frame_gen, 0);
        assert_eq!(settings.fg_limit, "");
        assert_eq!(settings.language, "");
    }
}

/// LARP's existing per-user mod and SDK location.
pub fn larp_local_root() -> PathBuf {
    dirs::data_local_dir().unwrap_or_default().join("larp")
}

/// Victoria's LARP data is separate from both Mandy and standalone LARP.
pub fn larp_data_root() -> PathBuf {
    dirs::data_local_dir().unwrap_or_default().join("Victoria").join("Larp").join("data")
}
