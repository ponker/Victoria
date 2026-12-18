//! Whether the game is up, so the launcher can show "Running" and offer Stop, and stop drawing its live
//! backdrop.
//!
//! The backdrop is redrawn twenty times a second by something other than a GPU, and this machine is
//! already GPU-bound at 90â€“100 % while the game runs (see the vault: "Settled: GPU-bound"). Drawing a
//! sunset behind a window nobody is looking at is pure waste, so the animation stops while the title is
//! up and picks straight back up, at the phase it left, when it closes.
//!
//! The test is by image name: on Windows process images are case-insensitive ASCII, so `victoria.exe`,
//! `VICTORIA.EXE` and `Victoria.Exe` all match the one name below. It looks desktop-wide on purpose â€” the
//! title may also have been started from `Play-Victoria.cmd` or by hand, and a second launcher, an editor, or a
//! debugger all see the same desktop.

/// The title's image name. Matched case-insensitively: the release runs `bin\victoria.exe`, and
/// `larp.exe` is the older runtime it kept beside it (`larp-preview8.exe` does not count â€” it is not
/// running).
pub const GAME_IMAGE: &str = "victoria.exe";

/// How often the process list is looked at. Cheap, but no need to do it every frame.
const POLL: std::time::Duration = std::time::Duration::from_millis(500);

#[cfg(windows)]
mod sys {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    /// The kernel's `PROCESSENTRY32W`, field for field: `dwSize`, `cntUsage`, `th32ProcessID`,
    /// `th32DefaultHeapID` (`ULONG_PTR`), `th32ModuleID`, `cntThreads`, `th32ParentProcessID`,
    /// `pcPriClassBase`, `dwFlags`, `szExeFile[MAX_PATH]`. `CreateToolhelp32Snapshot` answers only when `dwSize`
    /// is exactly this size and fills `szExeFile` at its offset in *this* layout - reading it at any other offset
    /// hands back whatever padding is there, empty names included, and the title is never seen.
    #[repr(C)]
    struct ProcessEntry {
        size: u32,
        usage: u32,
        id: u32,
        default_heap: usize,
        module: u32,
        threads: u32,
        parent: u32,
        class_base: i32,
        flags: u32,
        exe: [u16; 260],
    }

    unsafe extern "system" {
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> *mut core::ffi::c_void;
        fn Process32FirstW(snapshot: *mut core::ffi::c_void, entry: *mut ProcessEntry) -> i32;
        fn Process32NextW(snapshot: *mut core::ffi::c_void, entry: *mut ProcessEntry) -> i32;
        fn CloseHandle(handle: *mut core::ffi::c_void) -> i32;
    }

    const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;

    /// True if any process on the desktop has this image name, compared as Windows compares them.
    pub fn is_running(image: &str) -> bool {
        !pids(image).is_empty()
    }

    /// The process ids whose image name is `image`, compared as Windows compares them.
    pub fn pids(image: &str) -> Vec<u32> {
        snapshot().into_iter().filter(|(name, _)| name.eq_ignore_ascii_case(image)).map(|(_, id)| id).collect()
    }

    /// The image name and id of every process on the desktop, read at once, or none if the table cannot be
    /// read. One read answers both "is it up" and "what are its ids".
    pub fn snapshot() -> Vec<(String, u32)> {
        let table = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
        if table.is_null() || table as usize == usize::MAX {
            return Vec::new();
        }
        let mut entry: ProcessEntry = unsafe { std::mem::zeroed() };
        entry.size = std::mem::size_of::<ProcessEntry>() as u32;

        let mut found = Vec::new();
        let mut ok = unsafe { Process32FirstW(table, &mut entry) } != 0;
        while ok {
            let len = entry.exe.iter().position(|&c| c == 0).unwrap_or(entry.exe.len());
            let name = OsString::from_wide(&entry.exe[..len]);
            found.push((name.to_string_lossy().into_owned(), entry.id as u32));
            ok = unsafe { Process32NextW(table, &mut entry) } != 0;
        }
        unsafe { CloseHandle(table) };
        found
    }
}

#[cfg(not(windows))]
mod sys {
    /// No process table to read: assume the game is up, which stops the backdrop rather than animating
    /// for a window nobody is looking at.
    pub fn is_running(_image: &str) -> bool {
        true
    }

    /// No process table to read: nothing to end by name.
    pub fn pids(_image: &str) -> Vec<u32> {
        Vec::new()
    }

    /// No process table to read.
    pub fn snapshot() -> Vec<(String, u32)> {
        Vec::new()
    }
}

/// Answers "is the game running", and whose processes they are, at most every [`POLL`].
pub struct Watcher {
    pids: Vec<u32>,
    checked: Option<std::time::Instant>,
}

impl Watcher {
    pub fn new() -> Self {
        Self { pids: Vec::new(), checked: None }
    }

    /// Whether the title is up, re-reading the process table when the last answer is stale.
    pub fn running(&mut self) -> bool {
        !self.pids().is_empty()
    }

    /// The game's process ids, re-read when the last answer is stale: the title started or stopped, or was
    /// stopped from the launcher, is seen within [`POLL`] rather than when the launch ends.
    pub fn pids(&mut self) -> Vec<u32> {
        let now = std::time::Instant::now();
        let stale = self.checked.map_or(true, |at| now.duration_since(at) >= POLL);
        if stale {
            self.checked = Some(now);
            self.pids = sys::pids(GAME_IMAGE);
        }
        self.pids.clone()
    }

        /// Forgets what was read: after ending the game, the next question asks the table again.
    pub fn forget(&mut self) {
        self.checked = None;
    }
}

/// Ends the game, by name, wherever it was started from: this process and every process it started
/// (`taskkill /T`), so the runtime, the title's threads and any helper go together.
///
/// Ending the launch's own process (`Job::stop`) kills the script that started the runtime; Windows does not
/// always take the runtime's own tree with it, and a title left running is a task bar button and gigabytes of
/// memory nobody wants, with the launcher still saying "Running". This does the rest, and says whether anything
/// was still there.
pub fn end_game(pids: &[u32]) -> Result<bool, String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Stdio;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut ended = false;
        for pid in pids {
            let status = std::process::Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map_err(|e| format!("taskkill did not start: {e}"))?;
            // 128 is what taskkill reports for a process that was not there: already ended.
            ended |= status.success() || status.code() != Some(128);
        }
        Ok(ended)
    }
    #[cfg(not(windows))]
    {
        let _ = pids;
        Err("the game can only be ended by name on Windows".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_game_is_not_named_by_mistake() {
        assert_eq!(GAME_IMAGE, "victoria.exe");
        // Windows compares image names case-insensitively; the launcher must not be caught by its own
        // name, and the game must not be missed because of capitalisation.
        assert!("VICTORIA.EXE".eq_ignore_ascii_case(GAME_IMAGE));
        assert!(!"victoria glass.exe".eq_ignore_ascii_case(GAME_IMAGE));
        assert!(!"victoria launcher.exe".eq_ignore_ascii_case(GAME_IMAGE));
    }

    #[test]
    fn the_watcher_answers_on_its_first_call() {
        let mut watcher = Watcher::new();
        // Must not panic and must return a plain answer before any polling has happened.
        let _ = watcher.running();
    }

    /// The table is read with the kernel's layout, so names come back as names. A wrong `PROCESSENTRY32W` reads
    /// empty or truncated strings and the title is never found - the launcher then says "Ready", offers LAUNCH
    /// STORY, and never shows STOP while the game is up.
    #[test]
    fn the_process_table_holds_real_names() {
        let table = super::sys::snapshot();
        assert!(table.len() > 4, "the process table came back with {} entries", table.len());
        let named = table.iter().filter(|(name, _)| name.to_ascii_lowercase().ends_with(".exe")).count();
        assert!(named > 4, "only {named} of {} entries have a .exe name: {}", table.len(), {
            table.iter().take(6).map(|(n, _)| format!("{n:?}")).collect::<Vec<_>>().join(", ")
        });
        let me = std::env::current_exe().expect("no current exe");
        let name = me.file_name().expect("no file name").to_string_lossy().into_owned();
        assert!(table.iter().any(|(found, _)| found.eq_ignore_ascii_case(&name)), "{name} is not in the table");
    }
}



