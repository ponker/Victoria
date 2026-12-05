// SPDX-License-Identifier: GPL-3.0-or-later

//! One child process at a time: PLAY, a Tools command or an update. Its merged output arrives line by
//! line on a channel the window drains every frame.

use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Game,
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
    /// PLAY's job object: the game's whole process tree belongs to the launcher and ends with it.
    #[cfg(windows)]
    _tree: Option<tree::Tree>,
}

impl Job {
    pub fn spawn(label: String, kind: Kind, command: &[String], cwd: &Path) -> Result<Self, String> {
        let Some((program, args)) = command.split_first() else {
            return Err("empty command".into());
        };
        let mut cmd = Command::new(program);
        cmd.args(args)
            .current_dir(cwd)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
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
        let tree = (kind == Kind::Game).then(|| tree::Tree::hold(&child)).flatten();
        let (tx, rx) = channel();
        if let Some(out) = child.stdout.take() {
            let tx = tx.clone();
            thread::spawn(move || {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    let _ = tx.send(line);
                }
            });
        }
        if let Some(err) = child.stderr.take() {
            thread::spawn(move || {
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    let _ = tx.send(line);
                }
            });
        }
        Ok(Self {
            label,
            kind,
            started: Instant::now(),
            finished: false,
            exit: None,
            child,
            rx,
            #[cfg(windows)]
            _tree: tree,
        })
    }

    /// The lines that arrived since the last call, in order.
    pub fn drain(&self) -> Vec<String> {
        self.rx.try_iter().collect()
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
/// crashes. Whatever the child starts (PowerShell's `leonida.exe`, the game) is in it too.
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
