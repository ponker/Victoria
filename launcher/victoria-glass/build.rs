//! Puts the launcher's icon (`assets\victoria-icon.ico`) in the executable as its first icon
//! resource, so Explorer and the task bar carry Victoria's mark for `victoria-glass.exe`. The
//! window's own icons are chosen at run time (`main.rs`, `share_icons`).

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=RC");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let ico = manifest.join("assets").join("victoria-icon.ico");
    println!("cargo:rerun-if-changed={}", ico.display());
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    let script = out.join("victoria-icon.rc");
    let res = out.join("victoria-icon.res");
    // Forward slashes: RC reads `\a` in a quoted path as a bell escape, and a source folder can
    // start with any letter.
    let ico_rc = ico.display().to_string().replace('\\', "/");
    if std::fs::write(&script, format!("1 ICON \"{ico_rc}\"\n")).is_err() {
        return;
    }
    let made = Command::new(rc()).arg("/nologo").arg("/fo").arg(&res).arg(&script).status();
    match made {
        Ok(status) if status.success() => {
            let res = res.display().to_string();
            let arg = if res.contains(' ') { format!("\"{res}\"") } else { res };
            println!("cargo:rustc-link-arg-bins={arg}");
        }
        Ok(status) => println!("cargo:warning=rc failed ({status}); the icon is left out"),
        Err(error) => println!("cargo:warning=rc did not start ({error}); the icon is left out"),
    }
}

/// The icon resource compiler: the one `RC` names, else the newest of the Windows Kits, else `rc`
/// on the path.
fn rc() -> PathBuf {
    if let Some(named) = std::env::var_os("RC").filter(|d| !d.is_empty()) {
        return named.into();
    }
    #[cfg(windows)]
    {
        let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
        let mut found: Vec<PathBuf> = std::fs::read_dir(kits)
            .into_iter()
            .flatten()
            .flatten()
            .map(|version| version.path().join("x64").join("rc.exe"))
            .filter(|exe| exe.is_file())
            .collect();
        found.sort();
        if let Some(newest) = found.pop() {
            return newest;
        }
    }
    "rc".into()
}
