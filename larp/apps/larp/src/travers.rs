//! Loads Victoria's bundled Travers trainer after the title starts.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const DELAY: Duration = Duration::from_secs(12);

/// Stops and joins the trainer loader before the title image is released.
pub struct Loader {
    cancel: Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl Drop for Loader {
    fn drop(&mut self) {
        let _ = self.cancel.send(());
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn trainer_path(exe: &Path, no_mods: bool) -> Option<PathBuf> {
    if no_mods {
        return None;
    }
    let dll = exe.parent()?.parent()?.join("trainer").join("GTA6.dll");
    dll.is_file().then_some(dll)
}

fn write_config(dll: &Path, game_dir: &Path) -> std::io::Result<()> {
    let game_dir = std::path::absolute(game_dir)?;
    let content = format!(
        "[recomp]\r\nid=VIctory\r\ngamedir={}\r\n",
        game_dir.display()
    );
    // Windows profile APIs recognise a UTF-16 LE BOM, including for paths outside the ANSI code page.
    let mut bytes = vec![0xff, 0xfe];
    for unit in content.encode_utf16() {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    std::fs::write(dll.with_file_name("recomp.ini"), bytes)
}

fn disabled(no_mods: Option<&str>, preload: Option<&str>) -> bool {
    no_mods.is_some_and(|v| v.trim() == "1")
        || preload.is_some_and(|v| {
            larp_core::switch::match_word(v, &["1", "on", "true", "yes"]).is_some()
        })
}

/// Schedules the bundled trainer unless mods are disabled or this is a preload run.
pub fn start(game_dir: &Path) -> Option<Loader> {
    let exe = std::env::current_exe().ok()?;
    let no_mods = std::env::var("LARP_NO_MODS").ok();
    let preload = std::env::var("LARP_PRELOAD").ok();
    let dll = trainer_path(&exe, disabled(no_mods.as_deref(), preload.as_deref()))?;
    if let Err(error) = write_config(&dll, game_dir) {
        eprintln!(
            "Travers trainer: could not write trainer/recomp.ini ({error}); trainer not loaded"
        );
        return None;
    }
    let (cancel, rx) = mpsc::channel();
    let worker = thread::Builder::new()
        .name("travers-trainer".into())
        .spawn(move || {
            if matches!(rx.recv_timeout(DELAY), Err(RecvTimeoutError::Timeout)) {
                match crate::mods::load_travers(&dll) {
                    Ok(()) => eprintln!("Travers trainer: DLL loaded"),
                    Err(code) => {
                        eprintln!("Travers trainer: DLL did not load (Windows error {code})")
                    }
                }
            }
        });
    match worker {
        Ok(worker) => Some(Loader {
            cancel,
            worker: Some(worker),
        }),
        Err(error) => {
            eprintln!("Travers trainer: could not start loader ({error})");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trainer_is_suppressed_for_preloads_and_safe_mode() {
        assert!(disabled(Some("1"), None));
        for value in ["1", " On ", "TRUE", "yes"] {
            assert!(disabled(None, Some(value)), "{value:?}");
        }
        for value in [None, Some("0"), Some("off"), Some("garbage")] {
            assert!(!disabled(None, value), "{value:?}");
        }
    }

    #[test]
    fn trainer_is_found_only_when_installed_and_mods_enabled() {
        let tmp = std::env::temp_dir().join(format!("larp-travers-path-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let exe = tmp.join("bin").join("larp.exe");
        assert_eq!(trainer_path(&exe, false), None);
        let dir = tmp.join("trainer");
        std::fs::create_dir(&dir).unwrap();
        let dll = dir.join("GTA6.dll");
        std::fs::write(&dll, []).unwrap();
        assert_eq!(trainer_path(&exe, false), Some(dll));
        assert_eq!(trainer_path(&exe, true), None);
        std::fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn dropping_the_guard_cancels_and_joins_the_worker() {
        let (cancel, rx) = mpsc::channel();
        let (done, finished) = mpsc::channel();
        let worker = thread::spawn(move || {
            assert_eq!(rx.recv(), Ok(()));
            done.send(()).unwrap();
        });
        drop(Loader {
            cancel,
            worker: Some(worker),
        });
        assert_eq!(finished.recv(), Ok(()));
    }

    #[test]
    fn configuration_uses_windows_unicode_profile_format() {
        let tmp = std::env::temp_dir().join(format!("larp-travers-config-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let dll = tmp.join("GTA6.dll");
        let game = tmp.join("game with spaces");
        write_config(&dll, &game).unwrap();
        let data = std::fs::read(tmp.join("recomp.ini")).unwrap();
        assert_eq!(&data[..2], &[0xff, 0xfe]);
        let units: Vec<u16> = data[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(
            String::from_utf16(&units).unwrap(),
            format!("[recomp]\r\nid=VIctory\r\ngamedir={}\r\n", game.display())
        );
        std::fs::remove_dir_all(tmp).unwrap();
    }
}
