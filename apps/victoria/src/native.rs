//! `VICKI_NATIVE=1`: the second engine (`native/`, docs/native-engine.md) plays, and this one stays the player's if anything is missing for it.
//!
//! That engine is a set of programs of its own, in `native\` beside `victoria.exe`: all this module knows of it is one program to run, what that
//! prints, and what it ends with. Off by default, and nothing of it is looked at then.

use std::io::{BufRead, BufReader, Read as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use victoria_core::Config;

const SWITCH: &str = "VICKI_NATIVE";
/// Another folder with that engine, for whoever builds it.
const FOLDER: &str = "VICKI_NATIVE_FOLDER";
const PROGRAM: &str = "victoria-native.exe";
/// The game itself, which [`PROGRAM`] makes and runs (`native/apps/game/src/play.rs`).
#[cfg_attr(not(windows), allow(dead_code))]
const GAME: &str = "victoria-native-game.exe";
/// In front of its one line that says why the game did not begin with it, and the code it ends with then (`native/apps/game/src/play.rs`).
const WHY: &str = "native: not here: ";
const CANNOT: i32 = 77;
/// The words of [`PROGRAM`]: the game is played, or all that it needs before that is made and nothing more.
const PLAY: &str = "play";
const PREPARE: &str = "prepare";
/// What the other program ends with when something is left to prepare (`victoria_native_pc::render::NOT_WHOLE`).
const NOT_WHOLE: i32 = 75;

/// The folder of the title's saves, under the data folder.
const TITLE: &str = "7952987A";

/// What the other engine is told by names of its own, from what this one was told.
const TOLD: [(&str, &str); 21] = [
    ("VICKI_DLSS_PATH", "VICKI_NATIVE_DLSS_PATH"),
    ("VICKI_ANR_PATH", "VICKI_NATIVE_ANR_PATH"),
    ("VICKI_FSR_PATH", "VICKI_NATIVE_FSR_PATH"),
    ("VICKI_STREAMLINE_DIR", "VICKI_NATIVE_STREAMLINE_DIR"),
    ("VICKI_SUBRENDER_WORKERS", "VICKI_NATIVE_SUBRENDER_WORKERS"),
    ("VICKI_DSTORAGE_CACHE_GB", "VICKI_NATIVE_DSTORAGE_CACHE_GB"),
    ("VICKI_CONTROLS_INI", "VICKI_NATIVE_CONTROLS_INI"),
    // Options of the settings file: a variable goes over it in this engine, and so it does in the other. (The file itself is read there:
    // `native/crates/victoria-native-pc/src/settings/carried.rs`.)
    ("VICKI_RESOLUTION", "VICKI_NATIVE_RESOLUTION"),
    ("VICKI_DISPLAY_MODE", "VICKI_NATIVE_DISPLAY_MODE"),
    ("VICKI_VSYNC", "VICKI_NATIVE_NO_TEARING"),
    ("VICKI_FRAME_RATE", "VICKI_NATIVE_FRAME_RATE"),
    ("VICKI_UPSCALER", "VICKI_NATIVE_UPSCALER"),
    ("VICKI_UPSCALER_SCALE", "VICKI_NATIVE_UPSCALER_SCALE"),
    ("VICKI_DLSS_PRESET", "VICKI_NATIVE_DLSS_PRESET"),
    ("VICKI_FRAME_GENERATION", "VICKI_NATIVE_FRAME_GENERATION"),
    ("VICKI_FRAME_GENERATOR", "VICKI_NATIVE_FRAME_GENERATOR"),
    ("VICKI_FG_BACKEND", "VICKI_NATIVE_FG_BACKEND"),
    ("VICKI_FG_FRAME_CAP", "VICKI_NATIVE_FG_FRAME_CAP"),
    ("VICKI_DLSS_RR", "VICKI_NATIVE_RR"),
    ("VICKI_RT", "VICKI_NATIVE_RAY_TRACING"),
    ("VICKI_DLSS_RR_PRESET", "VICKI_NATIVE_RR_PRESET"),
];

/// How the game is to start, as this program was told on its command line.
pub(crate) struct Asked<'a> {
    pub(crate) series_s: Option<bool>,
    /// MB of the card's memory, for what is streamed and in all.
    pub(crate) stream_budget: Option<u64>,
    pub(crate) card_budget: Option<u64>,
    /// What the title itself is told.
    pub(crate) title_args: &'a [String],
}

/// Plays the game with the other engine if the player asked for it: what the process is to end with then. `None`: this engine goes on, and where the
/// other one was asked for, one line says why.
pub(crate) fn play(exe: &Path, asked: &Asked) -> Option<i32> {
    if !victoria_core::switch::on(SWITCH) {
        return None;
    }
    or_why_not(run(exe, asked, PLAY))
}

/// Makes what the other engine needs before a game (its programs and pipelines) if the player asked for it, and starts no game. `None`: the player
/// asked for this engine. (Where the other one cannot prepare, nothing is prepared: an hour of this one's
/// pipelines is not what was asked for.)
pub(crate) fn prepare(exe: &Path) -> Option<anyhow::Result<()>> {
    if !victoria_core::switch::on(SWITCH) {
        return None;
    }
    let ended = run(exe, &Asked { series_s: None, stream_budget: None, card_budget: None, title_args: &[] }, PREPARE);
    Some(prepared(ended))
}

/// The launcher shows the player what an error says.
fn prepared(ended: Result<i32, String>) -> anyhow::Result<()> {
    match ended {
        Ok(0) => Ok(()),
        Ok(NOT_WHOLE) => anyhow::bail!("not everything is prepared for Native yet. What is done is kept: Compile only again goes on from there"),
        Ok(code) => anyhow::bail!("Native could not prepare its shaders (code {code:#x}): its log says more"),
        Err(why) => anyhow::bail!("nothing was prepared for Native: {why}"),
    }
}

fn or_why_not(ended: Result<i32, String>) -> Option<i32> {
    ended.inspect_err(|why| println!("native engine  not used: {why}. The usual engine starts ({SWITCH})")).ok()
}

/// This process and those it starts are the usual engine's.
pub(crate) fn not_asked_of(child: &mut Command) {
    child.env_remove(SWITCH);
}

fn run(exe: &Path, asked: &Asked, what: &str) -> Result<i32, String> {
    let beside = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_owned())).ok_or("this program does not know where it is")?;
    let folder = std::env::var_os(FOLDER).filter(|v| !v.is_empty()).map_or_else(|| beside.join("native"), PathBuf::from);
    let program = folder.join(PROGRAM);
    if !program.is_file() {
        return Err(format!("{} is not there", program.display()));
    }
    let config = Config::load().map_err(|e| format!("{e:#}"))?;
    // (The native engine loads VISE's proxy into the game; VISE finds the title by the PE identity in its `profiles/*.json`.)
    vise_profile_for_native(&beside, &config, exe);
    let mut other = Command::new(&program);
    other
        .arg(what)
        .arg(exe)
        .env("VICKI_NATIVE_CACHE_DIR", config.cache_dir.join("native"))
        .env("VICKI_NATIVE_DATA_DIR", &config.data_dir)
        // (Where the player's mods are looked for: `mod_files.rs`, `crates/victoria-lua`.)
        .env("VICKI_PROGRAM_DIR", &beside)
        .envs(told(|name| std::env::var(name).ok()));
    other.envs(as_asked(asked));
    if let Some(display) = victoria_gpu::windowplace::asked_device() {
        other.env("VICKI_NATIVE_DISPLAY", display);
    }
    // (The player's keys: the other engine takes them over the first time. It finds those beside the settings by itself.)
    let root = beside.parent().unwrap_or(&beside);
    if std::env::var_os("VICKI_CONTROLS_INI").is_none_or(|v| v.is_empty())
        && let Some(controls) = [root.join("controls.ini"), root.join("data").join(TITLE).join("controls.ini"), beside.join("controls.ini")]
            .into_iter()
            .find(|controls| controls.is_file())
    {
        other.env("VICKI_NATIVE_CONTROLS_INI", controls);
    }
    // (It runs from the cache, where nothing of NVIDIA's, AMD's or Intel's lies beside it. What it looks for beside this program by itself: Intel's
    // libraries, there or in `xess`, and `dittosr`.)
    other.env("VICKI_NATIVE_BESIDE", &beside);
    for (ours, theirs, name) in [
        ("VICKI_DLSS_PATH", "VICKI_NATIVE_DLSS_PATH", "dlss"),
        ("VICKI_FSR_PATH", "VICKI_NATIVE_FSR_PATH", "fsr"),
    ] {
        let folder = beside.join(name);
        if std::env::var_os(ours).is_none() && folder.is_dir() {
            other.env(theirs, folder);
        }
    }
    // (An MFG Unlocker of the player's in a folder of ours, known by what its file says it is. `VICKI_MFG_UNLOCKER`, which goes over as it is, says
    // whether it is wanted: the other engine settles that with the card.)
    #[cfg(windows)]
    if let Some(found) = &crate::fgtools::found().unlocker {
        other.env("VICKI_NATIVE_MFG_UNLOCKER_FOUND", &found.dll);
    }
    // (Microsoft's C++ runtime may lie beside this program alone. Last of all places: whatever Windows itself has comes first.)
    let path = std::env::var_os("PATH").unwrap_or_default();
    if let Ok(path) = std::env::join_paths(std::env::split_paths(&path).chain([beside.clone()])) {
        other.env("PATH", path);
    }
    println!("native engine  asked for ({SWITCH}=1)");
    let mut child = start(other.stdin(Stdio::null()).stdout(Stdio::piped())).map_err(|e| format!("{}: {e}", program.display()))?;
    let mut why = None;
    if let Some(says) = child.stdout.take() {
        for line in BufReader::new(says).lines().map_while(Result::ok) {
            match line.strip_prefix(WHY) {
                Some(text) => why = Some(text.trim().to_owned()),
                None => println!("{line}"),
            }
            // (The engine has made the game's program before it says where it is, a moment before the game begins: VISE's profile for it is
            // written then too, so even a first start with an empty cache has it before the game's image is asked for.)
            if line.starts_with("native: ") && line.contains(GAME) {
                vise_profile_for_native(&beside, &config, exe);
            }
        }
    }
    let ended = child.wait().map_err(|e| format!("{}: {e}", program.display()))?;
    // (A game that begins anew starts the next one before it ends, and that one belongs to nobody any more.)
    while game_runs() {
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    outcome(ended.code(), why)
}

/// Starts it so that everything it starts ends with this process, however this one ends: the game never goes on with the saves alone.
fn start(program: &mut Command) -> std::io::Result<std::process::Child> {
    #[cfg(windows)]
    return crate::warm::spawn_in_job(program);
    #[cfg(not(windows))]
    program.spawn()
}

fn game_runs() -> bool {
    #[cfg(windows)]
    return crate::warm::runs_in_job(GAME);
    #[cfg(not(windows))]
    false
}

/// What the command line says, in the other engine's words.
fn as_asked(asked: &Asked) -> Vec<(&'static str, String)> {
    let mut told = Vec::new();
    if let Some(series_s) = asked.series_s {
        told.push(("VICKI_NATIVE_CONSOLE", if series_s { "series-s" } else { "series-x" }.to_owned()));
    }
    for (name, mb) in [("VICKI_NATIVE_STREAM_BUDGET_MB", asked.stream_budget), ("VICKI_NATIVE_CARD_BUDGET_MB", asked.card_budget)] {
        told.extend(mb.map(|mb| (name, mb.to_string())));
    }
    if asked.title_args.iter().any(|a| a == "-skipToIIS") {
        told.push(("VICKI_NATIVE_SKIP_INTRO", "on".to_owned()));
    }
    told
}

/// The variables of [`TOLD`] that are set.
fn told(of: impl Fn(&str) -> Option<String>) -> Vec<(&'static str, String)> {
    TOLD.iter().filter_map(|&(ours, theirs)| Some((theirs, of(ours).filter(|v| !v.trim().is_empty())?))).collect()
}

/// 0 and 1 are the ends of a game that was played. Anything else came before it: a driver may end that program where it is only asked something.
fn outcome(code: Option<i32>, why: Option<String>) -> Result<i32, String> {
    match code {
        Some(code @ (0 | 1 | NOT_WHOLE)) if why.is_none() => Ok(code),
        Some(CANNOT) | Some(0 | 1) => Err(why.unwrap_or_else(|| "it did not say why".into())),
        Some(code) => Err(why.unwrap_or_else(|| format!("its program ended with {code:#x}"))),
        None => Err(why.unwrap_or_else(|| "its program was ended".into())),
    }
}

/// Holds the file that says somebody plays with these saves, for as long as this process lives. Others of this engine may hold it too, as they always
/// could play side by side; the other engine wants it for itself and does not begin (`native/`'s `system/alone.rs`). An error: that one plays now.
#[cfg(windows)]
pub(crate) fn hold_saves() -> Result<(), String> {
    static HELD: std::sync::OnceLock<std::fs::File> = std::sync::OnceLock::new();
    let Ok(config) = Config::load() else { return Ok(()) };
    let Ok(folder) = config.data_subdir(TITLE) else { return Ok(()) };
    if let Some(file) = held(&folder.join("playing"))? {
        let _ = HELD.set(file);
    }
    Ok(())
}

/// The file, open for everybody of this engine. `Ok(None)`: it cannot be had for another reason than a game, which is none not to play.
#[cfg(windows)]
fn held(playing: &Path) -> Result<Option<std::fs::File>, String> {
    use std::os::windows::fs::OpenOptionsExt;
    const SHARED: i32 = 32; // ERROR_SHARING_VIOLATION
    const READ_AND_WRITE: u32 = 3;
    match std::fs::File::options().write(true).create(true).truncate(false).share_mode(READ_AND_WRITE).open(playing) {
        Ok(file) => Ok(Some(file)),
        Err(e) if e.raw_os_error() == Some(SHARED) => Err("the game is running already, with the native engine: two games would write over each other's saves".into()),
        Err(_) => Ok(None),
    }
}

/// VISE (`vise_core.dll` beside `victoria.exe`) finds the title by the PE identity its `profiles/*.json` name: `SizeOfImage` and the COFF
/// `TimeDateStamp`. The native engine runs the title inside its own `victoria-native-game.exe`: the same game code and timestamp, two more
/// sections (`.pcdata`, `.pctext`), and a larger `SizeOfImage`. VISE looks for that identity alone, so without a profile for the program it
/// never matches the image and loads none of its plugins. This writes one beside the title's own (`<build>-native.json`), from the program
/// the native engine has made in its cache. Called before the engine starts and again when it says where the program is (a first start makes
/// it then). Nothing here stops a start: without VISE, or before that program is made, it does nothing.
fn vise_profile_for_native(beside: &Path, config: &Config, game: &Path) {
    let profiles = beside.join("profiles");
    if !beside.join("vise_core.dll").is_file() || !profiles.is_dir() {
        return;
    }
    let program = config.cache_dir.join("native").join("program").join(GAME);
    let mut head = [0u8; 4096];
    if std::fs::File::open(&program).and_then(|mut file| file.read_exact(&mut head)).is_err() {
        return;
    }
    let Some((size, stamp)) = pe_identity(&head) else { return };
    let title = game.file_name().map(|name| name.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let mut names: Vec<PathBuf> = std::fs::read_dir(&profiles)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("json")))
        .filter(|path| !path.file_name().is_some_and(|name| name.to_string_lossy().to_ascii_lowercase().starts_with("natives")))
        .collect();
    names.sort();
    // The title's own profile is the pattern: the same hooks, the same build.
    let profile = |path: &Path| std::fs::read_to_string(path).ok().filter(|text| json_value(text, "schema") == Some("vise.profile.v1"));
    let found = names.iter().filter_map(|path| Some((path, profile(path)?)));
    let Some((template_path, template)) = found.clone().find(|(_, text)| json_value(text, "executable").is_some_and(|name| name.eq_ignore_ascii_case(&title))).or_else(|| found.clone().next()) else { return };
    let stem = template_path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_else(|| "profile".into());
    // (When the only profile is one of these already, it is not a pattern for a second `-native` name.)
    let stem = stem.strip_suffix("-native").map(str::to_owned).unwrap_or(stem);
    let out = profiles.join(format!("{stem}-native.json"));
    let (size_text, stamp_text) = (size.to_string(), format!("0x{stamp:08X}"));
    if let Ok(have) = std::fs::read_to_string(&out) {
        let same = json_value(&have, "schema") == Some("vise.profile.v1")
            && json_value(&have, "pe_image_size") == Some(size_text.as_str())
            && json_value(&have, "coff_timestamp").is_some_and(|value| value.eq_ignore_ascii_case(&stamp_text))
            && json_value(&have, "executable").is_some_and(|value| value.eq_ignore_ascii_case(GAME));
        if same {
            return;
        }
    }
    let Ok(bytes) = std::fs::read(&program) else { return };
    let hex: String = crate::header::sha256(&bytes).iter().map(|byte| format!("{byte:02x}")).collect();
    let changed = with_json_value(&template, "executable", &format!("\"{GAME}\""))
        .and_then(|text| with_json_value(&text, "sha256", &format!("\"{hex}\"")))
        .and_then(|text| with_json_value(&text, "pe_image_size", &size_text))
        .and_then(|text| with_json_value(&text, "coff_timestamp", &format!("\"{stamp_text}\"")));
    let Some(text) = changed else { return };
    // (Not a `*.json` name until it is whole.)
    let new = out.with_extension("new");
    if std::fs::write(&new, &text).is_ok() {
        let _ = std::fs::rename(&new, &out);
    }
}

/// The `SizeOfImage` and the COFF `TimeDateStamp` of a PE32+ image, from its first bytes; none if it is not one.
fn pe_identity(head: &[u8]) -> Option<(u32, u32)> {
    let word = |at: usize| head.get(at..at + 4).map(|bytes| u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]));
    if head.get(..2)? != b"MZ".as_slice() {
        return None;
    }
    let pe = word(0x3c)? as usize;
    if head.get(pe..pe + 4)? != b"PE\0\0".as_slice() {
        return None;
    }
    let stamp = word(pe + 8)?;
    let opt = pe + 24;
    if head.get(opt..opt + 2)? != [0x0bu8, 0x02].as_slice() {
        return None;
    }
    let size = word(opt + 56)?;
    (size != 0).then_some((size, stamp))
}

/// The text of the first `"key"` value in JSON `text`: a string without its quotes, or a number as it stands.
fn json_value<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{key}\"");
    let at = text.find(&needle)? + needle.len();
    let after = text[at..].trim_start().strip_prefix(':')?.trim_start();
    match after.strip_prefix('"') {
        Some(quoted) => Some(&quoted[..quoted.find('"')?]),
        None => Some(after.split(|c: char| c == ',' || c.is_whitespace()).next().filter(|value| !value.is_empty())?),
    }
}

/// `text` with the value of its first `"key"` replaced by `literal` (a JSON string with its quotes, or a number).
fn with_json_value(text: &str, key: &str, literal: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let at = text.find(&needle)? + needle.len();
    let gap = text[at..].find(':')?;
    if !text[at..at + gap].trim().is_empty() {
        return None;
    }
    let after = &text[at + gap + 1..];
    let lead = after.len() - after.trim_start().len();
    let start = at + gap + 1 + lead;
    let value = after.trim_start().as_bytes();
    let len = match value.first() {
        Some(b'"') => value.get(1..)?.iter().position(|&b| b == b'"')? + 2,
        _ => value.iter().position(|&b| matches!(b, b',' | b'\r' | b'\n' | b' ')).unwrap_or(value.len()),
    };
    let mut out = String::with_capacity(text.len() + literal.len());
    out.push_str(&text[..start]);
    out.push_str(literal);
    out.push_str(&text[start + len..]);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pe_header_says_its_image_size_and_timestamp() {
        let mut head = [0u8; 4096];
        head[..2].copy_from_slice(b"MZ");
        head[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        head[0x80..0x84].copy_from_slice(b"PE\0\0");
        head[0x88..0x8c].copy_from_slice(&0x6AF7_83D4u32.to_le_bytes());
        head[0x80 + 24..0x80 + 26].copy_from_slice(&0x020bu16.to_le_bytes());
        head[0x80 + 24 + 56..0x80 + 24 + 60].copy_from_slice(&185_020_416u32.to_le_bytes());
        assert_eq!(pe_identity(&head), Some((185_020_416, 0x6AF7_83D4)));
        assert_eq!(pe_identity(&[0u8; 64]), None);
        head[0x80] = b'X';
        assert_eq!(pe_identity(&head), None, "not a PE image");
    }

    #[test]
    fn a_profile_keeps_its_other_text_and_takes_new_values() {
        let text = "{\r\n  \"schema\": \"vise.profile.v1\",\r\n  \"executable\": \"game_scarlett_master.exe\",\r\n  \"sha256\": \"e9\",\r\n  \"pe_image_size\": 184995840,\r\n  \"coff_timestamp\": \"0x6AF783D4\",\r\n  \"hooks\": {\"executable\": \"other\"}\r\n}\r\n";
        assert_eq!(json_value(text, "schema"), Some("vise.profile.v1"));
        assert_eq!(json_value(text, "pe_image_size"), Some("184995840"));
        let out = with_json_value(text, "executable", "\"victoria-native-game.exe\"").unwrap();
        let out = with_json_value(&out, "sha256", "\"3aee\"").unwrap();
        let out = with_json_value(&out, "pe_image_size", "185020416").unwrap();
        assert!(out.contains("\"executable\": \"victoria-native-game.exe\",\r\n"), "{out}");
        assert!(out.contains("\"sha256\": \"3aee\",\r\n") && out.contains("\"pe_image_size\": 185020416,\r\n"), "{out}");
        assert!(out.contains("\"hooks\": {\"executable\": \"other\"}"), "only the first is taken: {out}");
        assert_eq!(with_json_value(text, "missing", "1"), None);
    }

    /// A small program that has only the header [`pe_identity`] reads.
    fn program_for(size: u32, stamp: u32) -> Vec<u8> {
        let mut program = vec![0u8; 4096 + 64];
        program[..2].copy_from_slice(b"MZ");
        program[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        program[0x80..0x84].copy_from_slice(b"PE\0\0");
        program[0x88..0x8c].copy_from_slice(&stamp.to_le_bytes());
        program[0x80 + 24..0x80 + 26].copy_from_slice(&0x020bu16.to_le_bytes());
        program[0x80 + 24 + 56..0x80 + 24 + 60].copy_from_slice(&size.to_le_bytes());
        program
    }

    const TEMPLATE: &str = "{\r\n  \"schema\": \"vise.profile.v1\",\r\n  \"build\": \"1.0.2.1\",\r\n  \"executable\": \"game_scarlett_master.exe\",\r\n  \"sha256\": \"e950\",\r\n  \"pe_image_size\": 184995840,\r\n  \"coff_timestamp\": \"0x6AF783D4\"\r\n}\r\n";

    #[test]
    fn vise_gets_a_profile_for_the_program_the_native_engine_runs() {
        let dir = std::env::temp_dir().join(format!("victoria-vise-native-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (vise, cache) = (dir.join("vise"), dir.join("cache"));
        std::fs::create_dir_all(vise.join("profiles")).unwrap();
        std::fs::create_dir_all(cache.join("native").join("program")).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"MZ").unwrap();
        std::fs::write(vise.join("profiles").join("1.0.2.1.json"), TEMPLATE).unwrap();
        let program = program_for(185_020_416, 0x6AF7_83D4);
        std::fs::write(cache.join("native").join("program").join(GAME), &program).unwrap();
        let config = Config { game_dir: None, cache_dir: cache.clone(), data_dir: dir.join("data") };
        let game = Path::new("D:/somewhere/Game_Scarlett_Master.exe");
        vise_profile_for_native(&vise, &config, game);
        let out = vise.join("profiles").join("1.0.2.1-native.json");
        let made = std::fs::read_to_string(&out).unwrap();
        let hex: String = crate::header::sha256(&program).iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!(json_value(&made, "executable"), Some("victoria-native-game.exe"), "{made}");
        assert_eq!(json_value(&made, "pe_image_size"), Some("185020416"));
        assert_eq!(json_value(&made, "coff_timestamp"), Some("0x6AF783D4"));
        assert_eq!(json_value(&made, "sha256"), Some(hex.as_str()));
        assert_eq!((json_value(&made, "build"), json_value(&made, "schema")), (Some("1.0.2.1"), Some("vise.profile.v1")));
        // A second start leaves it as it is; without VISE no profile is made.
        vise_profile_for_native(&vise, &config, game);
        assert_eq!(std::fs::read_to_string(&out).unwrap(), made);
        std::fs::remove_file(vise.join("vise_core.dll")).unwrap();
        std::fs::remove_file(&out).unwrap();
        vise_profile_for_native(&vise, &config, game);
        assert!(!out.exists(), "no VISE, no profile");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_profile_follows_a_rebuilt_program_and_replaces_a_broken_one() {
        let dir = std::env::temp_dir().join(format!("victoria-vise-rebuilt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (vise, cache) = (dir.join("vise"), dir.join("cache"));
        std::fs::create_dir_all(vise.join("profiles")).unwrap();
        std::fs::create_dir_all(cache.join("native").join("program")).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"MZ").unwrap();
        // A profile of another title only: it is the pattern all the same.
        std::fs::write(vise.join("profiles").join("1.0.2.1.json"), TEMPLATE.replace("game_scarlett_master.exe", "other.exe")).unwrap();
        let program_path = cache.join("native").join("program").join(GAME);
        let config = Config { game_dir: None, cache_dir: cache.clone(), data_dir: dir.join("data") };
        let game = Path::new("D:/somewhere/game_scarlett_master.exe");
        let out = vise.join("profiles").join("1.0.2.1-native.json");
        // The first start: the engine makes the program only while it runs, so there is nothing to write at first.
        vise_profile_for_native(&vise, &config, game);
        assert!(!out.exists());
        let first = program_for(185_020_416, 0x6AF7_83D4);
        std::fs::write(&program_path, &first).unwrap();
        vise_profile_for_native(&vise, &config, game);
        assert_eq!(json_value(&std::fs::read_to_string(&out).unwrap(), "pe_image_size"), Some("185020416"));
        // The native engine is rebuilt: another header, another profile.
        let second = program_for(185_028_608, 0x6AF7_9000);
        std::fs::write(&program_path, &second).unwrap();
        vise_profile_for_native(&vise, &config, game);
        let made = std::fs::read_to_string(&out).unwrap();
        let hex: String = crate::header::sha256(&second).iter().map(|byte| format!("{byte:02x}")).collect();
        assert_eq!((json_value(&made, "pe_image_size"), json_value(&made, "coff_timestamp")), (Some("185028608"), Some("0x6AF79000")), "{made}");
        assert_eq!(json_value(&made, "sha256"), Some(hex.as_str()));
        // A profile that is not whole is written again.
        std::fs::write(&out, "{}").unwrap();
        vise_profile_for_native(&vise, &config, game);
        assert_eq!(std::fs::read_to_string(&out).unwrap(), made);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn only_a_game_that_was_played_counts() {
        assert_eq!((outcome(Some(0), None), outcome(Some(1), None)), (Ok(0), Ok(1)));
        assert_eq!(outcome(Some(CANNOT), Some("no mesh shaders".into())), Err("no mesh shaders".into()));
        assert!(outcome(Some(CANNOT), None).is_err() && outcome(None, None).is_err());
        assert!(outcome(Some(-1_073_741_819), None).is_err_and(|why| why.contains("0xc0000005")), "a driver that ended it");
    }

    #[test]
    fn a_preparation_says_what_is_left_to_do() {
        let said = |ended| prepared(ended).map_err(|e| e.to_string());
        assert_eq!(said(Ok(0)), Ok(()));
        assert!(said(Ok(NOT_WHOLE)).is_err_and(|e| e.contains("again")));
        assert!(said(Ok(1)).is_err());
        assert_eq!(said(Err("the disk is full".into())), Err("nothing was prepared for Native: the disk is full".into()));
    }

    #[test]
    fn what_was_told_this_engine_is_told_the_other_by_its_names() {
        let told = told(|name| match name {
            "VICKI_DLSS_PATH" => Some(r"D:\dlss".into()),
            "VICKI_FSR_PATH" => Some(" ".into()),
            "VICKI_VSYNC" => Some("1".into()),
            _ => None,
        });
        assert_eq!(told, [("VICKI_NATIVE_DLSS_PATH", r"D:\dlss".to_owned()), ("VICKI_NATIVE_NO_TEARING", "1".to_owned())]);
    }

    #[test]
    fn the_command_line_is_said_in_its_words() {
        let title_args = ["-skipToIIS".to_owned()];
        let told = as_asked(&Asked { series_s: Some(true), stream_budget: Some(4000), card_budget: None, title_args: &title_args });
        let told: Vec<(&str, &str)> = told.iter().map(|(name, value)| (*name, value.as_str())).collect();
        assert_eq!(told, [("VICKI_NATIVE_CONSOLE", "series-s"), ("VICKI_NATIVE_STREAM_BUDGET_MB", "4000"), ("VICKI_NATIVE_SKIP_INTRO", "on")]);
    }

    #[test]
    fn the_other_engine_is_off_by_itself() {
        // (No test sets the switch.)
        let asked = Asked { series_s: None, stream_budget: None, card_budget: None, title_args: &[] };
        assert!(std::env::var_os(SWITCH).is_some() || play(Path::new("no game here"), &asked).is_none());
        assert!(as_asked(&asked).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn two_of_this_engine_may_play_and_the_other_one_keeps_them_out() {
        use std::os::windows::fs::OpenOptionsExt;
        let at = std::env::temp_dir().join(format!("victoria-native-hold-{}", std::process::id()));
        std::fs::create_dir_all(&at).unwrap();
        let playing = at.join("playing");
        let two = [held(&playing).unwrap(), held(&playing).unwrap()];
        assert!(two.iter().all(Option::is_some));
        let alone = || std::fs::File::options().write(true).create(true).truncate(true).share_mode(0).open(&playing);
        assert!(alone().is_err(), "the other engine waits for both");
        drop(two);
        let other = alone().unwrap();
        assert!(held(&playing).is_err_and(|why| why.contains("running already")));
        drop(other);
        std::fs::remove_dir_all(&at).unwrap();
    }
}
