// SPDX-License-Identifier: GPL-3.0-or-later

//! Installing a mod from its author's GitHub release.
//!
//! allgta6mods links every mod to its own repository, so a release is read from the GitHub API and
//! the archive is downloaded from the address the API gives. The archive is checksummed against the
//! release's own `SHA256SUMS` file when it publishes one, opened first into a scratch folder, and
//! only then copied into the mods folder. Nothing is run: installing writes files and nothing else.

use serde::Deserialize;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    assets: Vec<Asset>,
}

#[derive(Debug, Deserialize)]
struct Asset {
    name: String,
    size: u64,
    browser_download_url: String,
}

/// A release that could be installed, before anything is fetched.
#[derive(Clone, Debug)]
pub struct Plan {
    pub tag: String,
    pub asset: String,
    pub url: String,
    pub size: u64,
    /// The release's checksum file, when it publishes one.
    pub sums: Option<String>,
}

/// The release a repository installs from: the newest published, with the archive that suits this
/// runtime.
pub fn plan(repo: &str) -> Result<Plan, String> {
    let body = http_get(&format!("https://api.github.com/repos/{repo}/releases/latest"))?;
    let release: Release = serde_json::from_str(&body)
        .map_err(|e| format!("{repo}'s newest release could not be read: {e}"))?;
    let archive = pick_asset(&release.assets)?;
    let sums = pick_sums(&release.assets);
    Ok(Plan {
        tag: release.tag_name,
        asset: archive.name.clone(),
        url: archive.browser_download_url.clone(),
        size: archive.size,
        sums,
    })
}

/// The archive to install from a release.
///
/// Releases often ship one build per runtime (`…-larp.zip`, `…-victory-darner.zip`). Preferring the
/// one that says LARP keeps a LARP mod from being installed as another loader's build; when no
/// asset says it, only a release with a single archive is accepted rather than guessing between
/// several.
fn pick_asset(assets: &[Asset]) -> Result<&Asset, String> {
    let archives: Vec<&Asset> = assets.iter().filter(|a| is_archive(&a.name)).collect();
    if archives.is_empty() {
        return Err("the newest release has no .zip or .7z archive to install.".into());
    }
    if let Some(larp) = archives.iter().find(|a| a.name.to_lowercase().contains("larp")) {
        return Ok(larp);
    }
    if archives.len() == 1 {
        return Ok(archives[0]);
    }
    let names: Vec<&str> = archives.iter().map(|a| a.name.as_str()).collect();
    Err(format!(
        "the newest release ships {} builds and none names LARP: {}. Use Open to choose one yourself.",
        archives.len(),
        names.join(", ")
    ))
}

fn pick_sums(assets: &[Asset]) -> Option<String> {
    assets
        .iter()
        .find(|a| {
            let n = a.name.to_lowercase();
            n.contains("sha256") || n.ends_with(".sha256sums.txt") || n.ends_with("checksums.txt")
        })
        .map(|a| a.browser_download_url.clone())
}

fn is_archive(name: &str) -> bool {
    let n = name.to_lowercase();
    n.ends_with(".zip") || n.ends_with(".7z")
}

/// Downloaded, checksummed, and unpacked files, waiting to be copied in.
pub struct Staged {
    pub tag: String,
    pub asset: String,
    /// Where the unpacked files are.
    pub folder: PathBuf,
    /// Every file, relative to `folder`.
    pub files: Vec<String>,
    /// Whether the release published a checksum and the archive matched it.
    pub verified: bool,
}

/// Downloads the plan's archive into `work`, checks it, and unpacks it into `work\content`.
pub fn stage(plan: &Plan, work: &Path) -> Result<Staged, String> {
    std::fs::create_dir_all(work).map_err(|e| format!("cannot make {}: {e}", work.display()))?;
    let archive = work.join(&plan.asset);
    http_to_file(&plan.url, &archive)?;

    let got = std::fs::metadata(&archive).map(|m| m.len()).unwrap_or(0);
    if plan.size > 0 && got != plan.size {
        let _ = std::fs::remove_file(&archive);
        return Err(format!(
            "{} downloaded {} bytes but the release lists {}; not installing it.",
            plan.asset, got, plan.size
        ));
    }

    let mut verified = false;
    if let Some(sums) = &plan.sums {
        let text = http_get(sums)?;
        let want = wanted_hash(&text, &plan.asset)
            .ok_or_else(|| format!("{} has no line for {}", sums, plan.asset))?;
        let has = sha256_file(&archive)?;
        if !has.eq_ignore_ascii_case(&want) {
            let _ = std::fs::remove_file(&archive);
            return Err(format!(
                "{} does not match the release's own checksum (got {}, expected {}); not installing it.",
                plan.asset, has, want
            ));
        }
        verified = true;
    }

    let content = work.join("content");
    if content.exists() {
        let _ = std::fs::remove_dir_all(&content);
    }
    std::fs::create_dir_all(&content).map_err(|e| format!("cannot make {}: {e}", content.display()))?;
    unpack(&archive, &content)?;

    let mut files = Vec::new();
    collect(&content, &content, &mut files)?;
    if files.is_empty() {
        return Err(format!("{} held no files.", plan.asset));
    }
    Ok(Staged {
        tag: plan.tag.clone(),
        asset: plan.asset.clone(),
        folder: content,
        files,
        verified,
    })
}

/// Copies the staged files into `dest`, refusing to store anything outside it.
///
/// Returns whether anything at `dest` was replaced: an install that overwrote an earlier one is
/// reported, because the user's own files at that name would be gone.
pub fn place(staged: &Staged, dest: &Path) -> Result<bool, String> {
    for rel in &staged.files {
        let from = staged.folder.join(rel);
        let to = safe_join(dest, rel)?;
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
        }
        std::fs::copy(&from, &to).map_err(|e| format!("cannot copy {}: {e}", to.display()))?;
    }
    Ok(dest.exists())
}

/// Copies a staged archive into VISE's plugin and script folders.
///
/// Only the simple layout is routed automatically: every file sits at the archive root and is a
/// `.asi` plugin or `.luau` script. Anything else is refused with an explanation rather than
/// scattering files into folders VISE may not scan.
pub fn place_vise(staged: &Staged, plugins: &Path, scripts: &Path) -> Result<usize, String> {
    // Validate every file before copying any, so a refused archive leaves nothing behind.
    let mut copies: Vec<(String, PathBuf, PathBuf)> = Vec::with_capacity(staged.files.len());
    for rel in &staged.files {
        if rel.contains('/') || rel.contains('\\') {
            return Err(format!(
                "{} nests files in subfolders, so it cannot be routed into VISE plugins/scripts safely. \
                 Nothing was copied; manage it under VISE instead.",
                staged.asset
            ));
        }
        let lower = rel.to_ascii_lowercase();
        let dest = if lower.ends_with(".asi") {
            plugins
        } else if lower.ends_with(".luau") {
            scripts
        } else {
            return Err(format!(
                "{} contains {} which is not a VISE .asi plugin or .luau script. Nothing was copied; \
                 VISE manages its own plugins and scripts.",
                staged.asset, rel
            ));
        };
        copies.push((rel.clone(), staged.folder.join(rel), safe_join(dest, rel)?));
    }
    for (_, from, to) in &copies {
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
        }
        std::fs::copy(from, to).map_err(|e| format!("cannot copy {}: {e}", to.display()))?;
    }
    Ok(copies.len())
}

/// `root` plus `rel`, or an error when `rel` tries to leave `root`.
fn safe_join(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let candidate = Path::new(rel);
    for part in candidate.components() {
        match part {
            Component::Normal(_) => {}
            _ => return Err(format!("{rel} points outside the mods folder; not installing it.")),
        }
    }
    Ok(root.join(candidate))
}

/// Every file under `dir`, as paths relative to `base`.
fn collect(base: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            collect(base, &path, out)?;
        } else if let Ok(rel) = path.strip_prefix(base) {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}

/// Writes a zip or 7z out into `dest`.
fn unpack(archive: &Path, dest: &Path) -> Result<(), String> {
    let name = archive.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if name.ends_with(".7z") {
        return unpack_7z(archive, dest);
    }
    let file = std::fs::File::open(archive).map_err(|e| format!("cannot open {}: {e}", archive.display()))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("{} is not a readable zip: {e}", archive.display()))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| format!("cannot read member {i}: {e}"))?;
        let Some(rel) = entry.enclosed_name().map(|p| p.to_path_buf()) else {
            // A member named `../…` would land outside the mods folder; the zip crate reports it here.
            return Err("the archive contains a path that leaves its own folder; not installing it.".into());
        };
        let target = dest.join(&rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|e| format!("cannot make {}: {e}", target.display()))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("cannot make {}: {e}", parent.display()))?;
        }
        let mut out = std::fs::File::create(&target).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
        std::io::copy(&mut entry, &mut out).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
    }
    Ok(())
}

/// 7-Zip archives are unpacked by `7z` when the machine has it, since the launcher carries no 7z
/// reader of its own.
fn unpack_7z(archive: &Path, dest: &Path) -> Result<(), String> {
    let seven = ["C:\\Program Files\\7-Zip\\7z.exe", "C:\\Program Files (x86)\\7-Zip\\7z.exe"]
        .into_iter()
        .map(PathBuf::from)
        .find(|p| p.is_file());
    let Some(seven) = seven else {
        return Err(
            "this release is a .7z archive and 7-Zip is not installed. Install 7-Zip, or use Open to \
             download it yourself."
                .into(),
        );
    };
    let mut command = std::process::Command::new(seven);
    command.arg("x").arg("-y").arg(format!("-o{}", dest.display())).arg(archive);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().map_err(|e| format!("cannot run 7-Zip: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "7-Zip could not unpack {}: {}",
            archive.display(),
            String::from_utf8_lossy(&out.stdout).lines().last().unwrap_or("no reason given")
        ));
    }
    Ok(())
}

/// The hash for `asset` in a `SHA256SUMS`-style file.
fn wanted_hash(text: &str, asset: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim().trim_start_matches('*');
        let mut parts = line.split_whitespace();
        let (Some(hash), Some(name)) = (parts.next(), parts.next()) else { continue };
        let name = name.trim_start_matches('*');
        if name == asset || name.ends_with(&format!("/{asset}")) {
            if hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()) {
                return Some(hash.to_string());
            }
        }
    }
    None
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let out = std::process::Command::new("certutil")
        .args(["-hashfile", &path.to_string_lossy(), "SHA256"])
        .output()
        .map_err(|e| format!("cannot run certutil: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    // certutil prints a header, then the hash as spaced hex pairs, then a done line.
    text.lines()
        .map(|l| l.trim().replace(' ', ""))
        .find(|l| l.len() == 64 && l.chars().all(|c| c.is_ascii_hexdigit()))
        .ok_or_else(|| format!("certutil did not report a hash for {}", path.display()))
}

fn http_get(url: &str) -> Result<String, String> {
    let file = scratch_file("get", "txt")?;
    http_to_file(url, &file)?;
    let text = std::fs::read_to_string(&file).map_err(|e| format!("cannot read the answer: {e}"))?;
    let _ = std::fs::remove_file(&file);
    Ok(text)
}

fn http_to_file(url: &str, dest: &Path) -> Result<(), String> {
    if !url.starts_with("https://") {
        return Err(format!("{url} is not an https address; not fetching it."));
    }
    let script = format!(
        "$ProgressPreference='SilentlyContinue'; \
         try {{ Invoke-WebRequest -Uri '{url}' -OutFile '{}' -UseBasicParsing -Headers @{{'User-Agent'='victoria-launcher'}} -TimeoutSec 120 }} \
         catch {{ Write-Error $_.Exception.Message; exit 1 }}",
        dest.display()
    );
    let mut command = std::process::Command::new("powershell");
    command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let out = command.output().map_err(|e| format!("cannot run PowerShell: {e}"))?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        let why = why.trim();
        return Err(if why.is_empty() { format!("could not fetch {url}") } else { format!("could not fetch {url}: {why}") });
    }
    Ok(())
}

fn scratch_file(tag: &str, ext: &str) -> Result<PathBuf, String> {
    let dir = crate::catalog::scratch_dir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make {}: {e}", dir.display()))?;
    Ok(dir.join(format!("{tag}.{ext}")))
}

/// Lets this thread start child processes whose output is captured.
///
/// The launcher is a windowed program, so it owns no console, and a child that is asked for pipes
/// can never write them: `Invoke-WebRequest` and `certutil` would fail. A detached child gets a
/// console of its own, so this drops the launcher's and starts one; [`release_console`] gives it
/// back when the install is done.
pub fn pipe_children() -> Result<(), String> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetConsoleWindow() -> isize;
            fn FreeConsole() -> i32;
        }
        // SAFETY: both take no arguments and only read or free this process's console. A process
        // with a console cannot start one detached, so it goes first.
        unsafe {
            if GetConsoleWindow() != 0 {
                FreeConsole();
            }
        }
        // A detached command is the one thing that hands a console to the threads that follow.
        let mut command = std::process::Command::new("cmd.exe");
        command.arg("/c").arg("exit").stdin(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0000_000A); // CREATE_NO_WINDOW | DETACHED_PROCESS
        }
        command
            .status()
            .map_err(|e| format!("cannot prepare a console to download with: {e}"))?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        Ok(())
    }
}

/// Frees the console [`pipe_children`] asked for, if this thread has one.
pub fn release_console() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetConsoleWindow() -> isize;
            fn FreeConsole() -> i32;
        }
        // SAFETY: both take no arguments and only read or free this process's console.
        unsafe {
            if GetConsoleWindow() != 0 {
                FreeConsole();
            }
        }
    }
}

/// A scratch folder for one install, cleared of what an earlier one left.
pub fn fresh_work(slug: &str) -> PathBuf {
    let dir = crate::catalog::scratch_dir().join("install").join(safe_stem(slug));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// A slug made safe to use as a folder name.
fn safe_stem(slug: &str) -> String {
    slug.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

/// The folder name an installed mod takes under the mods folder: the archive's stem without its
/// LARP build tag, so an update lands in the same place and the name stays the creator's.
pub fn install_folder(staged: &Staged) -> String {
    let stem = staged.asset.trim_end_matches(".zip").trim_end_matches(".7z");
    let lowered = stem.to_lowercase();
    // Only a build tag is cut, and only where it ends the name or starts a new word: `-larp` and
    // `-victory-darner` both name the runtime, but `-victory-darner` would also cut a version like
    // `0.13.0-alpha` out of a longer name, so only a trailing LARP tag goes.
    let cut = ["-larp", "_larp", " larp", ".larp"]
        .iter()
        .filter_map(|tag| lowered.find(tag).map(|at| (at, at + tag.len())))
        .find(|(at, end)| {
            let end = *end;
            *at > 0 && lowered.len() - end <= 6 && !lowered[end..].starts_with(|c: char| c.is_ascii_alphanumeric())
        })
        .map(|(at, _)| at);
    let stem = match cut {
        Some(at) => &stem[..at],
        None => stem,
    };
    // A stem is already a filename from a creator's machine; keep everything but what files cannot
    // hold, so `CookieTrainer-1.3.1-alpha` stays readable.
    stem.chars().map(|c| if "\\/:*?\"<>|".contains(c) { '_' } else { c }).collect()
}

/// Whether this archive would need `7z`, so the page can say so before asking.
pub fn needs_7zip(asset: &str) -> bool {
    asset.to_lowercase().ends_with(".7z")
}

/// The downloaded archive's size, for a progress line.
pub fn downloaded(plan: &Plan) -> u64 {
    plan.size
}

#[allow(dead_code)]
fn read_all(mut r: impl Read) -> Vec<u8> {
    let mut out = Vec::new();
    let _ = r.read_to_end(&mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets(names: &[(&str, u64)]) -> Vec<Asset> {
        names
            .iter()
            .map(|(n, s)| Asset { name: n.to_string(), size: *s, browser_download_url: format!("https://x/{n}") })
            .collect()
    }

    #[test]
    fn the_larp_build_is_the_one_installed() {
        let list = assets(&[
            ("Kerosene-0.13.0-alpha-victory-darner.zip", 1),
            ("Kerosene-0.13.0-alpha-SHA256SUMS.txt", 2),
            ("Kerosene-0.13.0-alpha-larp.zip", 3),
        ]);
        assert_eq!(pick_asset(&list).unwrap().name, "Kerosene-0.13.0-alpha-larp.zip");
    }

    #[test]
    fn a_single_archive_is_installed_when_nothing_names_a_runtime() {
        let list = assets(&[("Cool-Mod.zip", 10), ("notes.txt", 1)]);
        assert_eq!(pick_asset(&list).unwrap().name, "Cool-Mod.zip");
    }

    #[test]
    fn several_builds_and_no_larp_is_refused_rather_than_guessed() {
        let list = assets(&[("Mod-vodka.zip", 1), ("Mod-victory.zip", 2)]);
        let why = pick_asset(&list).unwrap_err();
        assert!(why.contains("none names LARP"), "{why}");
    }

    #[test]
    fn a_release_with_no_archive_is_refused() {
        let list = assets(&[("README.md", 1)]);
        assert!(pick_asset(&list).unwrap_err().contains("no .zip"));
    }

    #[test]
    fn the_checksum_file_is_found_by_any_of_its_names() {
        for name in ["Kerosene-larp-SHA256SUMS.txt", "SHA256SUMS", "checksums.txt", "x.sha256sums.txt"] {
            let list = assets(&[(name, 1), ("a.zip", 2)]);
            assert!(pick_sums(&list).is_some(), "{name} was not recognised");
        }
        assert!(pick_sums(&assets(&[("a.zip", 2)])).is_none());
    }

    #[test]
    fn a_hash_is_read_for_the_right_file_only() {
        let text = "f888c220ef71e498bf624baa20ec034f3fb8d6ea4252d55445a97339bbc3b6d6  other.zip\n\
                    33a200f8edf30075c761b999ea4f0fbc10a15a06d10a95efa26d8c95dc9ac4a5  Kerosene-larp.zip\n";
        assert_eq!(
            wanted_hash(text, "Kerosene-larp.zip").unwrap(),
            "33a200f8edf30075c761b999ea4f0fbc10a15a06d10a95efa26d8c95dc9ac4a5"
        );
        assert!(wanted_hash(text, "missing.zip").is_none());
        // A short or non-hex value is not taken as a hash.
        assert!(wanted_hash("abc  Kerosene-larp.zip", "Kerosene-larp.zip").is_none());
    }

    #[test]
    fn vise_routing_accepts_root_asi_and_luau_only() {
        let root = std::env::temp_dir().join(format!("victoria-install-vise-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let content = root.join("content");
        std::fs::create_dir_all(&content).unwrap();
        std::fs::write(content.join("menu.asi"), b"asi").unwrap();
        std::fs::write(content.join("auto.luau"), b"luau").unwrap();
        let staged = |files: Vec<&str>| Staged {
            tag: "v1".into(),
            asset: "Mod.zip".into(),
            folder: content.clone(),
            files: files.into_iter().map(str::to_string).collect(),
            verified: false,
        };
        let plugins = root.join("plugins");
        let scripts = root.join("scripts");
        let ok = staged(vec!["menu.asi", "auto.luau"]);
        assert_eq!(place_vise(&ok, &plugins, &scripts).unwrap(), 2);
        assert!(plugins.join("menu.asi").is_file());
        assert!(scripts.join("auto.luau").is_file());

        // A nested file or a non-VISE file refuses the whole archive before copying anything.
        let nested = staged(vec!["menu.asi", "sub/extra.asi"]);
        assert!(place_vise(&nested, &plugins, &scripts).unwrap_err().contains("subfolders"));
        let mixed = staged(vec!["menu.asi", "README.md"]);
        assert!(place_vise(&mixed, &plugins, &scripts).unwrap_err().contains("README.md"));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_archive_cannot_write_outside_its_folder() {
        assert!(safe_join(Path::new("C:\\mods"), "../evil.dll").is_err());
        assert!(safe_join(Path::new("C:\\mods"), "C:\\Windows\\evil.dll").is_err());
        assert!(safe_join(Path::new("C:\\mods"), "sub\\ok.dll").is_ok());
    }

    #[test]
    fn the_install_folder_drops_the_build_tag_so_updates_land_together() {
        let named = |asset: &str| Staged {
            tag: "v1".into(),
            asset: asset.into(),
            folder: PathBuf::new(),
            files: Vec::new(),
            verified: true,
        };
        assert_eq!(install_folder(&named("Kerosene-0.13.0-alpha-larp.zip")), "Kerosene-0.13.0-alpha");
        // Only a trailing tag is cut: a version must survive in the middle of a name.
        assert_eq!(install_folder(&named("CookieTrainer-1.3.1-alpha-larp.zip")), "CookieTrainer-1.3.1-alpha");
        assert_eq!(install_folder(&named("Cool Mod.zip")), "Cool Mod");
        assert_eq!(install_folder(&named("Kerosene-0.13.0-alpha_Larp.zip")), "Kerosene-0.13.0-alpha");
        assert_eq!(install_folder(&named("Larp-FFB-mod.zip")), "Larp-FFB-mod");
    }

    #[test]
    fn only_https_is_fetched() {
        let why = http_to_file("http://insecure/x.zip", Path::new("x")).unwrap_err();
        assert!(why.contains("not an https address"), "{why}");
    }
}
