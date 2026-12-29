// SPDX-License-Identifier: GPL-3.0-or-later

//! Local time in playable launches started through Victoria. Preload is excluded.

use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct SavedActivity {
    seconds: u64,
    last_started: Option<u64>,
}

pub struct Activity {
    saved: SavedActivity,
    path: PathBuf,
    checkpoint: Option<Instant>,
}

impl Activity {
    pub fn load() -> Self {
        let path = crate::settings::config_dir().join("activity.json");
        Self::from_path(path)
    }

    fn from_path(path: PathBuf) -> Self {
        let saved = std::fs::read(&path).ok().and_then(|bytes| serde_json::from_slice(&bytes).ok()).unwrap_or_default();
        Self { saved, path, checkpoint: None }
    }

    /// Start only after the separate preload has completed.
    pub fn observe(&mut self, line: &str) {
        if line.trim() == "Starting game..." { self.start(); }
    }

    fn start(&mut self) {
        if self.checkpoint.is_some() { return; }
        self.checkpoint = Some(Instant::now());
        self.saved.last_started = SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs());
        let _ = self.write();
    }

    /// Periodically retain elapsed time, so an interrupted launcher loses at most one interval.
    pub fn checkpoint(&mut self, force: bool) {
        let Some(start) = self.checkpoint else { return };
        let elapsed = start.elapsed();
        if !force && elapsed.as_secs() < 30 { return; }
        self.saved.seconds = self.saved.seconds.saturating_add(elapsed.as_secs());
        self.checkpoint = if force { None } else { Some(start + std::time::Duration::from_secs(elapsed.as_secs())) };
        let _ = self.write();
    }

    pub fn seconds(&self) -> u64 {
        self.saved.seconds.saturating_add(self.checkpoint.map_or(0, |start| start.elapsed().as_secs()))
    }

    pub fn last_started(&self) -> Option<u64> { self.saved.last_started }

    fn write(&self) -> std::io::Result<()> { write_activity(&self.path, &self.saved) }
}

impl Drop for Activity {
    fn drop(&mut self) { self.checkpoint(true); }
}

fn write_activity(path: &Path, saved: &SavedActivity) -> std::io::Result<()> {
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    let bytes = serde_json::to_vec_pretty(saved).map_err(std::io::Error::other)?;
    let temporary = path.with_extension("json.tmp");
    std::fs::write(&temporary, bytes)?;
    std::fs::rename(temporary, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preload_does_not_start_activity() {
        let dir = std::env::temp_dir().join(format!("victoria-preload-test-{}", std::process::id()));
        let mut activity = Activity::from_path(dir.join("activity.json"));
        activity.observe("Preparing previously recorded pipelines before play...");
        activity.observe("title 7952987A");
        assert!(activity.checkpoint.is_none());
        assert_eq!(activity.last_started(), None);
        activity.observe("Starting game...");
        assert!(activity.checkpoint.is_some());
        assert!(activity.last_started().is_some());
        activity.checkpoint(true);
        let loaded = Activity::from_path(dir.join("activity.json"));
        assert_eq!(loaded.last_started(), activity.last_started());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn saved_activity_round_trips_and_missing_file_is_empty() {
        let dir = std::env::temp_dir().join(format!("victoria-activity-test-{}", std::process::id()));
        let path = dir.join("activity.json");
        let mut activity = Activity::from_path(path.clone());
        assert_eq!(activity.seconds(), 0);
        assert_eq!(activity.last_started(), None);
        activity.saved.seconds = 125;
        activity.saved.last_started = Some(1_700_000_000);
        activity.write().unwrap();
        let loaded = Activity::from_path(path);
        assert_eq!(loaded.seconds(), 125);
        assert_eq!(loaded.last_started(), Some(1_700_000_000));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
