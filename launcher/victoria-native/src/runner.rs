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
