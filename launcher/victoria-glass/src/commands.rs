// SPDX-License-Identifier: GPL-3.0-or-later

//! The Victoria runtime commands and environment the launcher uses.
//!
//! Victoria starts a game with `victoria.exe run <game exe> --execute --console <profile>`, and
//! precompiles shaders and pipelines with `victoria.exe first-start <game exe>`. The launcher sets
//! `VICKI_GAME_DIR`, `VICKI_DATA_DIR` and `VICKI_CACHE_DIR` for both. The fork's tuning
//! defaults are applied inside `victoria.exe` (`victoria_core::bench`), not here.

use crate::settings::{EXPECTED_EXE, Settings};
use std::path::{Path, PathBuf};

/// The engine PLAY uses: Victoria's usual (Classic) engine.
pub const USUAL: &str = "classic";
/// The experimental native engine (`native/`, docs/native-engine.md).
pub const NATIVE: &str = "native";
/// Asks victoria.exe to play with the native engine (`apps/victoria/src/native.rs`).
pub const NATIVE_SWITCH: &str = "VICKI_NATIVE";
/// Asks victoria.exe to present the game in VR (`docs/environment-variables.md`).
pub const VR_SWITCH: &str = "VICKI_VR";
/// G29 Vice's SDL mapping for the Logitech G29 (`046D:C24F`): steering on `leftx`, gas and brake on
/// the two triggers, platform Windows. The same line its launch script sets.
pub const G29_MAPPING: &str =
    "0300f04c6d0400004fc2000000000000,G29 Driving,leftx:a0,righttrigger:a1~,lefttrigger:a2~,platform:Windows,";
/// The native engine's programs, relative to its folder (`launcher/src-tauri/src/native_engine.rs`).
pub const NATIVE_FILES: [&str; 4] =
    ["victoria-native.exe", "victoria_native.dll", "make-pack.exe", "D3D12/D3D12Core.dll"];

/// `NAME=value` pairs of the Settings page's Advanced field; the second list is what is not such a pair.
pub fn parse_advanced(text: &str) -> (Vec<(String, String)>, Vec<String>) {
    let mut values = Vec::new();
    let mut wrong = Vec::new();
    for part in text.split([';', '\r', '\n']) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some((name, value)) = part.split_once('=') else {
            wrong.push(part.to_string());
            continue;
        };
        let name = name.trim().to_string();
        let mut value = value.trim().to_string();
        if value.len() >= 2 && value.starts_with('\'') && value.ends_with('\'') {
            value = value[1..value.len() - 1].to_string();
        } else if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
            value = value[1..value.len() - 1].to_string();
        }
        let valid_name = name.starts_with("VICKI_")
            && (1..=64).contains(&(name.len() - "VICKI_".len()))
            && name["VICKI_".len()..]
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        if !valid_name || value.contains('"') || value.contains('\0') {
            wrong.push(part.to_string());
            continue;
        }
        if let Some(slot) = values.iter_mut().find(|(k, _)| *k == name) {
            slot.1 = value;
        } else {
            values.push((name, value));
        }
    }
    (values, wrong)
}

/// The `VICKI_*` variables from the launcher's old flag fields and Advanced field.
pub fn extra_variables(s: &Settings, extra: &[(&str, String)]) -> Vec<(String, String)> {
    let mut values: Vec<(String, String)> = Vec::new();
    let mut put = |key: &str, value: String| {
        if let Some(slot) = values.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = value;
        } else {
            values.push((key.to_string(), value));
        }
    };
    if !s.fg_limit.is_empty() {
        put("VICKI_FG_LIMIT_FPS", s.fg_limit.clone());
    }
    if !s.kbm_binds.trim().is_empty() {
        put("VICKI_KBM_BINDS", s.kbm_binds.trim().to_string());
    }
    for (name, value) in parse_advanced(&s.advanced).0 {
        put(&name, value);
    }
    if s.dred {
        put("VICKI_D3D12_DRED", "1".into());
    }
    for (name, value) in extra {
        put(name, value.clone());
    }
    values
}

/// The Victoria runtime executable for this install.
///
/// A root `victoria.exe` (the package layout, also the bench's built copy) wins so `mods/` and
/// `menyooStuff/` sit beside it; otherwise the Cargo release or debug binary is used.
pub fn victoria_exe(repo: &Path) -> Option<PathBuf> {
    let mut candidates = vec![
        repo.join("victoria.exe"),
        repo.join("bin").join("victoria.exe"),
    ];
    if let Some(dir) = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)) {
        candidates.push(dir.join("victoria.exe"));
    }
    candidates.push(repo.join("target").join("release").join("victoria.exe"));
    candidates.push(repo.join("target").join("debug").join("victoria.exe"));
    candidates.into_iter().find(|path| path.is_file())
}

/// The folder of the native engine's programs: Advanced's `VICKI_NATIVE_FOLDER`, else `native`
/// beside `victoria.exe`, as `apps/victoria/src/native.rs` looks for them.
pub fn native_folder(s: &Settings, repo: &Path) -> PathBuf {
    if let Some((_, value)) = parse_advanced(&s.advanced)
        .0
        .iter()
        .find(|(name, _)| name == "VICKI_NATIVE_FOLDER")
    {
        let value = value.trim();
        if !value.is_empty() {
            let path = PathBuf::from(value);
            return if path.is_absolute() { path } else { repo.join(path) };
        }
    }
    let beside = victoria_exe(repo)
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| repo.to_path_buf());
    beside.join("native")
}

/// The native engine's programs missing from its folder: it is offered once
/// `victoria-native.exe` is there, and a start needs all four.
pub fn native_missing(s: &Settings, repo: &Path) -> Vec<&'static str> {
    let folder = native_folder(s, repo);
    NATIVE_FILES.into_iter().filter(|file| !folder.join(file).is_file()).collect()
}

/// Whether the native engine's program lies in its folder: the choice is offered then.
pub fn native_there(s: &Settings, repo: &Path) -> bool {
    native_folder(s, repo).join("victoria-native.exe").is_file()
}

/// Whether PLAY asks for the native engine. When its program is gone, victoria.exe says why in
/// one line and the usual engine plays instead.
pub fn native_chosen(s: &Settings) -> bool {
    s.engine == NATIVE
}

/// Victoria's shader and pipeline cache folder: Advanced's `VICKI_CACHE_DIR`, else
/// `%LOCALAPPDATA%\Victoria\cache`.
pub fn cache_dir(s: &Settings, repo: &Path) -> PathBuf {
    if let Some((_, value)) = parse_advanced(&s.advanced)
        .0
        .iter()
        .find(|(name, _)| name == "VICKI_CACHE_DIR")
    {
        let value = value.trim();
        if !value.is_empty() {
            let path = PathBuf::from(value);
            return if path.is_absolute() { path } else { repo.join(path) };
        }
    }
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Victoria")
        .join("cache")
}

fn game_exe(s: &Settings) -> Result<PathBuf, String> {
    let game = s.game_dir.trim();
    if game.is_empty() {
        return Err("Choose the game folder in Settings first.".into());
    }
    let exe = PathBuf::from(game).join(EXPECTED_EXE);
    if !exe.is_file() {
        return Err(format!("{EXPECTED_EXE} is not in the game folder: {}", Path::new(game).display()));
    }
    Ok(exe)
}

/// The environment Victoria needs for a launch or first-start: folders, clean log output, language
/// and the Advanced variables (which win over the launcher's own).
pub fn base_env(s: &Settings, repo: &Path, diagnostic: bool) -> Vec<(String, String)> {
    let mut env = vec![
        ("VICKI_GAME_DIR".to_string(), s.game_dir.trim().to_string()),
        ("VICKI_DATA_DIR".to_string(), s.data_root().to_string_lossy().into_owned()),
        ("VICKI_CACHE_DIR".to_string(), cache_dir(s, repo).to_string_lossy().into_owned()),
        ("VICKI_LOG".to_string(), "info".to_string()),
        ("NO_COLOR".to_string(), "1".to_string()),
    ];
    let language = s.language.trim();
    if !language.is_empty() {
        env.push(("VICKI_LANGUAGE".to_string(), language.to_string()));
    }
    if diagnostic || s.dred {
        env.push(("VICKI_D3D12_DRED".to_string(), "1".to_string()));
    }
    // PLAY with the native engine: victoria.exe hands over to native\victoria-native.exe, and
    // `VICKI_LAUNCHER=1` makes its programs print `@progress` lines. Advanced still wins below.
    if native_chosen(s) {
        env.push((NATIVE_SWITCH.to_string(), "1".to_string()));
        env.push(("VICKI_LAUNCHER".to_string(), "1".to_string()));
    }
    // PS5 Pro: the Series X console with Victoria's PS5 Pro picture preset.
    if s.ps5_pro {
        env.push(("VICKI_PICTURE_PRESET".to_string(), "ps5-pro".to_string()));
    }
    // VR mode: PLAY sets VICKI_VR=1 (Classic: head-tracked stereo view; Native: virtual screen). Advanced still wins below.
    if s.vr {
        env.push((VR_SWITCH.to_string(), "1".to_string()));
    }
    // Logitech G29 wheel and shifter (G29 Vice): its SDL adapter and SDL 3.4.22 runtime in
    // `G29-Vice/runtime` become Victoria's SDL for both engines, with the wheel's mapping, when
    // both files are there. Advanced still wins below.
    let g29 = repo.join("G29-Vice").join("runtime");
    if g29.join("SDL3.dll").is_file() && g29.join("G29SdlRuntime_3_4_22.dll").is_file() {
        let folder = g29.to_string_lossy().into_owned();
        env.push(("VICKI_SDL_PATH".to_string(), folder.clone()));
        env.push(("VICKI_NATIVE_SDL_PATH".to_string(), folder));
        env.push(("SDL_GAMECONTROLLERCONFIG".to_string(), G29_MAPPING.to_string()));
    }
    for (name, value) in extra_variables(s, &[]) {
        let value = if name == "VICKI_CACHE_DIR" {
            cache_dir(s, repo).to_string_lossy().into_owned()
        } else {
            value
        };
        if let Some(slot) = env.iter_mut().find(|(k, _)| *k == name) {
            slot.1 = value;
        } else {
            env.push((name, value));
        }
    }
    env
}

/// The playable game launch. `preloaded` adds `--first-start-tried` because the launcher's
/// hidden first-start job just ran; Victoria's `run` then goes straight to the title.
pub fn play_command(s: &Settings, repo: &Path, preloaded: bool) -> Result<Vec<String>, String> {
    let exe = victoria_exe(repo)
        .ok_or_else(|| "The victoria.exe runtime was not found. Build it (`cargo build --release -p victoria`) or put it in this folder.".to_string())?;
    let game = game_exe(s)?;
    let mut args = vec![
        exe.to_string_lossy().into_owned(),
        "run".into(),
        game.to_string_lossy().into_owned(),
        "--execute".into(),
        "--console".into(),
        if s.series_s { "series-s".into() } else { "series-x".into() },
    ];
    if preloaded {
        args.push("--first-start-tried".into());
    }
    args.push("--".into());
    if s.skip_intro {
        args.push("-skipToIIS".into());
    }
    Ok(args)
}

/// The hidden job that runs Victoria's `first-start` (shader translation and pipeline precompile)
/// before the playable launch.
pub fn preload_command(s: &Settings, repo: &Path) -> Result<Vec<String>, String> {
    let exe = victoria_exe(repo)
        .ok_or_else(|| "The victoria.exe runtime was not found. Build it (`cargo build --release -p victoria`) or put it in this folder.".to_string())?;
    let game = game_exe(s)?;
    Ok(vec![
        exe.to_string_lossy().into_owned(),
        "first-start".into(),
        game.to_string_lossy().into_owned(),
    ])
}

/// The first-start job's environment; `VICKI_LAUNCHER=1` makes Victoria print `@progress` lines.
pub fn preload_env(s: &Settings, repo: &Path, diagnostic: bool) -> Vec<(String, String)> {
    let mut env = base_env(s, repo, diagnostic);
    env.push(("VICKI_LAUNCHER".to_string(), "1".to_string()));
    env
}

/// The preload stage a runtime progress line belongs to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreloadStage {
    #[default]
    Pipelines,
    Shaders,
}

/// What one runtime preload progress line says.
///
/// `Shaders` counts kilobytes of shader files (`@progress shaders <made_kb> <all_kb>`);
/// `Pipelines` counts host pipelines (`@progress pipelines <made> <all>`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreloadProgress {
    pub stage: PreloadStage,
    pub made: u64,
    pub total: u64,
    pub percent: u32,
}

/// Reads a preload progress line: Victoria's `@progress <stage> <made> <total> <elapsed>` (with
/// `VICKI_LAUNCHER=1`) or an older `preload <made> of <total> pipelines (<percent>%)` line.
pub fn preload_progress(line: &str) -> Option<PreloadProgress> {
    let text = line.trim();
    if let Some(rest) = text.strip_prefix("@progress ") {
        let words: Vec<&str> = rest.split_whitespace().collect();
        if words.len() >= 3 {
            let made: u64 = words[1].parse().ok()?;
            let total: u64 = words[2].parse().ok()?;
            let percent = if total > 0 { (made.saturating_mul(100) / total).min(100) as u32 } else { 0 };
            let stage = if words[0] == "shaders" { PreloadStage::Shaders } else { PreloadStage::Pipelines };
            return Some(PreloadProgress { stage, made, total, percent });
        }
        return None;
    }
    let rest = text.strip_prefix("preload")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let words: Vec<&str> = rest.split_whitespace().collect();
    if words.len() < 4 || words[1] != "of" {
        return None;
    }
    let made: u64 = words[0].parse().ok()?;
    let total: u64 = words[2].parse().ok()?;
    let percent = words
        .iter()
        .skip(3)
        .find_map(|w| w.strip_prefix('(').and_then(|w| w.strip_suffix("%)")))
        .and_then(|n| n.parse().ok())
        .unwrap_or_else(|| if total > 0 { (made.saturating_mul(100) / total) as u32 } else { 0 });
    Some(PreloadProgress { stage: PreloadStage::Pipelines, made, total, percent })
}

/// What one line of victoria.exe says about the native engine
/// (`launcher/src-tauri/src/native_engine.rs`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeSaid {
    /// `native engine  asked for (...)` : it is started.
    Asked,
    /// `native: the game's shaders are made ready for this card...` : `render.pack` is made.
    Prepares,
    /// `native: the game begins` : play counts from here.
    Begins,
    /// `native: the game ended with exit code: <code>[: <why>]`.
    Ended { code: Option<i32>, why: Option<String> },
    /// `native engine  not used: <why>. The usual engine starts (...)` : the usual engine plays.
    Unused(String),
}

/// Reads a line of victoria.exe about the native engine; `None` for every other line.
pub fn native_said(line: &str) -> Option<NativeSaid> {
    let line = line.trim();
    if let Some(rest) = line.strip_prefix("native engine  ") {
        if rest.starts_with("asked for (") {
            return Some(NativeSaid::Asked);
        }
        let why = rest
            .strip_prefix("not used: ")?
            .trim_end_matches(". The usual engine starts (VICKI_NATIVE)");
        return Some(NativeSaid::Unused(why.to_string()));
    }
    let rest = line.strip_prefix("native: ")?;
    if rest == "the game begins" {
        return Some(NativeSaid::Begins);
    }
    if rest.starts_with("the game's shaders are made ready for this card") {
        return Some(NativeSaid::Prepares);
    }
    let ended = rest.strip_prefix("the game ended with exit code: ")?;
    let (code, why) = ended
        .split_once(": ")
        .map_or((ended, None), |(code, why)| (code, Some(why.to_string())));
    let code = match code.strip_prefix("0x") {
        Some(hex) => u32::from_str_radix(hex, 16).ok().map(|code| code as i32),
        None => code.parse().ok(),
    };
    Some(NativeSaid::Ended { code, why })
}

/// The state shown after a line of output.
pub fn state_for_line(state: &str, line: &str) -> String {
    let text = line.trim();
    if let Some(said) = native_said(text) {
        return match said {
            NativeSaid::Prepares => "Preparing shaders".into(),
            NativeSaid::Begins => "Running".into(),
            NativeSaid::Unused(_) => "Starting game".into(),
            _ => state.to_string(),
        };
    }
    if text == "Starting game..." || text == "Starting the game..." {
        return "Starting game".into();
    }
    if state == "Starting game" && text.starts_with("title") {
        return "Running".into();
    }
    if let Some(progress) = preload_progress(text) {
        return match progress.stage {
            PreloadStage::Shaders => "Preparing shaders".into(),
            PreloadStage::Pipelines => "Preparing pipelines".into(),
        };
    }
    if text.contains("Precompiling") || text.contains("first start") {
        return "Preparing shaders".into();
    }
    state.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advanced_options_need_a_victoria_name() {
        let (values, wrong) = parse_advanced("VICKI_FOO=1; bad=2; VICKI_BAR = 'x y'; VICKI_QUOTE=\"a\\\"b\"");
        assert_eq!(values, vec![("VICKI_FOO".to_string(), "1".to_string()), ("VICKI_BAR".to_string(), "x y".to_string())]);
        assert_eq!(wrong.len(), 2);
    }

    #[test]
    fn preload_progress_reads_victoria_and_old_lines() {
        let p = preload_progress("@progress pipelines 6200 12345 900").unwrap();
        assert_eq!(
            p,
            PreloadProgress { stage: PreloadStage::Pipelines, made: 6200, total: 12345, percent: 50 }
        );
        assert_eq!(
            preload_progress("@progress shaders 402046 402046 0"),
            Some(PreloadProgress { stage: PreloadStage::Shaders, made: 402046, total: 402046, percent: 100 })
        );
        let old = preload_progress("preload        12345 of 89000 pipelines (13%)").unwrap();
        assert_eq!(
            old,
            PreloadProgress { stage: PreloadStage::Pipelines, made: 12345, total: 89000, percent: 13 }
        );
        assert!(preload_progress("title          7952987A").is_none());
    }

    #[test]
    fn play_uses_victoria_run_and_keeps_paths_as_single_arguments() {
        let root = std::env::temp_dir().join(format!("victoria-glass-command-test-{}", std::process::id()));
        let repo = root.join("repo");
        let game = root.join("game folder");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(repo.join("victoria.exe"), b"").unwrap();
        std::fs::write(game.join(EXPECTED_EXE), b"").unwrap();
        let settings = Settings {
            game_dir: game.to_string_lossy().into_owned(),
            series_s: true,
            skip_intro: true,
            ..Default::default()
        };
        let args = play_command(&settings, &repo, true).unwrap();
        assert_eq!(args[0], repo.join("victoria.exe").to_string_lossy());
        assert_eq!(&args[1..5], &["run", game.join(EXPECTED_EXE).to_string_lossy().as_ref(), "--execute", "--console"]);
        assert_eq!(&args[5..], &["series-s", "--first-start-tried", "--", "-skipToIIS"]);
        let preload = preload_command(&settings, &repo).unwrap();
        assert_eq!(&preload[1..], &["first-start", game.join(EXPECTED_EXE).to_string_lossy().as_ref()]);
        let fresh = play_command(&Settings { skip_intro: false, ..settings.clone() }, &repo, false).unwrap();
        assert_eq!(fresh.last().map(String::as_str), Some("--"));
        assert!(!fresh.iter().any(|a| a == "--first-start-tried" || a == "-skipToIIS"));
        let pro = Settings { series_s: false, ps5_pro: true, ..settings.clone() };
        let args = play_command(&pro, &repo, true).unwrap();
        assert_eq!(&args[5..], &["series-x", "--first-start-tried", "--", "-skipToIIS"]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn base_env_sets_victoria_folders_and_lets_advanced_win() {
        let root = std::env::temp_dir().join(format!("victoria-glass-env-test-{}", std::process::id()));
        let repo = root.join("repo");
        std::fs::create_dir_all(&repo).unwrap();
        let game = root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        let settings = Settings {
            game_dir: game.to_string_lossy().into_owned(),
            data_dir: root.join("data").to_string_lossy().into_owned(),
            advanced: "VICKI_DLSS_PRESET=quality".into(),
            ..Default::default()
        };
        let env = base_env(&settings, &repo, true);
        let get = |name: &str| env.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str());
        assert_eq!(get("VICKI_GAME_DIR"), Some(game.to_string_lossy().as_ref()));
        assert_eq!(get("VICKI_DATA_DIR"), Some(settings.data_dir.as_str()));
        assert_eq!(get("VICKI_D3D12_DRED"), Some("1"));
        assert_eq!(get("VICKI_DLSS_PRESET"), Some("quality"));
        assert_eq!(get("NO_COLOR"), Some("1"));
        assert!(!env.iter().any(|(k, _)| k == "VICKI_PICTURE_PRESET"));
        let pro = Settings { ps5_pro: true, ..settings.clone() };
        let env = base_env(&pro, &repo, false);
        assert!(env.iter().any(|(k, v)| k == "VICKI_PICTURE_PRESET" && v == "ps5-pro"));
        let pro_adv = Settings { ps5_pro: true, advanced: "VICKI_PICTURE_PRESET=off".into(), ..settings.clone() };
        let env = base_env(&pro_adv, &repo, false);
        assert!(env.iter().any(|(k, v)| k == "VICKI_PICTURE_PRESET" && v == "off"));
        let preload = preload_env(&settings, &repo, false);
        assert!(preload.iter().any(|(k, v)| k == "VICKI_LAUNCHER" && v == "1"));
        assert!(cache_dir(&settings, &repo).ends_with(Path::new("Victoria").join("cache")));
        let custom = Settings { advanced: "VICKI_CACHE_DIR=cache-here".into(), ..settings };
        assert_eq!(cache_dir(&custom, &repo), repo.join("cache-here"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn title_line_marks_the_game_running() {
        assert_eq!(state_for_line("Starting game", "title          7952987A, storage 1 MB"), "Running");
        assert_eq!(state_for_line("Starting", "@progress pipelines 1 2 0"), "Preparing pipelines");
        assert_eq!(state_for_line("Starting", "@progress shaders 1 2 0"), "Preparing shaders");
        assert_eq!(
            state_for_line("Starting", "native: the game's shaders are made ready for this card, once"),
            "Preparing shaders"
        );
        assert_eq!(state_for_line("Preparing shaders", "native: the game begins"), "Running");
    }

    #[test]
    fn native_engine_lines_are_read() {
        assert_eq!(native_said("native engine  asked for (VICKI_NATIVE=1)"), Some(NativeSaid::Asked));
        assert_eq!(
            native_said("native: the game's shaders are made ready for this card, once: this takes minutes"),
            Some(NativeSaid::Prepares)
        );
        assert_eq!(native_said("native: the game begins"), Some(NativeSaid::Begins));
        assert_eq!(
            native_said("native engine  not used: the game is running already. The usual engine starts (VICKI_NATIVE)"),
            Some(NativeSaid::Unused("the game is running already".into()))
        );
        assert_eq!(
            native_said("native: the game ended with exit code: 1"),
            Some(NativeSaid::Ended { code: Some(1), why: None })
        );
        assert_eq!(
            native_said("native: the game ended with exit code: 0x887a0005"),
            Some(NativeSaid::Ended { code: Some(0x887A_0005_u32 as i32), why: None })
        );
        assert_eq!(
            native_said("native: the game ended with exit code: 0xc0000005: a crash at nvwgf2umx.dll+0x12ab"),
            Some(NativeSaid::Ended {
                code: Some(0xC000_0005_u32 as i32),
                why: Some("a crash at nvwgf2umx.dll+0x12ab".into())
            })
        );
        for other in ["native: ready in 339 s, 983 MB", "native engine  something else", "@progress shaders 1 2 3", ""] {
            assert_eq!(native_said(other), None, "{other}");
        }
    }

    #[test]
    fn native_engine_asks_for_the_switch_at_play_and_advanced_wins() {
        let root = std::env::temp_dir().join(format!("victoria-glass-native-env-{}", std::process::id()));
        let repo = root.join("repo");
        let native = repo.join("native");
        std::fs::create_dir_all(&native).unwrap();
        let settings = Settings { engine: "native".into(), advanced: "VICKI_NATIVE=0".into(), ..Default::default() };
        assert!(!native_there(&settings, &repo));
        std::fs::write(native.join("victoria-native.exe"), b"").unwrap();
        assert!(native_there(&settings, &repo));
        assert_eq!(native_missing(&settings, &repo), vec!["victoria_native.dll", "make-pack.exe", "D3D12/D3D12Core.dll"]);
        let env = base_env(&settings, &repo, false);
        let values = |name: &str| env.iter().filter(|(k, _)| k == name).map(|(_, v)| v.as_str()).collect::<Vec<_>>();
        assert_eq!(values("VICKI_NATIVE"), vec!["0".to_string()], "Advanced wins over the launcher's VICKI_NATIVE=1");
        assert_eq!(values("VICKI_LAUNCHER"), vec!["1".to_string()], "the native programs print @progress lines");
        let plain = Settings { engine: "native".into(), ..Default::default() };
        let env = base_env(&plain, &repo, false);
        assert!(env.iter().any(|(k, v)| k == "VICKI_NATIVE" && v == "1"));
        let usual = base_env(&Settings::default(), &repo, false);
        assert!(!usual.iter().any(|(k, _)| k == "VICKI_NATIVE" || k == "VICKI_LAUNCHER"));
        let custom = Settings { advanced: format!("VICKI_NATIVE_FOLDER={}", root.join("elsewhere").display()), ..Default::default() };
        assert_eq!(native_folder(&custom, &repo), root.join("elsewhere"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn g29_vice_runtime_routes_both_engines_sdl_to_it_and_advanced_wins() {
        let root = std::env::temp_dir().join(format!("victoria-glass-g29-env-{}", std::process::id()));
        let runtime = root.join("repo").join("G29-Vice").join("runtime");
        let repo = root.join("repo");
        let values = |env: &[(String, String)], name: &str| {
            env.iter().filter(|(k, _)| k == name).map(|(_, v)| v.clone()).collect::<Vec<_>>()
        };
        // No runtime files: plain SDL paths, no G29 mapping.
        std::fs::create_dir_all(&runtime).unwrap();
        let env = base_env(&Settings::default(), &repo, false);
        assert!(values(&env, "VICKI_SDL_PATH").is_empty() && values(&env, "VICKI_NATIVE_SDL_PATH").is_empty());
        assert!(values(&env, "SDL_GAMECONTROLLERCONFIG").is_empty());
        // Both files there: both engines load SDL from the G29 runtime folder, with the G29 mapping.
        std::fs::write(runtime.join("SDL3.dll"), b"").unwrap();
        std::fs::write(runtime.join("G29SdlRuntime_3_4_22.dll"), b"").unwrap();
        let folder = runtime.to_string_lossy().into_owned();
        let env = base_env(&Settings::default(), &repo, false);
        assert_eq!(values(&env, "VICKI_SDL_PATH"), vec![folder.clone()]);
        assert_eq!(values(&env, "VICKI_NATIVE_SDL_PATH"), vec![folder]);
        assert_eq!(values(&env, "SDL_GAMECONTROLLERCONFIG"), vec![G29_MAPPING.to_string()]);
        let advanced = Settings { advanced: "VICKI_SDL_PATH=elsewhere; VICKI_NATIVE_SDL_PATH=elsewhere".into(), ..Default::default() };
        let env = base_env(&advanced, &repo, false);
        assert_eq!(values(&env, "VICKI_SDL_PATH"), vec!["elsewhere".to_string()], "Advanced wins");
        assert_eq!(values(&env, "VICKI_NATIVE_SDL_PATH"), vec!["elsewhere".to_string()]);
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn vr_mode_asks_for_vicki_vr_at_play_and_advanced_wins() {
        let repo = std::env::temp_dir();
        let values = |env: &[(String, String)], name: &str| {
            env.iter().filter(|(k, _)| k == name).map(|(_, v)| v.clone()).collect::<Vec<_>>()
        };
        let plain = Settings { vr: true, ..Default::default() };
        let env = base_env(&plain, &repo, false);
        assert_eq!(values(&env, VR_SWITCH), vec!["1".to_string()]);
        let usual = base_env(&Settings::default(), &repo, false);
        assert!(values(&usual, VR_SWITCH).is_empty(), "desktop mode leaves VICKI_VR unset");
        let both = Settings { vr: true, engine: "native".into(), ..Default::default() };
        let env = base_env(&both, &repo, false);
        assert_eq!(values(&env, VR_SWITCH), vec!["1".to_string()]);
        assert_eq!(values(&env, NATIVE_SWITCH), vec!["1".to_string()], "VR mode works with the native engine");
        let overridden = Settings { vr: true, advanced: "VICKI_VR=0".into(), ..Default::default() };
        let env = base_env(&overridden, &repo, false);
        assert_eq!(values(&env, VR_SWITCH), vec!["0".to_string()], "Advanced wins over the launcher's VICKI_VR=1");
    }
}
