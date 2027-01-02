//! Apex Neural Rendering (ANR, v0.2.1): its standalone `_nvngx.dll` in place
//! of NVIDIA's NGX core, when the upscaler `anr` is asked for
//! ([`crate::dlss::ANR`]).
//!
//! ANR's standalone package is a drop-in for DLSS games: `_nvngx.dll` and an
//! `anr\` folder with `anr.ini` inside it, beside the game's program. With
//! ANR asked for at the start, [`crate::dlss::prepare`] loads that
//! `_nvngx.dll` instead of the driver's: DLSS Super Resolution, Ray
//! Reconstruction and frame generation then go through ANR's implementation
//! (its `anr.ini` says which of them are on). The core is loaded once per
//! run: ANR asked for in play takes effect at the next start.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::*};

/// The NGX core of the ANR package.
const DLL: &str = "_nvngx.dll";
/// ANR's folder and its settings file, beside the core.
const FOLDER: &str = "anr";
const INI: &str = "anr.ini";
/// Package folders beside `victoria.exe`, where the core is not directly
/// beside it (`anr-0.2.1` is the release archive's own folder name).
const BESIDE: [&str; 2] = ["anr-0.2.1", "anr"];
const VERSION: &str = "0.2.1";

static LOADED: AtomicBool = AtomicBool::new(false);
/// Why ANR did not start, where it was asked for at the start.
static NOTE: Mutex<Option<String>> = Mutex::new(None);

/// Whether ANR's core is the NGX core of this run.
pub(crate) fn loaded() -> bool {
    LOADED.load(Acquire)
}

/// The `_nvngx.dll` of the ANR package, where one is found.
pub(crate) fn core_path() -> Option<PathBuf> {
    folder().map(|folder| folder.join(DLL))
}

/// The ANR package folder: `VICKI_ANR_PATH` (a folder, or the DLL itself),
/// else `anr-0.2.1` or `anr` beside `victoria.exe`, else `victoria.exe`'s
/// own folder.
pub(crate) fn folder() -> Option<PathBuf> {
    let asked = std::env::var_os("VICKI_ANR_PATH")
        .filter(|value| !value.to_string_lossy().trim().is_empty())
        .map(PathBuf::from)
        .map(|path| if path.is_file() { path.parent().map(Path::to_path_buf).unwrap_or(path) } else { path });
    let exe = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    found_in(&places(asked, exe))
}

/// The folders to look in, in order.
fn places(asked: Option<PathBuf>, exe: Option<PathBuf>) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = Vec::new();
    all.extend(asked);
    if let Some(exe) = exe {
        let beside = BESIDE.iter().map(|name| exe.join(name));
        all.extend(beside);
        all.push(exe);
    }
    all
}

/// Whether a folder is an ANR package: `_nvngx.dll` and `anr\anr.ini`.
fn is_package(folder: &Path) -> bool {
    folder.join(DLL).is_file() && folder.join(FOLDER).join(INI).is_file()
}

fn found_in(folders: &[PathBuf]) -> Option<PathBuf> {
    folders.iter().find(|folder| is_package(folder)).cloned()
}

pub(crate) fn note_loaded() {
    LOADED.store(true, Release);
    *note() = None;
}

pub(crate) fn note_failed(why: &str) {
    LOADED.store(false, Release);
    *note() = Some(format!("ANR did not start: {why}. NVIDIA DLSS answers instead."));
}

pub(crate) fn note_missing() {
    LOADED.store(false, Release);
    *note() = Some(
        "ANR is not there: put ANR 0.2.1's `_nvngx.dll` and `anr` folder beside victoria.exe, or set VICKI_ANR_PATH. NVIDIA DLSS answers instead".to_owned(),
    );
}

fn note() -> std::sync::MutexGuard<'static, Option<String>> {
    NOTE.lock().unwrap_or_else(|e| e.into_inner())
}

/// How ANR stands where it was asked for: `None` where it answers, else why
/// it does not (yet).
pub(crate) fn status() -> Option<String> {
    if LOADED.load(Acquire) {
        return None;
    }
    if let Some(why) = note().clone() {
        return Some(why);
    }
    Some("ANR starts at the next start of the title".to_owned())
}

/// What the settings menu says when ANR answers.
pub(crate) fn answers() -> String {
    format!("ANR {VERSION} answers.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(at: &Path) {
        std::fs::create_dir_all(at.join(FOLDER)).unwrap();
        std::fs::write(at.join(DLL), b"").unwrap();
        std::fs::write(at.join(FOLDER).join(INI), b"").unwrap();
    }

    #[test]
    fn a_package_needs_the_core_and_its_ini() {
        let root = std::env::temp_dir().join(format!("vicki-anr-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let empty = root.join("empty");
        let no_ini = root.join("no_ini");
        let good = root.join("good");
        std::fs::create_dir_all(&empty).unwrap();
        std::fs::create_dir_all(no_ini.join(FOLDER)).unwrap();
        std::fs::write(no_ini.join(DLL), b"").unwrap();
        package(&good);
        assert!(!is_package(&empty));
        assert!(!is_package(&no_ini));
        assert!(is_package(&good));
        assert_eq!(found_in(&[empty.clone(), no_ini, good.clone()]), Some(good.clone()));
        let exe = root.join("game");
        package(&exe.join("anr-0.2.1"));
        let places = places(Some(good.clone()), Some(exe));
        assert_eq!(places.first(), Some(&good));
        assert_eq!(found_in(&places), Some(good));
        let _ = std::fs::remove_dir_all(&root);
    }
}
