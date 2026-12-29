// SPDX-License-Identifier: GPL-3.0-or-later

//! Everything the Mods page manages:
//!
//! * `mods/*/mod.json`: the Lua/archetype mods and the switch that turns one on or off.
//! * Native `.dll` / `.asi` files in Mandy's native mod folders (bench `mods`,
//!   `%LOCALAPPDATA%\Victoria\mods`), in the order the runtime loads them.
//! * VISE beside `victoria.exe` in the bench root: the entry proxy (`xinput1_4.dll`), its `vise.ini`
//!   folders, plugins and scripts.
//!
//! Nothing here executes a mod or a DLL. Toggles are plain, no-overwrite renames.

use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "mod.json";

/// Where VISE can be obtained. Nothing here downloads or installs it.
pub const VISE_URL: &str = "https://github.com/letilav0/VISE";
/// VISE's core library beside the runner executable.
pub const VISE_CORE: &str = "vise_core.dll";
const PROXY: &str = "xinput1_4.dll";
const PROXY_OFF: &str = "xinput1_4.dll.off";
const PROXY_DISABLED: &str = "xinput1_4.dll.disabled";
const VISE_INI_LIMIT: u64 = 256 * 1024;
const PROXY_READ_LIMIT: u64 = 16 * 1024 * 1024;

/// The folder VISE runs from. Windows resolves the `xinput1_4.dll` proxy from the folder of the
/// executable that imports XInput: in this bench that is the root `victoria.exe`, so VISE's files
/// sit in the bench root beside it, not under `bin/`.
pub fn vise_dir(repo: &Path) -> PathBuf {
    repo.to_path_buf()
}

#[derive(Clone, Debug)]
pub struct ModRow {
    pub folder: String,
    pub name: String,
    pub enabled: bool,
    pub swaps: usize,
    pub path: PathBuf,
}

fn manifest_text(path: &Path) -> Result<String, String> {
    let raw = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let raw = raw.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&raw);
    if raw.len() >= 2 && (raw.starts_with(&[0xff, 0xfe]) || raw.starts_with(&[0xfe, 0xff]) || raw[..2].contains(&0)) {
        return Err("mod.json is UTF-16; save it as UTF-8".into());
    }
    String::from_utf8(raw.to_vec()).map_err(|e| format!("mod.json is not UTF-8 ({e})"))
}

pub fn list(mods_dir: &Path) -> (Vec<ModRow>, Vec<String>) {
    let mut rows = Vec::new();
    let mut errors = Vec::new();
    let Ok(entries) = fs::read_dir(mods_dir) else {
        return (rows, errors);
    };
    let mut folders: Vec<PathBuf> = entries.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    folders.sort();
    for folder in folders {
        if !folder.is_dir() {
            continue;
        }
        let manifest = folder.join(MANIFEST);
        if !manifest.is_file() {
            continue;
        }
        let label = folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match read(&manifest, &label) {
            Ok(row) => rows.push(row),
            Err(why) => errors.push(format!("{label}: {why}")),
        }
    }
    (rows, errors)
}

fn read(path: &Path, folder: &str) -> Result<ModRow, String> {
    let text = manifest_text(path)?;
    let value: Value = serde_json::from_str(&text).map_err(|e| format!("mod.json is not valid JSON ({e})"))?;
    let Some(object) = value.as_object() else {
        return Err("mod.json is not a JSON object".into());
    };
    let name = object
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(folder)
        .to_string();
    let enabled = match object.get("enabled") {
        None => true,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err("\"enabled\" must be true or false".into()),
    };
    let swaps = object
        .get("archetype_swaps")
        .and_then(Value::as_array)
        .map(Vec::len)
        .unwrap_or(0);
    Ok(ModRow {
        folder: folder.to_string(),
        name,
        enabled,
        swaps,
        path: path.to_path_buf(),
    })
}

pub fn set_enabled(path: &Path, enabled: bool) -> Result<(), String> {
    let text = manifest_text(path)?;
    let mut value: Value =
        serde_json::from_str(&text).map_err(|e| format!("cannot update {}: {e}", path.display()))?;
    let Some(object) = value.as_object_mut() else {
        return Err(format!("{} is not a JSON object", path.display()));
    };
    object.insert("enabled".into(), Value::Bool(enabled));
    let mut out = serde_json::to_string_pretty(&value).map_err(|e| e.to_string())?;
    out.push('\n');
    fs::write(path, out).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

// ---------------------------------------------------------------------------
// Native mods
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeKind {
    Dll,
    Asi,
}

impl NativeKind {
    pub fn label(self) -> &'static str {
        match self {
            NativeKind::Dll => "DLL",
            NativeKind::Asi => "ASI",
        }
    }
    fn from_name(name: &str) -> Option<Self> {
        if ext_is(name, "dll") {
            Some(NativeKind::Dll)
        } else if ext_is(name, "asi") {
            Some(NativeKind::Asi)
        } else {
            None
        }
    }
}

/// One folder the runtime (or the launcher's custom setting) reads native mods from.
#[derive(Clone, Debug)]
pub struct NativeFolder {
    pub path: PathBuf,
    pub label: &'static str,
}

/// One native `.dll` or `.asi` file, enabled or parked with a `.off` / `.disabled` suffix.
#[derive(Clone, Debug)]
pub struct NativeMod {
    /// The logical file name, without a disabled suffix: `MenyooDX12.dll`, `ViceHook.dll`, ...
    pub name: String,
    pub kind: NativeKind,
    /// The file as it currently sits on disk (may end in `.off` or `.disabled`).
    pub path: PathBuf,
    pub folder: PathBuf,
    pub enabled: bool,
    pub size: u64,
    /// Another copy of the same logical name exists in this same folder.
    pub conflict: bool,
    /// An enabled copy of the same logical name was already found in an earlier folder.
    pub shadowed: bool,
    /// Enabled `.asi` in the same folder as a non-shadowed enabled `ViceHook.dll`.
    pub via_vice_hook: bool,
}

#[derive(Clone, Debug, Default)]
pub struct NativeScan {
    pub folders: Vec<NativeFolder>,
    pub mods: Vec<NativeMod>,
    pub warnings: Vec<String>,
}

fn ext_is(name: &str, ext: &str) -> bool {
    Path::new(name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// Strips one `.off` / `.disabled` parking suffix. The runtime only loads files whose real
/// extension is `.dll` or `.asi`, so a parked file is still recognised here.
fn loaded_name(name: &str) -> (&str, bool) {
    match name.rsplit_once('.') {
        Some((base, suffix))
            if suffix.eq_ignore_ascii_case("off") || suffix.eq_ignore_ascii_case("disabled") =>
        {
            (base, false)
        }
        _ => (name, true),
    }
}

fn is_reserved_device(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or(name).trim_end_matches(' ').to_ascii_uppercase();
    matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || matches!(
            stem.as_bytes(),
            [b'C' | b'c', b'O' | b'o', b'M' | b'm', b'1'..=b'9']
                | [b'L' | b'l', b'P' | b'p', b'T' | b't', b'1'..=b'9']
        )
}

/// A single file or folder name that cannot leave the directory it is joined to.
fn safe_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.ends_with('.')
        && !name.ends_with(' ')
        && !name.chars().any(|c| {
            c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        })
        && !is_reserved_device(name)
}

fn same_path(a: &Path, b: &Path) -> bool {
    if a == b {
        return true;
    }
    let norm = |p: &Path| {
        p.to_string_lossy()
            .replace('/', "\\")
            .trim_end_matches('\\')
            .to_lowercase()
    };
    norm(a) == norm(b)
}

fn local_mods_dir() -> Option<PathBuf> {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(dirs::data_local_dir)?;
    Some(base.join("Victoria").join("mods"))
}

/// The native mod folders in Mandy's load order: the bench's `mods` folder, then
/// `%LOCALAPPDATA%\Victoria\mods`. (Mandy also checks its executable folder's `mods`; in the
/// bench that is the same `mods` folder or the build output's, which has no source mods.)
pub fn native_folders(repo: &Path, _custom: Option<&Path>) -> Vec<NativeFolder> {
    let mut folders = vec![NativeFolder { path: repo.join("mods"), label: "Install mods" }];
    if let Some(local) = local_mods_dir()
        && !folders.iter().any(|f| same_path(&f.path, &local))
    {
        folders.push(NativeFolder { path: local, label: "Local app data" });
    }
    folders
}

struct RawItem {
    name: String,
    path: PathBuf,
    enabled: bool,
    size: u64,
    conflict: bool,
}

fn scan_native_folder(folder: &Path) -> Result<Vec<RawItem>, String> {
    if !folder.exists() {
        return Ok(Vec::new());
    }
    if !folder.is_dir() {
        return Err(format!("{} is not a folder", folder.display()));
    }
    let entries = fs::read_dir(folder).map_err(|e| format!("cannot read folder: {e}"))?;
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let Ok(file) = entry.file_name().into_string() else { continue };
        let (name, enabled) = loaded_name(&file);
        if !safe_name(name) {
            continue;
        }
        let Some(_kind) = NativeKind::from_name(name) else { continue };
        let path = entry.path();
        let Ok(meta) = fs::metadata(&path) else { continue };
        if !meta.is_file() {
            continue;
        }
        *counts.entry(name.to_ascii_lowercase()).or_insert(0) += 1;
        items.push(RawItem {
            name: name.to_string(),
            path,
            enabled,
            size: meta.len(),
            conflict: false,
        });
    }
    for item in &mut items {
        item.conflict = counts.get(&item.name.to_ascii_lowercase()).copied().unwrap_or(0) > 1;
    }
    items.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(items)
}

fn scan_native_in(folders: Vec<NativeFolder>) -> NativeScan {
    let mut scan = NativeScan { folders, mods: Vec::new(), warnings: Vec::new() };
    let mut seen: HashSet<String> = HashSet::new();
    for folder in &scan.folders {
        let items = match scan_native_folder(&folder.path) {
            Ok(items) => items,
            Err(e) => {
                scan.warnings.push(format!("{}: {e}", folder.path.display()));
                continue;
            }
        };
        // Mirrors the runtime: an `.asi` beside a loaded ViceHook.dll is left for ViceHook to load.
        // A ViceHook.dll shadowed by an earlier folder is not the loaded host.
        let host = !seen.contains("vicehook.dll")
            && items
                .iter()
                .any(|item| item.enabled && item.name.eq_ignore_ascii_case("vicehook.dll"));
        for item in items {
            let kind = NativeKind::from_name(&item.name).expect("native scan filters extensions");
            let shadowed = item.enabled && !seen.insert(item.name.to_ascii_lowercase());
            scan.mods.push(NativeMod {
                name: item.name,
                kind,
                path: item.path,
                folder: folder.path.clone(),
                enabled: item.enabled,
                size: item.size,
                conflict: item.conflict,
                shadowed,
                via_vice_hook: host && kind == NativeKind::Asi && item.enabled && !shadowed,
            });
        }
    }
    scan
}

/// Scans every native mod folder in runtime load order. `custom` is `settings.mods_dir` when set.
pub fn scan_native(repo: &Path, custom: Option<&Path>) -> NativeScan {
    scan_native_in(native_folders(repo, custom))
}

/// Enables or disables a native mod with a no-overwrite rename to `name` or `name.disabled`.
pub fn set_native_enabled(item: &NativeMod, enabled: bool) -> Result<PathBuf, String> {
    if item.conflict {
        return Err("Multiple copies of this mod exist in the same folder. Resolve the conflict first.".into());
    }
    if item.enabled == enabled {
        return Err("Mod state changed. Refresh and try again.".into());
    }
    if !safe_name(&item.name) || NativeKind::from_name(&item.name).is_none() {
        return Err("Invalid native mod name.".into());
    }
    let Some(folder) = item.path.parent() else {
        return Err("Mod has no folder.".into());
    };
    if !same_path(folder, &item.folder) {
        return Err("Mod is not in its managed folder.".into());
    }
    let actual = item.path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let (base, active) = loaded_name(actual);
    if base != item.name || active != item.enabled {
        return Err("Mod state changed. Refresh and try again.".into());
    }
    let target = folder.join(if enabled {
        item.name.clone()
    } else {
        format!("{}.disabled", item.name)
    });
    if target.parent() != Some(folder) {
        return Err("Mod name points outside its folder.".into());
    }
    move_file(&item.path, &target)?;
    Ok(target)
}

// ---------------------------------------------------------------------------
// File moves and VISE
// ---------------------------------------------------------------------------

fn read_limited(path: &Path, limit: u64) -> Result<Option<Vec<u8>>, String> {
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    if !meta.is_file() {
        return Err(format!("{} is not a file", path.display()));
    }
    if meta.len() > limit {
        return Err(format!("{} is too large", path.display()));
    }
    let bytes = fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    if bytes.len() as u64 > limit {
        return Err(format!("{} is too large", path.display()));
    }
    Ok(Some(bytes))
}

#[cfg(windows)]
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(from: *const u16, to: *const u16, flags: u32) -> i32;
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let (from, to) = (wide(from), wide(to));
    // SAFETY: both buffers are live and NUL-terminated. Zero flags disallow replacement.
    if unsafe { MoveFileExW(from.as_ptr(), to.as_ptr(), 0) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(not(windows))]
fn rename_new(from: &Path, to: &Path) -> io::Result<()> {
    if to.exists() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    fs::rename(from, to)
}

fn move_file(from: &Path, to: &Path) -> Result<(), String> {
    let meta = fs::metadata(from).map_err(|_| "File disappeared. Refresh and try again.".to_string())?;
    if !meta.is_file() {
        return Err("File disappeared. Refresh and try again.".into());
    }
    let Some(parent) = to.parent() else {
        return Err("Target has no folder.".into());
    };
    if !parent.is_dir() {
        return Err(format!("Folder disappeared: {}", parent.display()));
    }
    if to.exists() {
        return Err(format!("{} already exists.", to.display()));
    }
    rename_new(from, to).map_err(|e| {
        format!(
            "Moving {} to {}: {e}. Close the game and refresh.",
            from.display(),
            to.display()
        )
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViseItemKind {
    Plugin,
    Script,
}

impl ViseItemKind {
    pub fn label(self) -> &'static str {
        match self {
            ViseItemKind::Plugin => "Plugin",
            ViseItemKind::Script => "Script",
        }
    }
    fn ext(self) -> &'static str {
        match self {
            ViseItemKind::Plugin => "asi",
            ViseItemKind::Script => "luau",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ViseItem {
    /// Logical file name including extension, without a disabled suffix.
    pub name: String,
    pub enabled: bool,
    /// Current path: in the folder, or in its `.disabled/` subfolder, possibly with a suffix.
    pub path: PathBuf,
    pub size: u64,
    /// Another copy of the same item (active or parked) exists.
    pub conflict: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProxyState {
    Enabled,
    Disabled,
    Conflict,
    Missing,
    Unverified,
}

#[derive(Clone, Debug)]
pub struct ViseConfig {
    pub plugins_dir: PathBuf,
    pub scripts_dir: PathBuf,
    pub watch: bool,
}

#[derive(Clone, Debug)]
pub struct ViseInfo {
    /// The runner folder beside `victoria.exe`, where `vise_core.dll` lives.
    pub dir: PathBuf,
    pub proxy: ProxyState,
    pub config: Option<ViseConfig>,
    pub config_error: Option<String>,
    pub plugins: Vec<ViseItem>,
    pub scripts: Vec<ViseItem>,
    pub warnings: Vec<String>,
}

impl ViseInfo {
    pub fn enabled(&self) -> bool {
        self.proxy == ProxyState::Enabled
    }
    pub fn can_toggle(&self) -> bool {
        matches!(self.proxy, ProxyState::Enabled | ProxyState::Disabled)
    }
    pub fn proxy_label(&self) -> &'static str {
        match self.proxy {
            ProxyState::Enabled => "ENABLED",
            ProxyState::Disabled => "DISABLED",
            ProxyState::Conflict => "CONFLICT",
            ProxyState::Missing => "PROXY MISSING",
            ProxyState::Unverified => "PROXY UNVERIFIED",
        }
    }
}

/// A safe relative folder from `vise.ini`, resolved under VISE's folder.
fn relative_vise_dir(root: &Path, value: &str) -> Result<PathBuf, String> {
    let invalid = || format!("Invalid VISE folder in vise.ini: {value}");
    if value.starts_with(['/', '\\']) || value.contains(':') {
        return Err(invalid());
    }
    let mut path = root.to_path_buf();
    let mut parts = 0usize;
    for part in value.split(['/', '\\']) {
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".."
            || !safe_name(part)
            || part.eq_ignore_ascii_case(".disabled")
        {
            return Err(invalid());
        }
        path.push(part);
        parts += 1;
    }
    if parts == 0 {
        return Err("VISE needs a subfolder in vise.ini.".into());
    }
    Ok(path)
}

/// Parses `vise.ini` the way VISE's core does: UTF-8 with optional BOM, `[sections]` ignored,
/// `;` and `#` start comments. Unsafe folder values are rejected, never redirected to defaults.
pub fn parse_vise_ini(bytes: &[u8], dir: &Path) -> Result<ViseConfig, String> {
    if bytes.contains(&0) {
        return Err("Invalid NUL in vise.ini".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "vise.ini is not UTF-8".to_string())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut plugins = String::from("plugins");
    let mut scripts = String::from("scripts");
    let mut watch = true;
    for raw in text.lines() {
        let line = raw.split([';', '#']).next().unwrap_or_default().trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| "Expected key = value in vise.ini".to_string())?;
        let value = value.trim();
        match key.trim().to_ascii_lowercase().as_str() {
            "plugins_dir" => plugins = value.to_string(),
            "scripts_dir" => scripts = value.to_string(),
            "enable_luau_watch" => {
                watch = match value.to_ascii_lowercase().as_str() {
                    "true" | "1" => true,
                    "false" | "0" => false,
                    _ => return Err("Invalid enable_luau_watch in vise.ini".into()),
                }
            }
            _ => {}
        }
    }
    Ok(ViseConfig {
        plugins_dir: relative_vise_dir(dir, &plugins)?,
        scripts_dir: relative_vise_dir(dir, &scripts)?,
        watch,
    })
}

fn vise_config(dir: &Path) -> Result<ViseConfig, String> {
    let bytes = read_limited(&dir.join("vise.ini"), VISE_INI_LIMIT)?.unwrap_or_default();
    parse_vise_ini(&bytes, dir)
}

/// Identifies the VISE entry proxy without running it: PE `MZ`, the bootstrap export name and the
/// wide no-bootstrap environment flag, as in VISE's `xinput1_4.dll` adapter.
fn verify_proxy(path: &Path) -> Result<(), String> {
    let untouched = || format!("Cannot verify {} as the VISE proxy. It was left untouched.", path.display());
    let bytes = read_limited(path, PROXY_READ_LIMIT).map_err(|_| untouched())?.ok_or_else(untouched)?;
    let bootstrap = b"vise_core_bootstrap\0";
    let flag: Vec<u8> = "VISE_XINPUT_NO_BOOTSTRAP\0"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let ok = bytes.starts_with(b"MZ")
        && bytes.windows(bootstrap.len()).any(|s| s == bootstrap.as_slice())
        && bytes.windows(flag.len()).any(|s| s == flag.as_slice());
    if ok { Ok(()) } else { Err(untouched()) }
}

fn inspect_proxy(dir: &Path) -> (ProxyState, Option<PathBuf>, Vec<String>) {
    let mut found: Vec<(PathBuf, ProxyState)> = Vec::new();
    for (name, state) in [
        (PROXY, ProxyState::Enabled),
        (PROXY_OFF, ProxyState::Disabled),
        (PROXY_DISABLED, ProxyState::Disabled),
    ] {
        let path = dir.join(name);
        if path.exists() {
            found.push((path, state));
        }
    }
    if found.len() > 1 {
        return (
            ProxyState::Conflict,
            None,
            vec!["VISE: multiple xinput1_4 proxy variants are present beside victoria.exe. Resolve the conflict first.".into()],
        );
    }
    let Some((path, state)) = found.pop() else {
        return (
            ProxyState::Missing,
            None,
            vec!["VISE: xinput1_4.dll proxy is missing beside victoria.exe.".into()],
        );
    };
    if let Err(why) = verify_proxy(&path) {
        return (ProxyState::Unverified, Some(path), vec![format!("VISE: {why}")]);
    }
    (state, Some(path), Vec::new())
}

/// Scans one VISE plugin or script folder, including its `.disabled/` subfolder and parked
/// `.off` / `.disabled` files.
fn scan_vise_folder(dir: &Path, kind: ViseItemKind) -> Result<Vec<ViseItem>, String> {
    let mut items = Vec::new();
    let mut counts: HashMap<String, usize> = HashMap::new();
    for parked in [false, true] {
        let folder = if parked { dir.join(".disabled") } else { dir.to_path_buf() };
        if !folder.exists() {
            continue;
        }
        if !folder.is_dir() {
            return Err(format!("{} is not a folder", folder.display()));
        }
        let entries = fs::read_dir(&folder).map_err(|e| format!("cannot read folder: {e}"))?;
        for entry in entries.flatten() {
            let Ok(file) = entry.file_name().into_string() else { continue };
            let (name, active) = loaded_name(&file);
            if parked && !active {
                continue;
            }
            if !safe_name(name) || !ext_is(name, kind.ext()) {
                continue;
            }
            let path = entry.path();
            let Ok(meta) = fs::metadata(&path) else { continue };
            if !meta.is_file() {
                continue;
            }
            *counts.entry(name.to_ascii_lowercase()).or_insert(0) += 1;
            items.push(ViseItem {
                name: name.to_string(),
                enabled: active && !parked,
                path,
                size: meta.len(),
                conflict: false,
            });
        }
    }
    for item in &mut items {
        item.conflict = counts.get(&item.name.to_ascii_lowercase()).copied().unwrap_or(0) > 1;
    }
    items.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.path.cmp(&b.path))
    });
    Ok(items)
}

/// Reads VISE's installation beside `victoria.exe` in the bench root, or `None` when
/// `vise_core.dll` is absent.
pub fn scan_vise(repo: &Path) -> Option<ViseInfo> {
    let dir = vise_dir(repo);
    if !dir.join(VISE_CORE).is_file() {
        return None;
    }
    let (proxy, _proxy_path, mut warnings) = inspect_proxy(&dir);
    let mut config = None;
    let mut config_error = None;
    let mut plugins = Vec::new();
    let mut scripts = Vec::new();
    match vise_config(&dir) {
        Ok(cfg) => {
            match scan_vise_folder(&cfg.plugins_dir, ViseItemKind::Plugin) {
                Ok(items) => plugins = items,
                Err(e) => warnings.push(format!("VISE plugins: {e}")),
            }
            match scan_vise_folder(&cfg.scripts_dir, ViseItemKind::Script) {
                Ok(items) => scripts = items,
                Err(e) => warnings.push(format!("VISE scripts: {e}")),
            }
            config = Some(cfg);
        }
        Err(e) => {
            warnings.push(format!("VISE: {e}"));
            config_error = Some(e);
        }
    }
    Some(ViseInfo { dir, proxy, config, config_error, plugins, scripts, warnings })
}

/// Where VISE plugins and scripts install, when VISE is installed and its `vise.ini` is safe.
pub fn vise_install_dirs(repo: &Path) -> Result<Option<ViseConfig>, String> {
    let dir = vise_dir(repo);
    if !dir.join(VISE_CORE).is_file() {
        return Ok(None);
    }
    Ok(Some(vise_config(&dir)?))
}

/// Enables or disables VISE itself by toggling `xinput1_4.dll` <-> `xinput1_4.dll.off`.
pub fn set_vise_enabled(repo: &Path, enabled: bool) -> Result<(), String> {
    let dir = vise_dir(repo);
    if !dir.join(VISE_CORE).is_file() {
        return Err("VISE is not installed beside victoria.exe.".into());
    }
    let (state, source, warnings) = inspect_proxy(&dir);
    if !matches!(state, ProxyState::Enabled | ProxyState::Disabled) {
        return Err(warnings
            .into_iter()
            .next()
            .unwrap_or_else(|| "The VISE proxy cannot be toggled safely.".into()));
    }
    let source = source.ok_or("VISE proxy is missing.")?;
    let is_enabled = state == ProxyState::Enabled;
    if is_enabled == enabled {
        return Err("VISE state changed. Refresh and try again.".into());
    }
    let target = dir.join(if enabled { PROXY } else { PROXY_OFF });
    move_file(&source, &target)
}

/// Enables or disables one VISE plugin or script by moving it between the folder and its
/// `.disabled/` subfolder.
pub fn set_vise_item_enabled(
    repo: &Path,
    kind: ViseItemKind,
    name: &str,
    enabled: bool,
) -> Result<(), String> {
    let dir = vise_dir(repo);
    if !dir.join(VISE_CORE).is_file() {
        return Err("VISE is not installed beside victoria.exe.".into());
    }
    let cfg = vise_config(&dir)?;
    let folder = match kind {
        ViseItemKind::Plugin => cfg.plugins_dir,
        ViseItemKind::Script => cfg.scripts_dir,
    };
    if !safe_name(name) || !ext_is(name, kind.ext()) {
        return Err(format!("Invalid VISE {} name.", kind.label().to_ascii_lowercase()));
    }
    let item = scan_vise_folder(&folder, kind)?
        .into_iter()
        .find(|i| i.name.eq_ignore_ascii_case(name))
        .ok_or("VISE item no longer listed. Refresh and try again.")?;
    if item.conflict {
        return Err("Multiple copies of this VISE item exist. Resolve the conflict first.".into());
    }
    if item.enabled == enabled {
        return Err("VISE item state changed. Refresh and try again.".into());
    }
    let target = if enabled {
        folder.join(&item.name)
    } else {
        let disabled = folder.join(".disabled");
        if !disabled.exists() {
            fs::create_dir_all(&disabled)
                .map_err(|e| format!("Cannot create {}: {e}", disabled.display()))?;
        }
        if !disabled.is_dir() {
            return Err(format!("{} is not a folder", disabled.display()));
        }
        disabled.join(&item.name)
    };
    let expected_parent = if enabled { folder.clone() } else { folder.join(".disabled") };
    if target.parent().is_none_or(|p| !same_path(p, &expected_parent)) {
        return Err("VISE item name points outside its folder.".into());
    }
    move_file(&item.path, &target)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    static NEXT: AtomicU32 = AtomicU32::new(1);

    struct Temp(PathBuf);

    impl Temp {
        fn new(tag: &str) -> Self {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "victoria-mods-test-{}-{}-{n}",
                std::process::id(),
                tag
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).unwrap();
            Temp(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn write(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, bytes).unwrap();
    }

    fn proxy_bytes() -> Vec<u8> {
        let mut bytes = b"MZ fake pe vise_core_bootstrap\0".to_vec();
        bytes.extend("VISE_XINPUT_NO_BOOTSTRAP\0".encode_utf16().flat_map(u16::to_le_bytes));
        bytes
    }

    fn folder(path: PathBuf) -> NativeFolder {
        NativeFolder { path, label: "Test" }
    }

    #[test]
    fn native_scan_matches_runtime_order_shadowing_and_vicehook() {
        let t = Temp::new("native");
        let first = t.path().join("mods");
        let second = t.path().join("bin-mods");
        write(&first.join("ViceHook.dll"), b"vh");
        write(&first.join("plugin.asi"), b"asi");
        write(&first.join("MenyooDX12.dll"), b"dll");
        write(&first.join("off.dll.off"), b"off");
        write(&first.join("parked.asi.disabled"), b"dis");
        write(&first.join("Dup.dll"), b"a");
        write(&first.join("Dup.dll.disabled"), b"a");
        write(&second.join("ViceHook.dll"), b"vh");
        write(&second.join("second.asi"), b"asi");

        let scan = scan_native_in(vec![folder(first.clone()), folder(second.clone())]);
        let find = |folder: &Path, name: &str| {
            scan.mods
                .iter()
                .find(|m| m.folder == folder && m.name == name)
                .unwrap_or_else(|| panic!("missing {name} in {}", folder.display()))
        };

        let plugin = find(&first, "plugin.asi");
        assert!(plugin.enabled && plugin.via_vice_hook && !plugin.shadowed);
        let menyoo = find(&first, "MenyooDX12.dll");
        assert!(menyoo.enabled && menyoo.kind == NativeKind::Dll && !menyoo.via_vice_hook);

        let off = find(&first, "off.dll");
        assert!(!off.enabled && off.path.ends_with("off.dll.off"));
        let parked = find(&first, "parked.asi");
        assert!(!parked.enabled && !parked.via_vice_hook);

        let dup = find(&first, "Dup.dll");
        assert!(dup.conflict);
        assert!(scan.mods.iter().any(|m| m.folder == first && m.name == "Dup.dll" && !m.enabled && m.conflict));

        let shadowed_vh = find(&second, "ViceHook.dll");
        assert!(shadowed_vh.shadowed);
        // The second folder's ViceHook is shadowed, so its ASI is not a ViceHook plugin.
        let second_asi = find(&second, "second.asi");
        assert!(second_asi.enabled && !second_asi.shadowed && !second_asi.via_vice_hook);
    }

    #[test]
    fn native_toggle_renames_and_respects_conflicts() {
        let t = Temp::new("native-toggle");
        let dir = t.path().join("mods");
        write(&dir.join("A.dll"), b"a");
        let scan = scan_native_in(vec![folder(dir.clone())]);
        let item = &scan.mods[0];
        assert!(item.enabled && item.name == "A.dll");

        set_native_enabled(item, false).unwrap();
        assert!(!dir.join("A.dll").exists());
        assert!(dir.join("A.dll.disabled").exists());

        let scan = scan_native_in(vec![folder(dir.clone())]);
        let item = &scan.mods[0];
        assert!(!item.enabled);
        set_native_enabled(item, true).unwrap();
        assert!(dir.join("A.dll").exists());
        assert!(!dir.join("A.dll.disabled").exists());

        write(&dir.join("B.dll"), b"b");
        write(&dir.join("B.dll.off"), b"b");
        let scan = scan_native_in(vec![folder(dir.clone())]);
        let b = scan.mods.iter().find(|m| m.name == "B.dll").unwrap();
        assert!(b.conflict);
        assert!(set_native_enabled(b, !b.enabled).is_err());
    }

    #[test]
    fn vise_ini_defaults_bom_comments_sections_and_overrides() {
        let root = Path::new("C:\\runner");
        let defaults = parse_vise_ini(b"", root).unwrap();
        assert_eq!(defaults.plugins_dir, root.join("plugins"));
        assert_eq!(defaults.scripts_dir, root.join("scripts"));
        assert!(defaults.watch);

        let mut text = Vec::from("\u{feff}".as_bytes());
        text.extend(
            b"[vise]\n\
              ; a comment\n\
              # another\n\
              plugins_dir = custom/plugins ; inline\n\
              scripts_dir=custom\\scripts # inline\n\
              enable_luau_watch=false\n\
              unknown_key = whatever\n",
        );
        let cfg = parse_vise_ini(&text, root).unwrap();
        assert_eq!(cfg.plugins_dir, root.join("custom").join("plugins"));
        assert_eq!(cfg.scripts_dir, root.join("custom").join("scripts"));
        assert!(!cfg.watch);
    }

    #[test]
    fn vise_ini_rejects_unsafe_or_malformed_values() {
        let root = Path::new("C:\\runner");
        for bad in [
            "plugins_dir=../outside",
            "plugins_dir=plugins/../../outside",
            "plugins_dir=C:\\absolute",
            "plugins_dir=/rooted",
            "plugins_dir=\\\\server\\share",
            "plugins_dir=.",
            "plugins_dir=",
            "plugins_dir=plugins/.disabled",
            "scripts_dir=scripts/evil.",
            "enable_luau_watch=maybe",
            "not_a_pair",
        ] {
            assert!(parse_vise_ini(bad.as_bytes(), root).is_err(), "{bad} should be rejected");
        }
        assert!(parse_vise_ini(b"plugins_dir=plugins\0", root).is_err());
        assert!(parse_vise_ini(&[0xff, 0xfe, 0x00], root).is_err());
    }

    #[test]
    fn vise_scan_toggles_plugins_scripts_and_master_proxy() {
        let t = Temp::new("vise");
        let repo = t.path();
        let dir = vise_dir(repo);
        write(&dir.join(VISE_CORE), b"core");
        write(&dir.join(PROXY), &proxy_bytes());
        write(&dir.join("plugins").join("a.asi"), b"a");
        write(&dir.join("plugins").join(".disabled").join("b.asi"), b"b");
        write(&dir.join("plugins").join("dup.asi"), b"d1");
        write(&dir.join("plugins").join("dup.asi.off"), b"d2");
        write(&dir.join("scripts").join("s.luau"), b"s");
        write(&dir.join("scripts").join("t.luau.off"), b"t");

        let info = scan_vise(repo).expect("VISE is installed");
        assert_eq!(info.proxy, ProxyState::Enabled);
        assert!(info.enabled() && info.can_toggle());
        assert!(info.config.as_ref().is_some_and(|c| c.watch));
        let plugin = |name: &str| info.plugins.iter().find(|i| i.name == name).unwrap();
        assert!(plugin("a.asi").enabled);
        assert!(!plugin("b.asi").enabled);
        assert!(plugin("dup.asi").conflict);
        let script = |name: &str| info.scripts.iter().find(|i| i.name == name).unwrap();
        assert!(script("s.luau").enabled);
        assert!(!script("t.luau").enabled);

        set_vise_item_enabled(repo, ViseItemKind::Plugin, "a.asi", false).unwrap();
        assert!(dir.join("plugins/.disabled/a.asi").is_file());
        assert!(!dir.join("plugins/a.asi").exists());
        set_vise_item_enabled(repo, ViseItemKind::Plugin, "b.asi", true).unwrap();
        assert!(dir.join("plugins/b.asi").is_file());
        assert!(!dir.join("plugins/.disabled/b.asi").exists());
        assert!(set_vise_item_enabled(repo, ViseItemKind::Plugin, "dup.asi", false).is_err());
        assert!(set_vise_item_enabled(repo, ViseItemKind::Script, "../evil.luau", false).is_err());

        set_vise_enabled(repo, false).unwrap();
        assert!(dir.join(PROXY_OFF).is_file());
        assert!(!dir.join(PROXY).exists());
        let info = scan_vise(repo).unwrap();
        assert_eq!(info.proxy, ProxyState::Disabled);
        assert!(info.can_toggle());
        set_vise_enabled(repo, true).unwrap();
        assert!(dir.join(PROXY).is_file());
        assert!(!dir.join(PROXY_OFF).exists());
    }

    #[test]
    fn vise_refuses_to_rename_unrelated_or_conflicting_proxies() {
        let t = Temp::new("vise-proxy");
        let repo = t.path();
        let dir = vise_dir(repo);
        write(&dir.join(VISE_CORE), b"core");
        write(&dir.join(PROXY), b"MZ an unrelated xinput shim");
        let info = scan_vise(repo).unwrap();
        assert_eq!(info.proxy, ProxyState::Unverified);
        assert!(!info.can_toggle());
        assert!(set_vise_enabled(repo, false).is_err());
        assert!(dir.join(PROXY).is_file());
        assert!(!dir.join(PROXY_OFF).exists());

        write(&dir.join(PROXY_OFF), &proxy_bytes());
        let info = scan_vise(repo).unwrap();
        assert_eq!(info.proxy, ProxyState::Conflict);
        assert!(!info.can_toggle());
        assert!(set_vise_enabled(repo, true).is_err());
    }

    #[test]
    fn vise_absent_reports_none_and_no_install_targets() {
        let t = Temp::new("no-vise");
        assert!(scan_vise(t.path()).is_none());
        assert!(vise_install_dirs(t.path()).unwrap().is_none());
    }
}
