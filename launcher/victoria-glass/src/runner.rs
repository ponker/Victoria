// SPDX-License-Identifier: GPL-3.0-or-later

//! One child process at a time: PLAY, a Tools command or an update. Its merged output arrives line by
//! line on a channel the window drains every frame.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Instant;

/// The output view is plain text. Strip terminal CSI commands (including
/// color and reset) while keeping Unicode and ordinary square brackets.
fn plain_line(bytes: &[u8]) -> String {
    let bytes = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
    let mut plain = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i..].starts_with(b"\x1b[") {
            let mut end = i + 2;
            while bytes.get(end).is_some_and(|b| (0x20..=0x3f).contains(b)) {
                end += 1;
            }
            if bytes.get(end).is_some_and(|b| (0x40..=0x7e).contains(b)) {
                i = end + 1;
                continue;
            }
        }
        if bytes[i] != 0x1b {
            plain.push(bytes[i]);
        }
        i += 1;
    }
    String::from_utf8_lossy(&plain).into_owned()
}

fn is_victoria_var(key: &std::ffi::OsStr) -> bool {
    key.to_string_lossy().to_ascii_uppercase().starts_with("VICKI_")
}

fn forward_lines(mut reader: impl BufRead, tx: Sender<String>) {
    let mut line = Vec::new();
    while let Ok(1..) = reader.read_until(b'\n', &mut line) {
        if tx.send(plain_line(&line)).is_err() {
            break;
        }
        line.clear();
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Game,
    /// The hidden shader and pipeline preload the launcher runs before PLAY.
    Preload,
    Tool,
    Update,
}

pub struct Job {
    pub label: String,
    pub kind: Kind,
    pub started: Instant,
    pub finished: bool,
    pub exit: Option<i32>,
    child: Child,
    rx: Receiver<String>,
    /// The stdout and stderr readers; joined once the child and its tree have ended.
    readers: Vec<thread::JoinHandle<()>>,
    /// PLAY's job object: the game's whole process tree belongs to the launcher and ends with it.
    #[cfg(windows)]
    _tree: Option<tree::Tree>,
}

impl Job {
    pub fn spawn(label: String, kind: Kind, command: &[String], cwd: &Path) -> Result<Self, String> {
        Self::spawn_with_env(label, kind, command, cwd, &[])
    }

    pub fn spawn_with_env(
        label: String,
        kind: Kind,
        command: &[String],
        cwd: &Path,
        envs: &[(String, String)],
    ) -> Result<Self, String> {
        let Some((program, args)) = command.split_first() else {
            return Err("empty command".into());
        };
        let mut cmd = Command::new(program);
        cmd.args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // Like Mandy's old launcher: never let a VICKI_* variable left in the user's
        // shell override the bench defaults or the launcher's own values.
        for (key, _) in std::env::vars_os() {
            if is_victoria_var(&key) {
                cmd.env_remove(&key);
            }
        }
        for (name, value) in envs {
            cmd.env(name, value);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }
        let mut child = cmd.spawn().map_err(|e| format!("Could not start: {e}"))?;
        // shortcut: the child is put in the job just after it starts, not suspended; PowerShell takes far longer
        // than that before it starts the game, so the game is always inside.
        #[cfg(windows)]
        let tree = matches!(kind, Kind::Game | Kind::Preload).then(|| tree::Tree::hold(&child)).flatten();
        let (tx, rx) = channel();
        let mut readers = Vec::new();
        if let Some(out) = child.stdout.take() {
            let tx = tx.clone();
            readers.push(thread::spawn(move || forward_lines(BufReader::new(out), tx)));
        }
        if let Some(err) = child.stderr.take() {
            readers.push(thread::spawn(move || forward_lines(BufReader::new(err), tx)));
        }
        Ok(Self {
            label,
            kind,
            started: Instant::now(),
            finished: false,
            exit: None,
            child,
            rx,
            readers,
            #[cfg(windows)]
            _tree: tree,
        })
    }

    /// The lines that arrived since the last call, in order.
    pub fn drain(&self) -> Vec<String> {
        self.rx.try_iter().collect()
    }

    /// Waits for the output readers to finish, once the child and everything it started have ended.
    pub fn join_output(&mut self) {
        for reader in self.readers.drain(..) {
            let _ = reader.join();
        }
    }

    /// Checks whether the child ended; returns the exit code the first time it did.
    pub fn poll(&mut self) -> Option<Option<i32>> {
        if self.finished {
            return None;
        }
        match self.child.try_wait() {
            Ok(Some(status)) => {
                self.finished = true;
                self.exit = status.code();
                Some(self.exit)
            }
            Ok(None) => None,
            Err(_) => {
                self.finished = true;
                Some(None)
            }
        }
    }

    pub fn stop(&mut self) {
        if self.finished {
            return;
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let _ = Command::new("taskkill")
                .args(["/PID", &self.child.id().to_string(), "/T", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        #[cfg(not(windows))]
        {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
        self.finished = true;
    }
}

/// A Windows job object that kills what is in it when its last handle closes: the launcher's, when it exits or
/// crashes. Whatever the child starts (PowerShell's `victoria.exe`, the game) is in it too.
#[cfg(windows)]
mod tree {
    use std::os::windows::io::AsRawHandle;
    use std::process::Child;
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject,
    };

    pub struct Tree(HANDLE);

    impl Tree {
        /// `None` when Windows refuses; the game then runs as before, only not tied to the launcher.
        pub fn hold(child: &Child) -> Option<Self> {
            // SAFETY: plain Win32 calls on a new job handle we own and the child's live process handle.
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if job.is_null() {
                    return None;
                }
                let tree = Tree(job);
                let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let set = SetInformationJobObject(
                    job,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                (set != 0 && AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) != 0).then_some(tree)
            }
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            // SAFETY: our own handle, closed once.
            unsafe { CloseHandle(self.0) };
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::tree::Tree;
    use std::process::Command;
    use std::time::{Duration, Instant};

    /// The launcher's handle closing (it exits or crashes) ends what PLAY started.
    #[test]
    fn closing_the_tree_ends_the_game() {
        let mut child = Command::new("ping").args(["-n", "60", "127.0.0.1"]).spawn().unwrap();
        let tree = Tree::hold(&child).expect("a job object");
        assert!(child.try_wait().unwrap().is_none());
        drop(tree);
        let start = Instant::now();
        while child.try_wait().unwrap().is_none() {
            assert!(start.elapsed() < Duration::from_secs(5), "still running after the tree closed");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

#[cfg(test)]
mod output_tests {
    use super::*;

    #[test]
    fn output_removes_terminal_colors_and_preserves_unicode() {
        let (tx, rx) = channel();
        let trace = "\x1b[2m2026-12-14T10:44:00Z\x1b[0m \x1b[32mINFO\x1b[0m [GPU] Café — 29.5 fps\r\n";
        forward_lines(trace.as_bytes(), tx);
        assert_eq!(
            rx.into_iter().collect::<Vec<_>>(),
            ["2026-12-14T10:44:00Z INFO [GPU] Café — 29.5 fps"]
        );
    }

    #[test]
    fn an_invalid_byte_does_not_stop_reading_the_output() {
        let (tx, rx) = channel();
        forward_lines(&b"bad \xff\r\nnext line"[..], tx);
        assert_eq!(rx.into_iter().collect::<Vec<_>>(), ["bad �", "next line"]);
    }

    #[test]
    fn inherited_victoria_variables_are_cleared() {
        use std::ffi::OsStr;
        assert!(is_victoria_var(OsStr::new("VICKI_MENU")));
        assert!(is_victoria_var(OsStr::new("vicki_cache_dir")));
        assert!(!is_victoria_var(OsStr::new("MANDY_LAUNCHER")));
        assert!(!is_victoria_var(OsStr::new("victoria_cache_dir")));
        assert!(!is_victoria_var(OsStr::new("NO_COLOR")));
    }
}
