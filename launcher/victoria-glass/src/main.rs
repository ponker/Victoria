// SPDX-License-Identifier: GPL-3.0-or-later

//! Victoria's launcher on rust-glass. It runs from the repository root (beside `scripts/` and
//! `assets/`) and keeps the same `%APPDATA%\Leonida\launcher.json` the Tk launcher writes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod app;
mod assets;
mod cards;
mod catalog;
mod commands;
mod fx;
mod game;
mod i18n;
mod install;
mod intro;
mod mods;
mod pages;
mod runner;
mod saves;
mod scene;
mod settings;
mod shell;
mod sunset;
mod theme;
mod window;

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("VICTORIA_HOME") {
        let path = PathBuf::from(dir);
        if path.join("scripts").join("play-larp.ps1").is_file() {
            return path;
        }
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let mut dir = exe.parent().map(PathBuf::from).unwrap_or_default();
    for _ in 0..6 {
        if dir.join("scripts").join("play-larp.ps1").is_file() {
            return dir;
        }
        dir.pop();
    }
    std::env::current_dir().unwrap_or_default()
}

fn main() -> Result<(), String> {
    use rust_glass::prelude::*;

    // Before any window exists: share the Victoria shell identity with the game runtime, so the
    // task bar shows one grouped button instead of separate launcher and game buttons.
    window::claim_taskbar_identity();
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    // A launcher that dies instantly should say why, not vanish.
    std::panic::set_hook(Box::new(|info| log::error!("panic: {info}")));
    // The side command runs before anything looks at the display: no window, just the output.
    let repo = repo_root();
    // MARKER-TEMPORARY: label:mod-install-check
    // `VICTORIA_INSTALL_CHECK=slug,slug` runs installs without the window and prints what happened.
    if let Some(list) = std::env::var_os("VICTORIA_INSTALL_CHECK") {
        let list = list.to_string_lossy().into_owned();
        let dest = std::env::var_os("VICTORIA_INSTALL_DEST").map(PathBuf::from);
        return check_installs(&repo, &list, dest.as_deref());
    }

    let options = Options {
        title: "Victoria".into(),
        size: (1360.0, 860.0),
        min_size: (880.0, 560.0),
        icon: window_icon(),
        ..Options::default()
    };
    run(options, app::Launcher::new(repo))
}

/// Loads Victoria's mark for the launcher's window: the two sizes Windows asks a window for, each taken from the
/// `.ico` at exactly that size. `App::window_created` puts them on the window.
pub fn load_taskbar_icon(big: &std::sync::OnceLock<usize>, small: &std::sync::OnceLock<usize>) {
    if let Some(folder) = icon_folder() {
        let ico = folder.join("victoria-icon.ico");
        set_taskbar_icon(&ico, big, SM_CXICON);
        set_taskbar_icon(&ico, small, SM_CXSMICON);
    }
}

/// The large icon Windows puts on a window (`SM_CXICON`, 32 at 100%) and the small one it draws in the title bar
/// and the task bar list (`SM_CXSMICON`, 16).
#[cfg(windows)]
const SM_CXICON: i32 = 11;
#[cfg(windows)]
const SM_CXSMICON: i32 = 49;

/// One icon from the `.ico`, loaded **at the size it will be drawn**. `LoadImageW` with 0,0 returns the largest
/// layer, and Windows then has to shrink that itself for a task bar button, which is a low-quality GDI scale -- the
/// soft, smeared tile. Asking for the exact size makes Windows pick the matching layer instead, so the pixels drawn
/// are the pixels in the file. Shared (`LR_SHARED`), so Windows owns the handle and the window never frees it.
#[cfg(windows)]
fn set_taskbar_icon(ico: &std::path::Path, icons: &std::sync::OnceLock<usize>, metric: i32) {
    use std::os::windows::ffi::OsStrExt;
    let mut wide: Vec<u16> = ico.as_os_str().encode_wide().collect();
    wide.push(0);
    const IMAGE_ICON: u32 = 1;
    const LR_LOADFROMFILE: u32 = 0x10;
    const LR_SHARED: u32 = 0x0000_8000;
    unsafe extern "system" {
        fn LoadImageW(
            instance: *mut core::ffi::c_void,
            name: *const u16,
            kind: u32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> *mut core::ffi::c_void;
        fn GetSystemMetrics(index: i32) -> i32;
    }
    let size = unsafe { GetSystemMetrics(metric) }.max(16);
    let icon = unsafe {
        LoadImageW(
            std::ptr::null_mut(),
            wide.as_ptr(),
            IMAGE_ICON,
            size,
            size,
            LR_LOADFROMFILE | LR_SHARED,
        )
    };
    if icon.is_null() {
        log::info!("icon: {} did not load at {size}px", ico.display());
        return;
    }
    log::info!("icon: {} loaded at {size}px", ico.display());
    let _ = icons.set(icon as usize);
}

#[cfg(not(windows))]
fn set_taskbar_icon(_ico: &std::path::Path, _icons: &std::sync::OnceLock<usize>, _metric: i32) {}

/// Victoria's mark for the launcher's window and task bar button: `victoria-icon-256.png` beside the launcher,
/// else in the `assets\` next to it, else in the source tree's, so a development build shows it too. Windows
/// scales it down for the title bar. The game's window is made by the runtime, which carries the icon in its
/// own executable (its build script stamps `assets\victoria-icon.ico`), so both windows sit under one task bar
/// button.
fn window_icon() -> Option<rust_glass::WindowIcon> {
    let folder = icon_folder()?;
    let name = "victoria-icon-256.png";
    let path = folder.join(name);
    let png = image::open(&path).ok()?.to_rgba8();
    let (width, height) = png.dimensions();
    log::info!("window icon: {} ({width}x{height})", path.display());
    Some(rust_glass::WindowIcon { width, height, rgba: png.into_raw() })
}

/// The folder holding the launcher's icons, in the order it is looked for: beside the launcher, then in the
/// `assets\` next to it (the release layout), then the source tree's (a development build).
fn icon_folder() -> Option<std::path::PathBuf> {
    let mut folders: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            folders.push(dir.to_path_buf());
            folders.push(dir.join("assets"));
        }
    }
    if let Some(dir) = repo_root().parent() {
        folders.push(dir.join("assets"));
    }
    folders.push(repo_root().join("assets"));
    // Only a folder with an icon in it: a development build's `target\release` has none and must not hide the
    // source tree's.
    folders
        .into_iter()
        .find(|f| f.join("victoria-icon.ico").is_file() || f.join("victoria-icon-256.png").is_file())
}

// MARKER-TEMPORARY: label:mod-install-check
/// Runs the install of each catalogued mod in `list` (`slug,slug`), printing every step.
fn check_installs(repo: &std::path::Path, list: &str, dest: Option<&std::path::Path>) -> Result<(), String> {
    let dest = dest.map(std::path::Path::to_path_buf).unwrap_or_else(|| repo.join("mods"));
    let mut catalog = catalog::load().ok_or("no catalogue cache: read the listing in the window first.")?;
    for slug in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if catalog.entries.iter().find(|e| e.slug == slug).is_none_or(|e| e.repo.is_empty()) {
            let repo_of = catalog::resolve_repo(&mut catalog, slug)?;
            println!("{slug}: repository {repo_of}");
        }
        let entry = catalog.entries.iter().find(|e| e.slug == slug).cloned().ok_or("not listed")?;
        let say = |line: &str, _done: bool| println!("  {line}");
        let repo_of = (!entry.repo.is_empty()).then_some(entry.repo.as_str());
        let result = if entry.support() == catalog::Support::Vise {
            match mods::vise_install_dirs(repo) {
                Ok(Some(dirs)) => app::run_install_vise(repo_of, &dirs.plugins_dir, &dirs.scripts_dir, &say),
                Ok(None) => Err("VISE is not installed in bin.".into()),
                Err(why) => Err(format!("VISE: {why}")),
            }
        } else {
            app::run_install(repo_of, &dest, &say)
        };
        match result {
            Ok(done) => println!("{slug}: OK {done}"),
            Err(why) => println!("{slug}: FAILED {why}"),
        }
    }
    Ok(())
}
