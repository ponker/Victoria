// SPDX-License-Identifier: GPL-3.0-or-later

//! The runtime's save containers and the ZIP backups the Saves page makes and restores, ported from
//! `tools/victoria_saves.py` (scan, backup, list_backups, restore).

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const TITLE_DIR: &str = "7952987A";
const MANIFEST: &str = "manifest";

#[derive(Clone, Debug)]
pub struct Container {
    pub user: String,
    pub config: String,
    pub folder: String,
    pub path: PathBuf,
    pub name: String,
    pub display: String,
    pub version: u32,
    pub highest: u32,
    pub blobs: usize,
    pub size: u64,
    pub modified: SystemTime,
    pub problem: String,
}

/// Mandy's data folder already holds the title folder (`<data>/7952987A/saves`).
pub fn saves_root(data_root: &Path) -> PathBuf {
    data_root.join(TITLE_DIR).join("saves")
}

pub fn backups_dir(data_root: &Path) -> PathBuf {
    data_root.join("save-backups")
}

fn parse_manifest(data: &[u8]) -> Option<Vec<String>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < data.len() {
        if pos + 4 > data.len() {
            return None;
        }
        let length = u32::from_le_bytes([data[pos], data[pos + 1], data[pos + 2], data[pos + 3]]) as usize;
        pos += 4;
        if pos + length > data.len() {
            return None;
        }
        out.push(String::from_utf8(data[pos..pos + length].to_vec()).ok()?);
        pos += length;
    }
    (out.len() >= 2).then_some(out)
}

fn version_number(name: &str) -> Option<u32> {
    let rest = name.strip_prefix('v')?;
    if rest.is_empty() || rest.starts_with('0') || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

fn read_container(user: &str, config: &str, path: &Path) -> Container {
    let folder = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut container = Container {
        user: user.to_string(),
        config: config.to_string(),
        folder,
        path: path.to_path_buf(),
        name: String::new(),
        display: String::new(),
        version: 0,
        highest: 0,
        blobs: 0,
        size: 0,
        modified: SystemTime::UNIX_EPOCH,
        problem: String::new(),
    };
    let mut numbers: Vec<u32> = Vec::new();
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(n) = version_number(&name) {
                if entry.path().is_dir() {
                    numbers.push(n);
                }
            }
        }
    }
    container.highest = numbers.iter().copied().max().unwrap_or(0);
    numbers.sort_unstable_by(|a, b| b.cmp(a));
    for n in numbers {
        let vdir = path.join(format!("v{n}"));
        let Ok(bytes) = fs::read(vdir.join(MANIFEST)) else {
            continue;
        };
        let Some(names) = parse_manifest(&bytes) else {
            continue;
        };
        container.version = n;
        container.name = names[0].clone();
        container.display = names[1].clone();
        for (index, _blob) in names[2..].iter().enumerate() {
            if let Ok(meta) = fs::metadata(vdir.join(index.to_string())) {
                container.blobs += 1;
                container.size += meta.len();
                if let Ok(modified) = meta.modified() {
                    if modified > container.modified {
                        container.modified = modified;
                    }
                }
            }
        }
        return container;
    }
    container.problem = if container.highest > 0 {
        "no version has a readable manifest".into()
    } else {
        "no version folder".into()
    };
    container
}

/// Every container under the saves folder: user / configuration / container.
pub fn scan(root: &Path) -> Vec<Container> {
    let mut found = Vec::new();
    let Ok(users) = fs::read_dir(root) else {
        return found;
    };
    let mut user_paths: Vec<PathBuf> = users.filter_map(|e| e.ok()).map(|e| e.path()).collect();
    user_paths.sort();
    for upath in user_paths {
        if !upath.is_dir() {
            continue;
        }
        let Ok(configs) = fs::read_dir(&upath) else {
            continue;
        };
        let mut config_paths: Vec<PathBuf> = configs.filter_map(|e| e.ok()).map(|e| e.path()).collect();
        config_paths.sort();
        for cpath in config_paths {
            if !cpath.is_dir() {
                continue;
            }
            let Ok(folders) = fs::read_dir(&cpath) else {
                continue;
            };
            let mut container_paths: Vec<PathBuf> = folders.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            container_paths.sort();
            for path in container_paths {
                let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                    continue;
                };
                if !path.is_dir() || !name.contains('~') || name.ends_with(".gone") || name.ends_with(".new") {
                    continue;
                }
                let user = upath.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let config = cpath.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                found.push(read_container(&user, &config, &path));
            }
        }
    }
    found
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk_files(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn unique_path(folder: &Path, base: &str, ext: &str) -> PathBuf {
    let _ = fs::create_dir_all(folder);
    let mut path = folder.join(format!("{base}{ext}"));
    let mut n = 1;
    while path.exists() {
        n += 1;
        path = folder.join(format!("{base}-{n}{ext}"));
    }
    path
}

fn relative_name(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn backup(root: &Path, backup_folder: &Path, chosen: &[Container], label: &str) -> Result<PathBuf, String> {
    if chosen.is_empty() {
        return Err("There are no saves to back up.".into());
    }
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S").to_string();
    let base = if label.is_empty() {
        stamp
    } else {
        format!("{stamp}-{label}")
    };
    let path = unique_path(backup_folder, &base, ".zip");
    let tmp = path.with_extension("zip.part");
    let write = || -> Result<(), String> {
        let file = File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
        let mut writer = zip::ZipWriter::new(file);
        let options =
            zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for container in chosen {
            let mut files = Vec::new();
            walk_files(&container.path, &mut files);
            for full in files {
                let name = relative_name(root, &full);
                writer
                    .start_file(name, options)
                    .map_err(|e| format!("cannot add {}: {e}", full.display()))?;
                let mut src = File::open(&full).map_err(|e| format!("{}: {e}", full.display()))?;
                std::io::copy(&mut src, &mut writer).map_err(|e| format!("{}: {e}", full.display()))?;
            }
        }
        writer.finish().map_err(|e| format!("cannot finish the backup: {e}"))?;
        Ok(())
    };
    if let Err(why) = write() {
        let _ = fs::remove_file(&tmp);
        return Err(why);
    }
    fs::rename(&tmp, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(path)
}

pub fn list_backups(backup_folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(backup_folder) else {
        return Vec::new();
    };
    let mut found: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("zip")))
        .collect();
    found.sort();
    found.reverse();
    found
}

fn unsafe_part(part: &str) -> bool {
    part.is_empty() || part == "." || part == ".." || part.contains(':') || part.contains('\\')
}

fn zip_containers(zip_path: &Path) -> Result<BTreeSet<String>, String> {
    let file = File::open(zip_path).map_err(|e| format!("{}: {e}", zip_path.display()))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Not a ZIP file: {e}"))?;
    let mut prefixes = BTreeSet::new();
    for i in 0..archive.len() {
        let entry = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = entry.name().to_string();
        let parts: Vec<&str> = name.split('/').collect();
        if parts.len() < 5 || parts.iter().any(|p| unsafe_part(p)) {
            return Err(format!("Not a save backup: unexpected entry {name:?}."));
        }
        prefixes.insert(parts[..3].join("/"));
    }
    if prefixes.is_empty() {
        return Err("The backup is empty.".into());
    }
    Ok(prefixes)
}

/// Puts a backup's containers back, replacing the same ones. Backs up the current saves first.
/// Returns that backup's path (empty when there was nothing to back up).
pub fn restore(root: &Path, backup_folder: &Path, zip_path: &Path) -> Result<PathBuf, String> {
    let prefixes = zip_containers(zip_path)?;
    let existing = scan(root);
    let before = if existing.is_empty() {
        PathBuf::new()
    } else {
        backup(root, backup_folder, &existing, "before-restore")?
    };
    let staging = root.parent().unwrap_or(root).join("restore.new");
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir_all(&staging).map_err(|e| format!("{}: {e}", staging.display()))?;
    let extract = || -> Result<(), String> {
        let file = File::open(zip_path).map_err(|e| format!("{}: {e}", zip_path.display()))?;
        let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Not a ZIP file: {e}"))?;
        for i in 0..archive.len() {
            let mut entry = archive.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().to_string();
            let target = staging.join(&name);
            if entry.is_dir() {
                fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
                continue;
            }
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            let mut data = Vec::new();
            entry.read_to_end(&mut data).map_err(|e| e.to_string())?;
            let mut out = File::create(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            out.write_all(&data).map_err(|e| format!("{}: {e}", target.display()))?;
        }
        Ok(())
    };
    let result = extract().and_then(|_| {
        for prefix in &prefixes {
            let from = staging.join(prefix);
            let to = root.join(prefix);
            if to.exists() {
                fs::remove_dir_all(&to).map_err(|e| format!("{}: {e}", to.display()))?;
            }
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
            }
            fs::rename(&from, &to).map_err(|e| format!("{}: {e}", to.display()))?;
        }
        Ok(())
    });
    let _ = fs::remove_dir_all(&staging);
    result.map(|_| before)
}

pub fn size_text(n: u64) -> String {
    const KB: u64 = 1 << 10;
    const MB: u64 = 1 << 20;
    const GB: u64 = 1 << 30;
    if n >= GB {
        format!("{:.1} GB", n as f64 / GB as f64)
    } else if n >= MB {
        format!("{:.1} MB", n as f64 / MB as f64)
    } else if n >= KB {
        format!("{:.1} KB", n as f64 / KB as f64)
    } else {
        format!("{n} B")
    }
}

pub fn time_text(time: SystemTime) -> String {
    let dt: chrono::DateTime<chrono::Local> = time.into();
    dt.format("%Y-%m-%d %H:%M").to_string()
}
