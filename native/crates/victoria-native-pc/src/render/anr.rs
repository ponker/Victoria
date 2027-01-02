//! Apex Neural Rendering (ANR, v0.2.1): its standalone `_nvngx.dll` as the NGX
//! core in place of NVIDIA's driver part, when the upscaler `anr` is asked for
//! ([`super::upscaler`] `ANR`).
//!
//! ANR's standalone package is `_nvngx.dll` and an `anr\` folder with
//! `anr.ini`, beside the game's program. With ANR asked for at the start,
//! [`super::dlss::prepare`] loads that core instead of the driver's: DLSS
//! Super Resolution, Ray Reconstruction and frame generation then go through
//! ANR's implementation (its `anr.ini` says which are on). The core is loaded
//! once per run: ANR chosen in play takes effect at the next start.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::*};

/// The NGX core of the ANR package.
const DLL: &str = "_nvngx.dll";
/// ANR's folder and its settings file, beside the core.
const FOLDER: &str = "anr";
const INI: &str = "anr.ini";
/// Package folders beside `victoria.exe` (or beside this program), where the
/// core is not directly beside it.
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
pub(super) fn core_path() -> Option<PathBuf> {
    folder().map(|folder| folder.join(DLL))
}

/// The ANR package folder: `VICKI_NATIVE_ANR_PATH` (or `VICKI_ANR_PATH`), a
/// folder or the DLL itself; else `anr-0.2.1` or `anr` beside the program or
/// beside `victoria.exe`, else either folder itself.
pub(super) fn folder() -> Option<PathBuf> {
    let named = ["VICKI_NATIVE_ANR_PATH", "VICKI_ANR_PATH"]
        .into_iter()
        .find_map(|name| std::env::var_os(name).filter(|value| !value.to_string_lossy().trim().is_empty()))
        .map(PathBuf::from)
        .map(|path| if path.is_file() { path.parent().map(Path::to_path_buf).unwrap_or(path) } else { path });
    let program = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    let above = super::nvidia_files::above();
    found_in(&places(named, program, above))
}

/// The folders to look in, in order.
fn places(named: Option<PathBuf>, program: Option<PathBuf>, above: Option<PathBuf>) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = Vec::new();
    all.extend(named);
    for base in [above, program].into_iter().flatten() {
        all.extend(BESIDE.iter().map(|name| base.join(name)));
        all.push(base);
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

pub(super) fn note_loaded() {
    LOADED.store(true, Release);
    *note() = None;
}

pub(super) fn note_failed(why: &str) {
    LOADED.store(false, Release);
    *note() = Some(format!("ANR did not start: {why}. NVIDIA DLSS answers instead."));
}

pub(super) fn note_missing() {
    LOADED.store(false, Release);
    *note() = Some(
        "ANR is not there: put ANR 0.2.1's `_nvngx.dll` and `anr` folder beside victoria.exe, or set VICKI_NATIVE_ANR_PATH. NVIDIA DLSS answers instead"
            .to_owned(),
    );
}

fn note() -> std::sync::MutexGuard<'static, Option<String>> {
    NOTE.lock().unwrap_or_else(|e| e.into_inner())
}

/// How ANR stands for the settings menu: `None` where it is not asked for and
/// not loaded, else whether it answers or why not.
pub(crate) fn status() -> Option<String> {
    if LOADED.load(Acquire) {
        return Some(format!("ANR {VERSION} answers."));
    }
    if !super::upscaler::anr_asked() {
        return None;
    }
    Some(note().clone().unwrap_or_else(|| "ANR starts at the next start of the title.".to_owned()))
}

/// Whether the core at `path` is ANR's (for logging by the caller).
pub(super) fn describe(path: &Path) -> String {
    path.display().to_string()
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
        let root = std::env::temp_dir().join(format!("vicki-native-anr-test-{}", std::process::id()));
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
        let beside = root.join("game");
        package(&beside.join("anr"));
        let places = places(Some(good.clone()), Some(root.join("native")), Some(beside));
        assert_eq!(places.first(), Some(&good));
        assert_eq!(found_in(&places), Some(good));
        let _ = std::fs::remove_dir_all(&root);
    }
}
