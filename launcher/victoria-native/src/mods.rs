// SPDX-License-Identifier: GPL-3.0-or-later

//! `mods/*/mod.json`: the list the Mods page shows and the switch that turns one on or off.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "mod.json";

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
