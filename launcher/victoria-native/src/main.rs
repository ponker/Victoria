// SPDX-License-Identifier: GPL-3.0-or-later

//! Victoria's native launcher. It runs from the repository root (beside `scripts/` and `assets/`) and
//! keeps the same `%APPDATA%\Leonida\launcher.json` the Tk launcher writes.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod cards;
mod commands;
mod i18n;
mod live;
mod mods;
mod runner;
mod saves;
mod settings;
mod theme;
mod widgets;

use std::path::PathBuf;

/// The repository: `VICTORIA_HOME` when set, else the folder this executable sits in (or its parent,
/// for a build under `launcher/victoria-native/target/...`).
fn repo_root() -> PathBuf {
    if let Some(dir) = std::env::var_os("VICTORIA_HOME") {
        let path = PathBuf::from(dir);
        if path.join("scripts").join("play-d3d12.ps1").is_file() {
            return path;
        }
    }
    let exe = std::env::current_exe().unwrap_or_default();
    let mut dir = exe.parent().map(PathBuf::from).unwrap_or_default();
    for _ in 0..6 {
        if dir.join("scripts").join("play-d3d12.ps1").is_file() {
            return dir;
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => break,
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

/// Victoria: the taskbar app ID the launcher and the game share (`Victoria.Launcher`, the same text in
/// launcher/victoria-native/src/main.rs and d3d12/apps/leonida/src/main.rs), so Windows puts the launcher's window and
/// the game's under one taskbar button. Set before any window is made; a failure only leaves two buttons.
#[cfg(windows)]
fn share_taskbar_button() {
    #[link(name = "shell32")]
    unsafe extern "system" {
        fn SetCurrentProcessExplicitAppUserModelID(id: *const u16) -> i32;
    }
    let id: Vec<u16> = "Victoria.Launcher".encode_utf16().chain([0]).collect();
    // SAFETY: a NUL-terminated UTF-16 string that outlives the call.
    unsafe { SetCurrentProcessExplicitAppUserModelID(id.as_ptr()) };
}

fn main() -> eframe::Result {
    #[cfg(windows)]
    share_taskbar_button();
    let repo = repo_root();
    let icon = theme::window_icon(&repo.join("launcher").join("victoria-app.ico"));
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_title("Victoria")
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([960.0, 640.0])
        // Our own frame, as the MISTY launcher's: rounded, with its own minimise and close, moved by its top.
        .with_decorations(false)
        .with_transparent(true);
    if let Some(icon) = icon {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Victoria",
        options,
        Box::new(move |cc| Ok(Box::new(app::VictoriaApp::new(cc, repo)))),
    )
}
