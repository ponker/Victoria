// SPDX-License-Identifier: GPL-3.0-or-later

//! The command lines `scripts/play-d3d12.ps1` and the Tools buttons take, ported from
//! `tools/leonida_launcher.py` (`switch_args`, `chosen_switches`, `extra_variables`, `play_command`,
//! `tool_command`).

use crate::settings::Settings;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// The PowerShell switches the options stand for (`scripts/play-d3d12.ps1`).
pub fn switch_args(s: &Settings) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    if s.series_s {
        args.push("-SeriesS".into());
    }
    if !s.dlss {
        args.push("-NoDlss".into());
    } else if !s.dlss_mode.is_empty() {
        args.push("-Dlss".into());
        args.push(s.dlss_mode.clone());
    }
    if s.no_frame_gen {
        args.push("-NoFrameGen".into());
    } else if s.fsr_frame_gen {
        args.push("-FsrFrameGen".into());
    } else if s.frame_gen != 0 {
        args.push("-FrameGen".into());
        args.push(s.frame_gen.to_string());
    }
    if s.hardware_rt {
        args.push("-HardwareRT".into());
    } else if s.ray_tracing {
        args.push("-RayTracing".into());
    }
    if s.smooth_motion {
        args.push("-SmoothMotion".into());
    }
    if !s.precompile {
        args.push("-NoPrecompile".into());
    } else if s.precompile_all {
        args.push("-PrecompileAll".into());
    }
    if s.series_x && !s.series_s {
        args.push("-SeriesX".into());
    }
    if s.quality {
        args.push("-Quality".into());
    }
    if !s.resolution.is_empty() && !(s.dlss && !s.dlss_mode.is_empty()) {
        args.push("-Resolution".into());
        args.push(s.resolution.clone());
    }
    if !s.aspect.is_empty() {
        args.push("-Aspect".into());
        args.push(s.aspect.clone());
        if !s.present_scale.is_empty() {
            args.push("-PresentScale".into());
            args.push(s.present_scale.clone());
        }
    }
    if !s.adapter.is_empty() {
        args.push("-Adapter".into());
        args.push(s.adapter.clone());
    }
    if s.capture {
        args.push("-Capture".into());
    }
    if s.log {
        args.push("-Log".into());
    }
    args
}

/// The switches of `args`, each with its value (`true` for a flag).
fn switch_values(args: &[String]) -> BTreeMap<String, String> {
    let mut values = BTreeMap::new();
    let is_switch = |a: &str| a.starts_with('-') && a.len() > 1 && a[1..].chars().all(|c| c.is_ascii_alphabetic());
    for (i, arg) in args.iter().enumerate() {
        if !is_switch(arg) {
            continue;
        }
        let next = args.get(i + 1);
        let value = match next {
            Some(n) if !is_switch(n) => n.clone(),
            _ => "true".into(),
        };
        values.insert(arg[1..].to_string(), value);
    }
    values
}

/// The switches of the Play page's "This start" text: split on whitespace, with a
/// double-quoted stretch (PowerShell's way to write a value with spaces) one word, quotes off.
pub fn split_switch_line(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut word = String::new();
    let mut quoted = false;
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            c if c.is_whitespace() && !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            c => word.push(c),
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// The switches whose value changed since the last PLAY (`last` is its `switch_args` as JSON).
pub fn chosen_switches(args: &[String], last: &str) -> Vec<String> {
    let before: Option<Vec<String>> = serde_json::from_str(last).ok();
    let Some(before) = before else {
        return Vec::new();
    };
    let now = switch_values(args);
    let then = switch_values(&before);
    let mut keys: Vec<&String> = now.keys().chain(then.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|k| now.get(*k) != then.get(*k))
        .cloned()
        .collect()
}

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
        let valid_name = name.starts_with("LEONIDA_")
            && (1..=64).contains(&(name.len() - "LEONIDA_".len()))
            && name["LEONIDA_".len()..]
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

/// What PLAY passes to `-More`.
pub fn extra_variables(s: &Settings, extra: &[(&str, String)]) -> Vec<(String, String)> {
    let mut values: Vec<(String, String)> = Vec::new();
    let mut put = |key: &str, value: String| {
        if let Some(slot) = values.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value;
        } else {
            values.push((key.to_string(), value));
        }
    };
    if !s.fg_limit.is_empty() {
        put("LEONIDA_FG_LIMIT_FPS", s.fg_limit.clone());
    }
    if !s.kbm_binds.trim().is_empty() {
        put("LEONIDA_KBM_BINDS", s.kbm_binds.trim().to_string());
    }
    for (name, value) in parse_advanced(&s.advanced).0 {
        put(&name, value);
    }
    if s.dred {
        put("LEONIDA_D3D12_DRED", "1".into());
    }
    for (name, value) in extra {
        put(name, value.clone());
    }
    values
}

/// `text` as a single-quoted PowerShell string.
pub fn ps_quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('\'');
    for c in text.chars() {
        match c {
            '\'' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}' => {
                out.push(c);
                out.push(c);
            }
            _ => out.push(c),
        }
    }
    out.push('\'');
    out
}

/// The command PLAY runs.
pub fn play_command(
    s: &Settings,
    repo: &Path,
    chosen: Option<&[String]>,
    extra: &[(&str, String)],
    mask: &[String],
    switches: &[String],
) -> Result<Vec<String>, String> {
    let game = s.game_dir.trim();
    if game.is_empty() {
        return Err("Choose the game folder in Settings first.".into());
    }
    let script = repo.join("scripts").join("play-d3d12.ps1");
    let mut args: Vec<String> = vec!["-Game".into(), game.to_string()];
    if !s.data_dir.trim().is_empty() {
        args.push("-Data".into());
        args.push(s.data_dir.trim().to_string());
    }
    if let Some(chosen) = chosen {
        args.push("-Chosen".into());
        args.push(if chosen.is_empty() {
            "none".into()
        } else {
            chosen.join(",")
        });
    }
    if !mask.is_empty() {
        args.push("-CardMask".into());
        args.push(mask.join(","));
    }
    args.extend(switches.iter().cloned());

    let mut command = vec![
        "powershell".to_string(),
        "-NoProfile".into(),
        "-ExecutionPolicy".into(),
        "Bypass".into(),
    ];
    let more = extra_variables(s, extra);
    if more.is_empty() {
        command.push("-File".into());
        command.push(script.to_string_lossy().into_owned());
        command.extend(args);
        return Ok(command);
    }
    let words: Vec<String> = args
        .iter()
        .map(|a| {
            let plain = a.starts_with('-')
                && a.len() > 1
                && a[1..].chars().all(|c| c.is_ascii_alphabetic());
            if plain {
                a.clone()
            } else {
                ps_quote(a)
            }
        })
        .collect();
    let table: Vec<String> = more
        .iter()
        .map(|(k, v)| format!("{k}={}", ps_quote(v)))
        .collect();
    command.push("-Command".into());
    command.push(format!(
        "& {} {} -More @{{{};}}; exit $LASTEXITCODE",
        ps_quote(&script.to_string_lossy()),
        words.join(" "),
        table.join("; ")
    ));
    Ok(command)
}

/// The command of a Tools button.
pub fn tool_command(name: &str, repo: &Path) -> Result<Vec<String>, String> {
    let runtime = repo.join("d3d12");
    let cmd = |path: std::path::PathBuf, extra: &[&str]| -> Vec<String> {
        let mut v = vec!["cmd".to_string(), "/c".into(), path.to_string_lossy().into_owned()];
        v.extend(extra.iter().map(|s| s.to_string()));
        v
    };
    let ps = |path: std::path::PathBuf| -> Vec<String> {
        vec![
            "powershell".into(),
            "-NoProfile".into(),
            "-ExecutionPolicy".into(),
            "Bypass".into(),
            "-File".into(),
            path.to_string_lossy().into_owned(),
        ]
    };
    Ok(match name {
        "get_dlss" => cmd(runtime.join("Get-NVIDIA-DLSS.cmd"), &[]),
        "get_fidelityfx" => ps(runtime.join("scripts").join("get-amd-fidelityfx.ps1")),
        "build" => ps(runtime.join("scripts").join("build-nvidia.ps1")),
        "optiscaler_on" => cmd(repo.join("Enable-OptiScaler.cmd"), &["quiet"]),
        "optiscaler_off" => cmd(repo.join("Disable-OptiScaler.cmd"), &["quiet"]),
        "precompile_all" => cmd(repo.join("PRECOMPILE.cmd"), &[]),
        "gpu_timeout" => cmd(repo.join("GPU-Timeout.cmd"), &[]),
        "update" => vec![
            "powershell".into(),
            "-NoProfile".into(),
            "-ExecutionPolicy".into(),
            "Bypass".into(),
            "-Command".into(),
            update_script(repo),
        ],
        other => return Err(format!("unknown tool {other}")),
    })
}

/// `git pull --ff-only`, then `build-nvidia.ps1` when `d3d12/` moved: what the Tk launcher's `--update` does.
fn update_script(repo: &Path) -> String {
    let at = ps_quote(&repo.to_string_lossy());
    let build = ps_quote(&repo.join("d3d12").join("scripts").join("build-nvidia.ps1").to_string_lossy());
    format!(
        "$before = (git -C {at} rev-parse HEAD); \
         git -C {at} pull --ff-only; \
         if ($LASTEXITCODE -ne 0) {{ exit $LASTEXITCODE }}; \
         $after = (git -C {at} rev-parse HEAD); \
         if ($before -ne $after) {{ \
             $changed = git -C {at} diff --name-only $before $after -- d3d12; \
             if ($changed) {{ & {build}; exit $LASTEXITCODE }} \
         }}"
    )
}

/// The runtime's shader cache for PLAY: Advanced's `LEONIDA_CACHE_DIR` (relative to `d3d12/`), else `<data>/cache-2`.
pub fn cache_dir(s: &Settings, repo: &Path) -> std::path::PathBuf {
    if let Some((_, value)) = parse_advanced(&s.advanced)
        .0
        .iter()
        .find(|(name, _)| name == "LEONIDA_CACHE_DIR")
    {
        let value = value.trim();
        if !value.is_empty() {
            return repo.join("d3d12").join(value);
        }
    }
    s.data_root().join("cache-2")
}

fn inside(path: &Path, folder: &Path) -> bool {
    let resolve = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let a = resolve(path);
    let b = resolve(folder);
    a == b || a.starts_with(&b)
}

/// Why `path` must not be deleted as the shader cache, if it must not.
pub fn cache_problem(path: &Path, s: &Settings, repo: &Path) -> Option<String> {
    let full = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    if full.parent().is_none() {
        return Some(format!("{} is a drive's root.", full.display()));
    }
    let home = dirs::home_dir().unwrap_or_default();
    let game = PathBuf::from(s.game_dir.trim());
    let data = s.data_root();
    let guarded: [(std::path::PathBuf, bool); 5] = [
        (home, false),
        (repo.to_path_buf(), true),
        (game, true),
        (data.join("data"), true),
        (data.clone(), false),
    ];
    for (folder, both_ways) in guarded {
        if folder.as_os_str().is_empty() {
            continue;
        }
        if inside(&folder, &full) || (both_ways && inside(&full, &folder)) {
            return Some(format!(
                "{} holds or is inside {}: it is not deleted. Clear it by hand if you are sure.",
                full.display(),
                folder.display()
            ));
        }
    }
    None
}

/// Deletes the shader cache; the next start makes it again.
pub fn clear_cache(s: &Settings, repo: &Path) -> Result<String, String> {
    if game_running() {
        return Err("Close the game first: its cache is in use.".into());
    }
    let path = cache_dir(s, repo);
    if let Some(problem) = cache_problem(&path, s, repo) {
        return Err(problem);
    }
    if !path.is_dir() {
        return Ok("The shader cache is already empty.".into());
    }
    std::fs::remove_dir_all(&path).map_err(|e| format!("The shader cache could not be deleted: {e}"))?;
    Ok("Shader cache deleted. The next start makes it again, which takes a while.".into())
}

pub fn folder_size(path: &Path) -> u64 {
    let mut total = 0;
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    for entry in entries.flatten() {
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if meta.is_dir() {
            total += folder_size(&entry.path());
        } else {
            total += meta.len();
        }
    }
    total
}

/// Whether a runtime process is running, started here or not.
pub fn game_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let Ok(out) = std::process::Command::new("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&out.stdout).to_lowercase();
        text.contains("\"leonida.exe\"") || text.contains("\"leonida_sm.exe\"")
    }
    #[cfg(not(windows))]
    {
        false
    }
}

/// The state shown after a line of output.
pub fn state_for_line(state: &str, line: &str) -> String {
    let text = line.trim();
    if text == "Preparing previously recorded pipelines before play..." {
        return "Preparing pipelines".into();
    }
    if text == "Starting game..." {
        return "Starting game".into();
    }
    if state == "Starting game" && text.starts_with("title ") {
        return "Running".into();
    }
    if text.contains("Building the layer") || text.starts_with("Compiling ") {
        return "Building the runtime".into();
    }
    if text.contains("Precompiling") {
        return "Preparing shaders".into();
    }
    if state == "Preparing shaders" && !text.is_empty() && !line.starts_with(' ') {
        return "Running".into();
    }
    if text.starts_with("Series ") && text.contains("F1 in the game") && state != "Starting" {
        return "Running".into();
    }
    state.to_string()
}

/// What "Copy my info" puts on the clipboard.
pub fn info_text(s: &Settings, version: &str) -> String {
    let mut out = String::new();
    out.push_str(&format!("Victoria {version}\n"));
    out.push_str(&format!(
        "Profile: {}\n",
        if s.series_s { "Series S" } else { "Series X" }
    ));
    out.push_str(&format!("DLSS: {}\n", if s.dlss { "on" } else { "off" }));
    if !s.dlss_mode.is_empty() {
        out.push_str(&format!("DLSS mode: {}\n", s.dlss_mode));
    }
    out.push_str(&format!(
        "Frame generation: {}\n",
        if s.no_frame_gen {
            "off"
        } else if s.fsr_frame_gen {
            "FSR 3"
        } else {
            "DLSS"
        }
    ));
    if s.frame_gen != 0 {
        out.push_str(&format!("Multiplier: {}x\n", s.frame_gen));
    }
    out.push_str(&format!(
        "Ray tracing: {}\n",
        if s.hardware_rt { "hardware" } else if s.ray_tracing { "software" } else { "off" }
    ));
    out.push_str(&format!(
        "Precompile: {}\n",
        if !s.precompile {
            "off"
        } else if s.precompile_all {
            "every pipeline"
        } else {
            "used pipelines"
        }
    ));
    if !s.resolution.is_empty() {
        out.push_str(&format!("Resolution: {}\n", s.resolution));
    }
    if !s.aspect.is_empty() {
        out.push_str(&format!("Window shape: {}\n", s.aspect));
    }
    if !s.adapter.is_empty() {
        out.push_str(&format!("Card: {}\n", s.adapter));
    }
    if !s.fg_limit.is_empty() {
        out.push_str(&format!("Frame limit: {}\n", s.fg_limit));
    }
    if !s.advanced.is_empty() {
        out.push_str(&format!("Advanced: {}\n", s.advanced));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn current() -> Settings {
        Settings {
            game_dir: "D:\\XBXD\\GTA6".into(),
            series_s: true,
            fsr_frame_gen: true,
            log: true,
            ..Settings::default()
        }
    }

    #[test]
    fn switches_of_the_current_config() {
        assert_eq!(switch_args(&current()), ["-SeriesS", "-FsrFrameGen", "-Log"]);
    }

    #[test]
    fn the_start_line_splits_with_quoted_values() {
        assert_eq!(
            split_switch_line("-SeriesS -Dlss \"1920 1080\" -Log  "),
            ["-SeriesS", "-Dlss", "1920 1080", "-Log"]
        );
        assert!(split_switch_line("   ").is_empty());
    }

    #[test]
    fn a_changed_switch_is_chosen() {
        let last = serde_json::to_string(&switch_args(&current())).unwrap();
        assert!(chosen_switches(&switch_args(&current()), &last).is_empty());
        let mut changed = current();
        changed.no_frame_gen = true;
        assert_eq!(
            chosen_switches(&switch_args(&changed), &last),
            ["FsrFrameGen", "NoFrameGen"]
        );
    }

    #[test]
    fn play_passes_the_file_when_there_is_nothing_more() {
        let command =
            play_command(&current(), Path::new("C:\\repo"), Some(&[]), &[], &[], &switch_args(&current())).unwrap();
        assert_eq!(
            command,
            [
                "powershell",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                "C:\\repo\\scripts\\play-d3d12.ps1",
                "-Game",
                "D:\\XBXD\\GTA6",
                "-Chosen",
                "none",
                "-SeriesS",
                "-FsrFrameGen",
                "-Log",
            ]
        );
    }

    #[test]
    fn more_turns_the_play_command_into_a_script_block() {
        let mut settings = current();
        settings.advanced = "LEONIDA_FOO='bar'; nope".into();
        let command =
            play_command(&settings, Path::new("C:\\repo"), Some(&[]), &[], &[], &switch_args(&settings)).unwrap();
        assert_eq!(command[4], "-Command");
        assert!(command[5].contains("-More @{LEONIDA_FOO='bar';};"));
        assert!(command[5].starts_with("& 'C:\\repo\\scripts\\play-d3d12.ps1'"));
    }

    #[test]
    fn advanced_options_need_a_leonida_name() {
        let (good, wrong) = parse_advanced("LEONIDA_A=1; LEONIDA_=2; LEONIDA_B=\"x\"y; OTHER=3");
        assert_eq!(good, [("LEONIDA_A".to_string(), "1".to_string())]);
        assert_eq!(wrong, ["LEONIDA_=2", "LEONIDA_B=\"x\"y", "OTHER=3"]);
    }

    #[test]
    fn the_cache_is_under_the_data_folder() {
        let settings = Settings::default();
        let path = cache_dir(&settings, Path::new("C:\\repo"));
        assert!(path.ends_with("cache-2"));
        assert!(path.starts_with(settings.data_root()));
    }
}

/// Environment variable that tells the runtime to keep the preload's windows hidden.
pub const PRELOAD_HIDE_ENV: &str = "LARP_PRELOAD_HIDE_WINDOW";

/// What one runtime preload progress line says: `preload        made of total pipelines (percent%)`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PreloadProgress {
    pub made: u64,
    pub total: u64,
    pub percent: u32,
}

/// Reads a runtime preload progress line; other lines give `None`.
pub fn preload_progress(line: &str) -> Option<PreloadProgress> {
    let rest = line.trim_start().strip_prefix("preload")?;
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
        .unwrap_or_else(|| if total > 0 { (made * 100 / total) as u32 } else { 0 });
    Some(PreloadProgress { made, total, percent })
}

/// Starts the common LARP wrapper with separately quoted arguments.
fn larp_command(settings: &Settings, repo: &Path, diagnostic: bool, preload: bool) -> Vec<String> {
    let mut args = vec![
        "powershell".into(), "-NoProfile".into(), "-ExecutionPolicy".into(), "Bypass".into(), "-File".into(),
        repo.join("scripts").join("play-larp.ps1").to_string_lossy().into_owned(),
        "-Game".into(), settings.game_dir.trim().into(),
        "-Data".into(), crate::settings::larp_data_root().to_string_lossy().into_owned(),
    ];
    if settings.series_s { args.push("-SeriesS".into()); }
    // The launcher runs the preload itself first, so the playable launch never preloads again.
    if preload { args.push("-PreloadOnly".into()); } else { args.push("-SkipPreload".into()); }
    if !preload && settings.skip_intro { args.push("-SkipIntro".into()); }
    if settings.use_eight_pipeline_workers { args.extend(["-PipelineWorkers".into(), "8".into()]); }
    // Launch flags are only for the old switches. Frame rate, frame generation, MFG unlocker and
    // every other F10 option live in the runtime's own settings.ini/menu_style.ini instead so the
    // in-game F10 menu can still change them while playing.
    if diagnostic { args.push("-Diagnostic".into()); }
    // F10 options are written to the runtime's settings.ini/menu_style.ini by Settings::save.
    // Passing them as -More environment variables would make the in-game F10 menu show them as
    // fixed by environment and stop the player changing them live, so the launcher leaves F10
    // editable and only the old command-line flags remain here.
    args
}

/// The playable game launch: the launcher already warmed pipelines in its own preload job.
pub fn larp_play_command(settings: &Settings, repo: &Path, diagnostic: bool) -> Vec<String> {
    larp_command(settings, repo, diagnostic, false)
}

/// The hidden preload job that warms shaders and pipelines inside the launcher before PLAY.
pub fn larp_preload_command(settings: &Settings, repo: &Path, diagnostic: bool) -> Vec<String> {
    larp_command(settings, repo, diagnostic, true)
}

/// Mip cache size the temporary A/B switch asks for. It is lower than the runtime's default.
pub const AB_KEPT_MIPS_MB: &str = "256";

/// Environment for the temporary A/B switches. They go to the playable launch (PowerShell
/// inherits them into the runtime) so in-game settings and F10 stay untouched. All are on by
/// default; turn one off in Settings and relaunch to compare with F9.
pub fn runtime_ab_env(settings: &Settings) -> Vec<(String, String)> {
    let mut env = Vec::new();
    if settings.ab_alias_share {
        env.push(("LARP_ALIAS_SHARE".into(), "1".into()));
    }
    if settings.ab_pack_copies {
        env.push(("LARP_PACK_COPIES".into(), "1".into()));
    }
    if settings.ab_kept_mips {
        env.push(("LARP_KEPT_MIPS_MB".into(), AB_KEPT_MIPS_MB.into()));
    }
    if settings.ab_driver_cache_trim {
        env.push(("LARP_DRIVER_CACHE_TRIM".into(), "1".into()));
    }
    if settings.ab_record_priority {
        env.push(("LARP_OPT_RECORD_PRIORITY".into(), "ab".into()));
    }
    env
}

#[cfg(test)]
mod larp_launcher_tests {
    use super::*;

    #[test]
    fn preload_status_is_held_until_the_playable_launch() {
        let preparing = state_for_line("Starting", "Preparing previously recorded pipelines before play...");
        assert_eq!(preparing, "Preparing pipelines");
        assert_eq!(state_for_line(&preparing, "pipelines: 100 compiled"), preparing);
        assert_eq!(state_for_line(&preparing, "title          00000001"), preparing);
        assert_eq!(state_for_line(&preparing, "Starting game..."), "Starting game");
        assert_eq!(state_for_line("Starting game", "title          00000001"), "Running");
    }

    #[test]
    fn the_playable_launch_always_skips_the_wrappers_preload() {
        let on = Settings::default();
        assert!(larp_play_command(&on, Path::new("Victoria"), false).iter().any(|s| s == "-SkipPreload"));
        let off = Settings { precompile: false, ..on };
        assert!(larp_play_command(&off, Path::new("Victoria"), false).iter().any(|s| s == "-SkipPreload"));
    }

    #[test]
    fn preload_command_only_runs_the_preload() {
        let settings = Settings { game_dir: "C:\\game".into(), ..Default::default() };
        let args = larp_preload_command(&settings, Path::new("Victoria"), false);
        assert!(args.iter().any(|a| a == "-PreloadOnly"));
        assert!(!args.iter().any(|a| a == "-SkipPreload"));
        assert!(!args.iter().any(|a| a == "-SkipIntro"));
    }

    #[test]
    fn preload_progress_reads_the_runtime_lines() {
        let p = preload_progress("preload        12345 of 89000 pipelines (13%)").unwrap();
        assert_eq!(p, PreloadProgress { made: 12345, total: 89000, percent: 13 });
        assert!(preload_progress("title          7952987A").is_none());
        assert!(preload_progress("pipelines: preload done, leaving").is_none());
        assert!(preload_progress("preloaded").is_none());
    }

    #[test]
    fn play_uses_larp_and_keeps_paths_as_single_arguments() {
        let repo = Path::new("Victoria folder");
        let game = r"D:\Player's games\Xbox title";
        let settings = Settings { game_dir: game.into(), series_s: true, ..Default::default() };
        let args = larp_play_command(&settings, repo, true);
        assert_eq!(args[5], repo.join("scripts").join("play-larp.ps1").to_string_lossy());
        assert_eq!(&args[6..8], &["-Game", game]);
        assert_eq!(&args[10..], &["-SeriesS", "-SkipPreload", "-SkipIntro", "-Diagnostic"]);
        assert!(!args.iter().any(|arg| arg.contains("leonida")));
    }

    #[test]
    fn runtime_ab_switches_are_all_on_by_default() {
        let env = runtime_ab_env(&Settings::default());
        let expected = vec![
            ("LARP_ALIAS_SHARE".to_string(), "1".to_string()),
            ("LARP_PACK_COPIES".to_string(), "1".to_string()),
            ("LARP_KEPT_MIPS_MB".to_string(), AB_KEPT_MIPS_MB.to_string()),
            ("LARP_DRIVER_CACHE_TRIM".to_string(), "1".to_string()),
            ("LARP_OPT_RECORD_PRIORITY".to_string(), "ab".to_string()),
        ];
        assert_eq!(env, expected);
    }

    #[test]
    fn turning_an_ab_switch_off_drops_only_its_variable() {
        let settings = Settings {
            ab_alias_share: false,
            ab_kept_mips: false,
            ab_record_priority: false,
            ..Default::default()
        };
        let env = runtime_ab_env(&settings);
        assert_eq!(env.len(), 2);
        assert!(env.iter().any(|(k, v)| k == "LARP_PACK_COPIES" && v == "1"));
        assert!(env.iter().any(|(k, v)| k == "LARP_DRIVER_CACHE_TRIM" && v == "1"));
    }

    #[test]
    fn startup_preferences_can_keep_the_intro_and_limit_workers() {
        let settings = Settings { skip_intro: false, use_eight_pipeline_workers: true, ..Default::default() };
        let args = larp_play_command(&settings, Path::new("Victoria"), false);
        assert_eq!(&args[10..], &["-SkipPreload", "-PipelineWorkers", "8"]);
    }
}
