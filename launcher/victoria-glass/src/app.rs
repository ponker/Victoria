// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's state and its frame: the backdrop, the bar, and whichever page is showing.

use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use rust_glass::prelude::*;
use rust_glass::winit::window::Window;

use crate::activity::Activity;
use crate::commands;
use crate::runner::{Job, Kind};
use crate::settings::{self, EXPECTED_EXE, Settings};
use crate::shell::{self, Header};
use crate::{assets, fx, intro, pages, scene, theme, window};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Play,
    Settings,
    GameSettings,
    Controls,
    Mods,
    Saves,
    Tools,
    About,
}

/// Something to ask before doing, because it cannot be undone.
pub enum Action {
    Stop,
    Diagnostic,
    /// Turn the experimental native engine on for PLAY, after the first-time box.
    NativeEngine,
}

pub struct Pending {
    pub title: String,
    pub body: String,
    pub confirm: String,
    pub action: Action,
}

/// The state of the mod catalogue's last read.
pub enum CatalogState {
    /// Nothing has been asked for this run; the cached list is on screen.
    Idle,
    /// A read is in flight.
    Reading,
    /// It failed, with the reason. The cached list stays on screen.
    Failed(String),
}

/// Where the catalogue thread leaves its result: `None` until it has finished.
type CatalogSlot = Arc<Mutex<Option<Result<crate::catalog::Catalog, String>>>>;

/// One install, as the page shows it.
#[derive(Clone, Debug)]
pub struct Install {
    /// The catalogue slug this install belongs to, so only its row shows the progress.
    pub slug: String,
    pub name: String,
    /// What it is doing, or why it stopped.
    pub line: String,
    pub done: bool,
}

/// The install thread's copy of the [`Install`] the page reads.
type InstallSlot = Arc<Mutex<Option<Install>>>;

/// Live progress of the hidden shader and pipeline preload the launcher runs before PLAY.
pub struct Preload {
    pub stage: commands::PreloadStage,
    pub made: u64,
    pub total: u64,
    pub percent: u32,
    /// True when the native engine's preparation runs in this window: its shader count is
    /// programs, not kilobytes.
    pub native: bool,
    pub started: Instant,
    /// Morph between the small docked output window (0) and the large expanded one (1).
    pub morph: Spring,
    /// True while the large window is put away in its small home on the right rail.
    pub minimized: bool,
}

impl Preload {
    fn new() -> Self {
        Self {
            stage: commands::PreloadStage::Pipelines,
            made: 0,
            total: 0,
            percent: 0,
            native: false,
            started: Instant::now(),
            morph: Spring::new(0.0),
            minimized: false,
        }
    }

    /// The native engine's preparation: the same window, with its own shader count.
    fn native() -> Self {
        Self { native: true, ..Self::new() }
    }

    fn observe(&mut self, p: commands::PreloadProgress) {
        self.stage = p.stage;
        self.made = p.made;
        self.total = p.total.max(p.made);
        self.percent = p.percent.min(100);
    }
}

/// Everything one install does, in order, reporting each step through `say`.
///
/// The repository is read from the mod's own page when the catalogue has not cached it yet, because
/// the listing's cards do not link repositories.
pub fn run_install(repo: Option<&str>, dest: &std::path::Path, say: &dyn Fn(&str, bool)) -> Result<String, String> {
    run_install_into(repo, Some(dest), None, say)
}

/// Installs a VISE mod's `.asi` plugins and `.luau` scripts into VISE's own folders.
pub fn run_install_vise(
    repo: Option<&str>,
    plugins: &std::path::Path,
    scripts: &std::path::Path,
    say: &dyn Fn(&str, bool),
) -> Result<String, String> {
    run_install_into(repo, None, Some((plugins, scripts)), say)
}

fn run_install_into(
    repo: Option<&str>,
    dest: Option<&std::path::Path>,
    vise: Option<(&std::path::Path, &std::path::Path)>,
    say: &dyn Fn(&str, bool),
) -> Result<String, String> {
    let repo = repo.ok_or("this mod's page has not been read yet. Read the listing again.")?;
    say("Reading the newest release", false);
    let plan = crate::install::plan(repo)?;
    say(&format!("Downloading {} ({:.1} MB)", plan.asset, plan.size as f64 / 1_048_576.0), false);
    let work = crate::install::fresh_work(&plan.asset);
    let staged = crate::install::stage(&plan, &work)?;
    say("Unpacking", false);
    let checked = if staged.verified { "checksum verified" } else { "no checksum published" };
    if let Some((plugins, scripts)) = vise {
        let count = crate::install::place_vise(&staged, plugins, scripts)?;
        let _ = std::fs::remove_dir_all(&work);
        return Ok(format!("VISE: {count} files, {} ({checked})", plan.tag));
    }
    let dest = dest.ok_or("no install destination")?;
    let folder = dest.join(crate::install::install_folder(&staged));
    // Nothing is overwritten without saying so: an earlier copy of the same mod is reported in the
    // line the page keeps, and the files are replaced in place as an update.
    let replaced = crate::install::place(&staged, &folder)?;
    let _ = std::fs::remove_dir_all(&work);
    let into = folder.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(format!(
        "{into}: {} files, {}{} ({checked})",
        staged.files.len(),
        plan.tag,
        if replaced { ", replacing the earlier copy" } else { "" }
    ))
}

impl Pending {
    pub fn new(title: &str, body: impl Into<String>, confirm: &str, action: Action) -> Self {
        Self { title: title.to_string(), body: body.into(), confirm: confirm.to_string(), action }
    }

    pub fn stop() -> Self {
        Self::new("Stop", "Stop what is running? Everything it started is ended.", "Stop", Action::Stop)
    }

    pub fn diagnostic() -> Self {
        Self::new(
            "Run in diagnostic mode",
            "This starts the game with a log file and crash tracing (DRED), a little slower. When the \
             game closes or stops, the logs folder opens.",
            "Start",
            Action::Diagnostic,
        )
    }

    /// The first-time box for the experimental native engine: what the first start costs, what it
    /// needs, what is missing and where the copies of the saves are.
    pub fn native_engine(missing: &[&str], copies: &std::path::Path) -> Self {
        let mut body = String::from(
            "The native engine is experimental and off until you turn it on. Only PLAY uses it: Victoria's usual \
             preload (warm pipelines) is skipped, and its first start makes its shaders and pipelines ready, once \
             for this card. This takes minutes and needs about 11 GB of free disk space in the cache folder. The \
             game must be version 1.0.2.1, and the card needs shader model 6.6, mesh shaders and enhanced \
             barriers. When something is missing, the usual engine starts and says why.\n\nBefore its first start \
             your saves are copied to ",
        );
        body.push_str(&copies.display().to_string());
        body.push('.');
        if !missing.is_empty() {
            body.push_str("\n\nMissing in the native folder: ");
            body.push_str(&missing.join(", "));
            body.push('.');
        }
        Self::new("Use the native engine (experimental)", body, "Use native engine", Action::NativeEngine)
    }
}

pub struct Launcher {
    pub repo: PathBuf,
    pub settings: Settings,
    pub page: Page,
    pub job: Option<Job>,
    pub activity: Activity,
    pub state: String,
    pub log: Vec<String>,
    pub preload: Option<Preload>,
    /// Where the small output window sits in Home's box column this frame. The preload window
    /// morphs from and back into this rectangle.
    pub output_dock: Option<Rect>,
    /// How far the window controls at the top-right corner are shown this frame (0 at rest, 1 in).
    pub controls_open: f32,
    /// The rail entry the sliding highlight sat on last, so it stays there while the info tab is
    /// open and the button can return to it.
    pub rail_at: usize,
    pub last_exit: Option<i32>,
    pub diagnostic: bool,
    /// The game's processes, as the process table last said: the title may run under a launch whose script has
    /// ended, or have been started from `Play-Victoria.cmd` by hand.
    pub game: crate::game::Watcher,
    /// Whether the game's window was open at the last look, so the launcher minimises once when
    /// it opens and not again after the user brings the launcher back.
    game_window: bool,
    /// The window's large task bar icon, loaded from `victoria-icon.ico` once the window exists, so the task bar
    /// button carries Victoria's mark at both sizes (see `share_icons`).
    taskbar_icon: std::sync::OnceLock<usize>,
    small_icon: std::sync::OnceLock<usize>,
    /// A line the launcher wanted to say, and when it started saying it.
    pub note: Option<(String, Instant)>,
    pub pending: Option<Pending>,
    /// Whether the question on screen is open, so it can animate out after an answer.
    pub asking: bool,
    // What the pages keep between frames.
    pub mods: Option<Vec<crate::mods::ModRow>>,
    /// Which Mods tab is showing and what its lists are searched by.
    pub mods_tab: usize,
    pub mods_query: String,
    pub saves: Option<Vec<crate::saves::Container>>,
    /// The mod catalogue from allgta6mods, and how the last read of it went.
    pub catalog: Option<crate::catalog::Catalog>,
    pub catalog_state: CatalogState,
    /// What the browse list is filtered and searched by.
    pub catalog_query: String,
    pub catalog_compatible_only: bool,
    /// The read in flight, if one is: see `read_catalog`.
    catalog_job: Option<CatalogSlot>,
    /// The install in flight, both here and on its own thread.
    pub installing: Option<Install>,
    install_slot: InstallSlot,
    /// The slug whose finished note has already been shown.
    install_settled: Option<String>,
    // Artwork.
    /// The shared soft radial glow, uploaded once at setup and reused for the live backdrop,
    /// the intro and the page effects.
    glow: Option<ImageId>,
    mark: Option<ImageId>,
    wordmark: Option<ImageId>,
    /// The finished game's logo, drawn small on the bar's breadcrumb.
    game_logo: Option<ImageId>,
    /// The opening title card, played once per launcher run.
    intro: intro::Intro,
    started: Instant,
}

/// The text written to `launcher.log`: the output lines, or a state note when nothing ran.
fn log_text(log: &[String], state: &str, last_switches: &str) -> String {
    let mut text = log.join("\n");
    if text.is_empty() {
        text = format!("Victoria Launcher log\nState: {state}\nLast command: {last_switches}\n");
    }
    text.push('\n');
    text
}

/// Writes `text` to `launcher.log` in `dir`, making the folder when it is missing.
fn write_launcher_log(dir: &std::path::Path, text: &str) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::write(dir.join("launcher.log"), text);
}

/// Adds the job's buffered output lines to the activity clock and the output view.
fn collect_output(job: &Job, activity: &mut Activity, log: &mut Vec<String>) {
    for line in job.drain() {
        activity.observe(&line);
        log.push(line);
    }
}

impl Launcher {
    pub fn new(repo: PathBuf) -> Self {
        Self {
            repo,
            settings: Settings::load(),
            page: Page::Play,
            job: None,
            activity: Activity::load(),
            state: String::new(),
            log: Vec::new(),
            preload: None,
            output_dock: None,
            controls_open: 0.0,
            rail_at: 0,
            last_exit: None,
            diagnostic: false,
            game: crate::game::Watcher::new(),
            game_window: false,
            taskbar_icon: std::sync::OnceLock::new(),
            small_icon: std::sync::OnceLock::new(),
            note: None,
            pending: None,
            asking: false,
            mods: None,
            mods_tab: 0,
            mods_query: String::new(),
            saves: None,
            catalog: crate::catalog::load(),
            catalog_state: CatalogState::Idle,
            catalog_query: String::new(),
            catalog_compatible_only: true,
            catalog_job: None,
            installing: None,
            install_slot: Arc::new(Mutex::new(None)),
            install_settled: None,
            glow: None,
            mark: None,
            wordmark: None,
            game_logo: None,
            intro: intro::Intro::new(),
            started: Instant::now(),
        }
    }

    /// The wordmark, if the artwork loaded.
    pub fn wordmark(&self) -> Option<ImageId> {
        self.wordmark
    }

    /// The shared radial glow texture, if setup has run.
    pub fn glow(&self) -> Option<ImageId> {
        self.glow
    }

    /// Says something for eight seconds, in the corner of the page or under a card.
    pub fn flash(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), Instant::now()));
    }

    pub fn note(&self) -> Option<&str> {
        self.note.as_ref().filter(|(_, at)| at.elapsed() < Duration::from_secs(8)).map(|(text, _)| text.as_str())
    }

    pub fn open_folder(&mut self, path: PathBuf) {
        let _ = std::fs::create_dir_all(&path);
        #[cfg(windows)]
        let result = Command::new("explorer").arg(&path).spawn();
        #[cfg(not(windows))]
        let result = Command::new("xdg-open").arg(&path).spawn();
        if result.is_err() {
            self.flash(format!("Could not open {}.", path.display()));
        }
    }

    /// Writes the launcher and runtime output to `launcher.log` in the logs folder.
    fn save_log(&self) {
        write_launcher_log(&settings::logs_dir(), &log_text(&self.log, &self.state, &self.settings.last_switches));
    }

    /// Writes the launcher and runtime output to `launcher.log` in the logs folder, then opens it.
    pub fn open_logs(&mut self) {
        self.save_log();
        self.open_folder(settings::logs_dir());
    }

    fn spawn_job(
        &mut self,
        label: &str,
        kind: Kind,
        command: Vec<String>,
        state: &str,
        clear: bool,
        extra_env: &[(String, String)],
    ) {
        if self.job.is_some() {
            self.flash("Something is already running. Stop it first.");
            return;
        }
        if clear {
            self.log.clear();
        }
        self.log.push(format!("> {}", command.join(" ")));
        let envs: Vec<(String, String)> = extra_env.to_vec();
        match Job::spawn_with_env(label.to_string(), kind, &command, &self.repo, &envs) {
            Ok(job) => {
                self.job = Some(job);
                self.state = state.to_string();
                self.last_exit = None;
            }
            Err(why) => {
                self.log.push(why);
                self.state = "Could not start".to_string();
            }
        }
    }

    pub fn start_play(&mut self, diagnostic: bool) {
        if self.job.is_some() {
            self.flash("Something is already running. Stop it first.");
            return;
        }
        if !settings::game_exe_present(&self.settings.game_dir) {
            self.flash(format!("Choose the game folder first: {EXPECTED_EXE} is not there."));
            self.page = Page::Settings;
            return;
        }
        self.diagnostic = diagnostic;
        // Each PLAY starts a fresh output buffer, so launcher.log holds one run's output.
        self.log.clear();
        // Shaders and pipelines warm in the launcher's own hidden preload job; the game
        // starts after it succeeds. With preload off, start the game directly. The native engine
        // has its own preparation (`victoria-native.exe`), so the Classic preload is skipped.
        if self.settings.precompile && !commands::native_chosen(&self.settings) {
            let command = match commands::preload_command(&self.settings, &self.repo) {
                Ok(command) => command,
                Err(why) => {
                    self.state = "Could not start".to_string();
                    self.flash(why);
                    return;
                }
            };
            self.settings.last_switches = command.join(" ");
            let _ = self.settings.save();
            self.preload = Some(Preload::new());
            let env = commands::preload_env(&self.settings, &self.repo, diagnostic);
            self.spawn_job("preload", Kind::Preload, command, "Preparing pipelines", true, &env);
            if self.job.is_none() {
                self.preload = None;
            }
        } else {
            self.start_game_job(diagnostic);
        }
    }

    /// Starts the playable game launch, after the hidden preload has finished (or with preload off).
    fn start_game_job(&mut self, diagnostic: bool) {
        let preloaded = self.settings.precompile && !commands::native_chosen(&self.settings);
        let command = match commands::play_command(&self.settings, &self.repo, preloaded) {
            Ok(command) => command,
            Err(why) => {
                self.state = "Could not start".to_string();
                self.flash(why);
                return;
            }
        };
        self.settings.last_switches = command.join(" ");
        let _ = self.settings.save();
        let env = commands::base_env(&self.settings, &self.repo, diagnostic);
        self.spawn_job("the game", Kind::Game, command, "Starting", false, &env);
    }

    pub fn save(&mut self) {
        match self.settings.save() {
            Ok(()) => self.flash("Settings saved."),
            Err(why) => self.flash(why),
        }
    }

    /// Reads the mod catalogue now, off the frame thread, and takes the result next frame.
    pub fn read_catalog(&mut self, ctx: &mut rust_glass::prelude::Context) {
        if matches!(self.catalog_state, CatalogState::Reading) {
            return;
        }
        self.catalog_state = CatalogState::Reading;
        let slot: CatalogSlot = Arc::new(Mutex::new(None));
        let written = Arc::clone(&slot);
        std::thread::spawn(move || {
            let result = crate::catalog::fetch();
            if let Ok(mut guard) = written.lock() {
                *guard = Some(result);
            }
        });
        self.catalog_job = Some(slot);
        ctx.request_repaint();
    }

    /// Collects a finished read.
    fn settle_catalog(&mut self) {
        let Some(slot) = &self.catalog_job else { return };
        let Some(result) = slot.lock().ok().and_then(|guard| guard.clone()) else { return };
        self.catalog_job = None;
        match result {
            Ok(catalog) => {
                self.catalog_state = CatalogState::Idle;
                self.flash(format!("Read {} mods from allgta6mods.", catalog.entries.len()));
                self.catalog = Some(catalog);
            }
            Err(why) => {
                self.catalog_state = CatalogState::Failed(why.clone());
                self.flash(why);
            }
        }
    }

    /// Opens a web address in the default browser. Only `http(s)` is passed on.
    pub fn open_url(&mut self, url: &str) {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            self.flash(format!("Not opening {url}: it is not a web address."));
            return;
        }
        #[cfg(windows)]
        let result = Command::new("cmd").args(["/c", "start", "", url]).spawn();
        #[cfg(not(windows))]
        let result = Command::new("xdg-open").arg(url).spawn();
        if result.is_err() {
            self.flash(format!("Could not open {url}."));
        }
    }

    pub fn is_running(&self) -> bool {
        self.job.is_some()
    }

    /// Whether the game is up, by the process table: a launch whose script has ended, a title started from
    /// `Play-Victoria.cmd` or by hand, and one stopped outside the launcher all answer as they are, within half a
    /// second.
    pub fn game_running(&mut self) -> bool {
        self.game.running()
    }

    /// Whether the launcher's own launch is still going: the script that warms pipelines and then starts the
    /// title, before the title's process exists. STOP belongs on screen from the click, not from the moment
    /// `victoria.exe` appears, which is tens of seconds later on a cold pipeline cache.
    pub fn launching(&self) -> bool {
        self.job.as_ref().is_some_and(|job| {
            matches!(job.kind, crate::runner::Kind::Game | crate::runner::Kind::Preload) && !job.finished
        })
    }

    /// The title is up, or on its way up.
    pub fn game_up(&mut self) -> bool {
        self.game_running() || self.launching()
    }

    /// Follows the game's processes: while one is up the launcher says "Running", and when the launch's last one
    /// ends, the launch ends with it, so a "Stopped" from outside the launcher does not leave it thinking the
    /// game is open.
    ///
    /// The job is only settled once its script has actually ended: "no `victoria.exe` in the table" is what a
    /// launch looks like for its first half minute, and treating that as the end cleared the job, cut its output
    /// off and left the play button saying LAUNCH STORY until the title finally appeared.
    fn settle_game(&mut self) {
        let native = commands::native_chosen(&self.settings);
        let (finished, code, lines) = {
            let Some(job) = self.job.as_mut() else { return };
            if job.kind != crate::runner::Kind::Game {
                return;
            }
            job.poll();
            (job.finished, job.exit, job.drain())
        };
        let running = self.game.running();
        self.game_lines(native, lines);
        // Still warming pipelines or starting the title: the launch goes on.
        if !finished {
            return;
        }
        // The script ended but the title it started is up: the launch ends when the title does.
        if running {
            return;
        }
        // The last lines can still sit in the pipes just after the title leaves the process table:
        // wait for the readers, then take what they sent.
        let lines = {
            let Some(job) = self.job.as_mut() else { return };
            job.join_output();
            job.drain()
        };
        self.game_lines(native, lines);
        self.preload = None;
        self.activity.checkpoint(true);
        self.last_exit = code;
        self.state = match code {
            Some(0) => "Finished".to_string(),
            Some(code) => format!("Stopped (code {code})"),
            None => "Stopped".to_string(),
        };
        let opened = self.diagnostic;
        self.diagnostic = false;
        self.job = None;
        self.game.forget();
        // Every run leaves its output (frame line and frame-time percentiles included) in launcher.log.
        if opened {
            self.open_logs();
        } else {
            self.save_log();
        }
    }

    /// Takes one frame's lines of the playable launch: the activity clock, the log, and (with the
    /// native engine) its progress and state lines. Its preparation is not the usual preload's.
    fn game_lines(&mut self, native: bool, lines: Vec<String>) {
        for line in lines {
            self.activity.observe(&line);
            if native {
                if let Some(progress) = commands::preload_progress(&line) {
                    let preload = self.preload.get_or_insert_with(Preload::native);
                    preload.observe(progress);
                    self.state = match preload.stage {
                        commands::PreloadStage::Shaders => format!(
                            "Preparing shaders - {} of {} programs ({}%)",
                            preload.made, preload.total, preload.percent
                        ),
                        commands::PreloadStage::Pipelines => format!(
                            "Preparing pipelines - {} of {} ({}%)",
                            preload.made, preload.total, preload.percent
                        ),
                    };
                }
                if let Some(said) = commands::native_said(&line) {
                    match said {
                        commands::NativeSaid::Asked => self.state = "Starting game".to_string(),
                        commands::NativeSaid::Prepares => {
                            let _ = self.preload.get_or_insert_with(Preload::native);
                            self.state = "Preparing shaders".to_string();
                        }
                        commands::NativeSaid::Begins => {
                            self.preload = None;
                            self.state = "Running".to_string();
                        }
                        commands::NativeSaid::Ended { .. } => {}
                        commands::NativeSaid::Unused(why) => {
                            self.preload = None;
                            self.state = "Starting game".to_string();
                            self.flash(format!("Native engine not used: {why}. The usual engine starts."));
                        }
                    }
                }
            }
            self.log.push(line);
        }
    }

    /// Follows the hidden preload job: its output becomes live progress, and the game starts when it finishes.
    fn settle_preload(&mut self) {
        let Some(job) = self.job.as_mut() else { return };
        if job.kind != crate::runner::Kind::Preload {
            return;
        }
        job.poll();
        let lines = job.drain();
        let finished = job.finished;
        let code = job.exit;
        for line in lines {
            if let Some(progress) = commands::preload_progress(&line) {
                if let Some(preload) = self.preload.as_mut() {
                    preload.observe(progress);
                    self.state = match preload.stage {
                        commands::PreloadStage::Shaders => format!(
                            "Preparing shaders - {} of {} KB ({}%)",
                            preload.made, preload.total, preload.percent
                        ),
                        commands::PreloadStage::Pipelines => format!(
                            "Preparing pipelines - {} of {} ({}%)",
                            preload.made, preload.total, preload.percent
                        ),
                    };
                }
            }
            self.log.push(line);
        }
        if !finished {
            return;
        }
        self.job = None;
        self.preload = None;
        if code == Some(0) {
            self.log.push("Preload finished. Starting the game...".to_string());
            self.start_game_job(self.diagnostic);
        } else {
            let opened = self.diagnostic;
            self.diagnostic = false;
            self.last_exit = code;
            self.state = match code {
                Some(code) => format!("Preload failed (code {code})"),
                None => "Preload failed".to_string(),
            };
            self.flash("Shader and pipeline preload failed. The game was not started.");
            if opened {
                self.open_logs();
            }
        }
    }

    /// Ends the game, wherever it was started from, and the launch that started it: what STOP says it does. The
    /// script that started the runtime is ended first, then the game by name, since Windows does not always take
    /// the game's own tree with the script (see `game::end_game`).
    pub fn stop_game(&mut self) {
        let pids = self.game.pids();
        let kind = self.job.as_ref().map(|job| job.kind);
        if let Some(job) = &mut self.job {
            job.stop();
        }
        if !pids.is_empty() {
            if let Err(why) = crate::game::end_game(&pids) {
                self.flash(why);
            }
        }
        if kind == Some(Kind::Game) {
            if let Some(job) = &mut self.job {
                job.join_output();
                collect_output(job, &mut self.activity, &mut self.log);
            }
        }
        self.game.forget();
        if matches!(kind, Some(crate::runner::Kind::Game) | Some(crate::runner::Kind::Preload)) {
            // The native engine's preparation shows in the same window, tied to the game job.
            self.preload = None;
            self.state = "Stopped".to_string();
            self.last_exit = None;
            self.job = None;
            // A stopped run saves what it printed so far.
            if kind == Some(Kind::Game) {
                self.save_log();
            }
        }
    }
    /// Collects what the child said, and notices when it ended.
    fn settle(&mut self) {
        let Some(job) = &mut self.job else { return };
        // The game and preload jobs have their own settling (the title may outlive its script).
        if matches!(job.kind, crate::runner::Kind::Game | crate::runner::Kind::Preload) {
            return;
        }
        let ended = job.poll();
        for line in job.drain() {
            self.activity.observe(&line);
            self.log.push(line);
        }
        if let Some(code) = ended {
            self.activity.checkpoint(true);
            self.last_exit = code;
            self.state = match code {
                Some(0) => "Finished".to_string(),
                Some(code) => format!("Stopped (code {code})"),
                None => "Stopped".to_string(),
            };
            let opened = self.diagnostic;
            self.diagnostic = false;
            self.job = None;
            if opened {
                self.open_logs();
            }
        }
    }

    /// The mod one install is working on, if any.
    pub fn install_of(&self, slug: &str) -> Option<&Install> {
        self.installing.as_ref().filter(|i| i.slug == slug)
    }

    /// Starts installing `entry`: its page's repository, its newest release, and its LARP archive.
    ///
    /// All of it runs on a thread of its own, so the page keeps drawing while a download runs. The
    /// result is taken by `settle_install`.
    pub fn start_install(&mut self, entry: &crate::catalog::Entry) {
        if self.installing.is_some() {
            self.flash("One install at a time: wait for the one running.");
            return;
        }
        // VISE mods install into VISE's own plugin and script folders when VISE is installed.
        let vise_route = if entry.support() == crate::catalog::Support::Vise {
            match crate::mods::vise_install_dirs(&self.repo) {
                Ok(Some(dirs)) => Some((dirs.plugins_dir, dirs.scripts_dir)),
                Ok(None) => {
                    self.flash("VISE is not installed beside victoria.exe. Install VISE to add plugins and scripts.");
                    return;
                }
                Err(why) => {
                    self.flash(format!("VISE: {why}"));
                    return;
                }
            }
        } else {
            None
        };
        let slug = entry.slug.clone();
        let repo_hint = entry.repo.clone();
        let entry_name = entry.name.clone();
        let dest = crate::settings::mods_dir_of(&self.settings, &self.repo);
        let shared = Arc::clone(&self.install_slot);
        if let Ok(mut guard) = shared.lock() {
            *guard = Some(Install {
                slug: slug.clone(),
                name: entry_name,
                line: "Reading the mod's page".into(),
                done: false,
            });
        }
        self.installing = Some(Install {
            slug: slug.clone(),
            name: entry.name.clone(),
            line: "Reading the mod's page".into(),
            done: false,
        });
        self.install_settled = None;
        let slot = Arc::clone(&shared);
        std::thread::spawn(move || {
            // A download runs PowerShell and unpacks, so it needs a child process's stdout and
            // stderr. A windowed program has no console to give it: without these handles the
            // spawn fails outright, so every step says so instead of stopping silently.
            let say = |text: &str, _done: bool| {
                if let Ok(mut guard) = slot.lock()
                    && let Some(install) = guard.as_mut()
                {
                    install.line = text.to_string();
                }
            };
            let result = match crate::install::pipe_children() {
                Ok(()) => match &vise_route {
                    Some((plugins, scripts)) => run_install_vise(
                        if repo_hint.is_empty() { None } else { Some(repo_hint.as_str()) },
                        plugins,
                        scripts,
                        &say,
                    ),
                    None => run_install(
                        if repo_hint.is_empty() { None } else { Some(repo_hint.as_str()) },
                        &dest,
                        &say,
                    ),
                },
                Err(why) => Err(why),
            };
            crate::install::release_console();
            if let Ok(mut guard) = slot.lock() {
                if let Some(install) = guard.as_mut() {
                    install.done = true;
                    install.line = match &result {
                        Ok(done) => done.clone(),
                        Err(why) => format!("Not installed: {why}"),
                    };
                }
            }
        });
    }

    /// Takes install progress, and the finished note, from the install thread.
    fn settle_install(&mut self) {
        let shared = match self.install_slot.lock() {
            Ok(guard) => guard.as_ref().cloned(),
            Err(_) => None,
        };
        let Some(shared) = shared else { return };
        if let Some(install) = self.installing.as_mut() {
            install.line = shared.line.clone();
            install.done = shared.done;
        }
        if shared.done && self.install_settled.as_deref() != Some(shared.slug.as_str()) {
            self.install_settled = Some(shared.slug.clone());
            self.flash(shared.line.clone());
            // A finished install clears itself, so the next one can start.
            self.installing = None;
            if let Ok(mut slot) = self.install_slot.lock() {
                *slot = None;
            }
        }
    }
}

impl App for Launcher {
    fn window_created(&mut self, window: &Window) {
        // No title bar: the launcher draws its own bar, in the corner above the pages.
        window::claim(window);
        // The task bar reads the window's icons when it first draws the button, before the window is shown, so the
        // large one is set here. winit set the small icon; Windows would fill the large one from the executable's
        // default, which is what showed a second task bar button beside the game's.
        #[cfg(windows)]
        {
            use rust_glass::winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
            use windows_sys::Win32::Foundation::{LPARAM, WPARAM};
            use windows_sys::Win32::UI::WindowsAndMessaging::{ICON_BIG, ICON_SMALL, SendMessageW, WM_SETICON};
            let Ok(handle) = window.window_handle() else { return };
            let RawWindowHandle::Win32(win32) = handle.as_raw() else { return };
            crate::load_taskbar_icon(&self.taskbar_icon, &self.small_icon);
            // windows-sys 0.61 spells these `*mut c_void` and plain integers, not tuple structs.
            for (which, icon) in [(ICON_BIG, self.taskbar_icon.get()), (ICON_SMALL, self.small_icon.get())] {
                let Some(&icon) = icon else { continue };
                unsafe {
                    SendMessageW(
                        win32.hwnd.get() as *mut core::ffi::c_void,
                        WM_SETICON,
                        which as WPARAM,
                        icon as LPARAM,
                    )
                };
            }
            log::info!("icon: set on the launcher's window, large and small");
        }
    }

    fn setup(&mut self, ctx: &mut Context) {
        let assets = self.repo.join("assets");
        self.glow = Some(fx::glow_texture(ctx));
        self.mark = assets::upload_trimmed(ctx, &assets.join("victoria-logo.png"));
        self.wordmark = assets::upload_png(ctx, &assets.join("victoria-wordmark.png"));
        self.game_logo = assets::upload_trimmed(ctx, &assets.join("game-logo.png"));
    }

    fn close_requested(&mut self, _ctx: &mut Context) -> bool {
        // Closing the window ends what the launcher started, as its own close button does: the launch, and the
        // game itself wherever it was started from, so no window and no task bar button is left behind.
        let game_job = matches!(self.job.as_ref().map(|job| job.kind), Some(Kind::Game));
        if let Some(job) = &mut self.job {
            job.stop();
        }
        let mut game = crate::game::Watcher::new();
        let pids = game.pids();
        if !pids.is_empty() {
            let _ = crate::game::end_game(&pids);
        }
        // A run cut short by closing the launcher still leaves its output in launcher.log.
        if game_job {
            if let Some(job) = &mut self.job {
                job.join_output();
                collect_output(job, &mut self.activity, &mut self.log);
            }
            self.save_log();
        }
        true
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        // Headless hosts do not call setup; live hosts do, before the first update. Making this
        // lazy keeps both paths identical and costs one comparison per frame.
        if self.glow.is_none() {
            self.setup(ctx);
        }
        theme::install(ctx, &self.settings.glass);
        self.settle();
        self.settle_catalog();
        self.settle_install();
        // The hidden preload's progress comes first; it starts the game when it succeeds.
        self.settle_preload();
        // The game's processes are remembered after the launch settles: see `settle_game`.
        self.settle_game();
        // The launcher steps out of the title's way: when the game's window opens, it goes to
        // the task bar, where the runtime's matching task bar identity puts it under one icon
        // with the game. It stays up once the user brings it back while the game runs.
        let game_window = self.game.window_open();
        if game_window && !self.game_window {
            window::minimise(ctx.window);
        }
        self.game_window = game_window;

        // The intro overlay sits above the whole launcher. While it is up, page input is muted so
        // a click that dismisses the intro can never also press a control underneath.
        let intro_active = self.intro.active(ctx);
        let intro_view = if intro_active { self.intro.view(ctx) } else { None };
        if intro_active {
            ctx.input.pressed = false;
            ctx.input.released = false;
            ctx.input.secondary_clicked = false;
            ctx.input.double_clicked = false;
            ctx.input.scroll = Vec2::ZERO;
            ctx.input.keys.clear();
            ctx.input.text.clear();
        }

        let time = ctx.time as f32;
        // The live backdrop is vector geometry drawn on the GPU every frame, at the window's own
        // resolution, so it needs no CPU rasterisation pass or texture upload.
        if let Some(glow) = self.glow {
            let screen = ctx.screen;
            let mut painter = ctx.background();
            scene::paint(&mut painter, screen, time, glow);
        }

        let mut page = self.page;
        let mut header = Header { page: &mut page, glow: self.glow, controls_open: 0.0, rail_at: self.rail_at };
        let body = shell::header(ctx, &mut header);
        self.controls_open = header.controls_open;
        self.rail_at = header.rail_at;
        self.page = page;

        // Only Home lays the dock out; other pages must not reuse the rect it left behind.
        self.output_dock = None;
        match self.page {
            Page::Play => pages::play(self, ctx, body),
            Page::Settings => pages::settings(self, ctx, body),
            Page::GameSettings => pages::game_settings(self, ctx, body),
            Page::Controls => pages::controls(self, ctx, body),
            Page::Mods => pages::mods(self, ctx, body),
            Page::Saves => pages::saves(self, ctx, body),
            Page::Tools => pages::tools(self, ctx, body),
            Page::About => pages::about(self, ctx, body),
        }
        // Drawn last so the edges sit above the pages, after their widgets have taken their input.
        shell::edges(ctx);
        if self.preload.is_some() {
            pages::preload_overlay(self, ctx);
        }
        pages::ask(self, ctx);

        if let (Some(view), Some(glow)) = (intro_view, self.glow) {
            let screen = ctx.screen;
            intro::paint(ctx, screen, time, glow, self.mark, &view);
        }

        // The scene runs continuously at its own rate; the intro animates at display pace.
        let fps = if intro_active { 60.0 } else { scene::FPS };
        ctx.request_repaint_after(Duration::from_millis((1000.0 / fps) as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::{log_text, write_launcher_log};

    #[test]
    fn launcher_log_keeps_the_run_output() {
        let log = vec![
            "> victoria.exe run game.exe".to_string(),
            "frame times over 5.0 s, 98 frames: median 48.1 ms, 95th percentile 70.0, 99th 96.2, longest 107.4; \
             2 over 100 ms, 0 over 1 s; host pipelines 0 queued, 0.0 made a second; commit left 7.1 GB"
                .to_string(),
        ];
        let text = log_text(&log, "Finished", "victoria.exe run game.exe");
        assert_eq!(text, format!("{}\n", log.join("\n")));
    }

    #[test]
    fn launcher_log_without_output_names_the_state() {
        assert_eq!(
            log_text(&[], "Finished", "victoria.exe run game.exe"),
            "Victoria Launcher log\nState: Finished\nLast command: victoria.exe run game.exe\n\n"
        );
    }

    #[test]
    fn launcher_log_is_written_into_its_folder() {
        let dir = std::env::temp_dir().join(format!("victoria-glass-log-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let log = vec![
            "> victoria.exe run game.exe".to_string(),
            "frame times over 5.0 s, 98 frames: median 48.1 ms, 95th percentile 70.0, 99th 96.2, longest 107.4; \
             2 over 100 ms, 0 over 1 s; host pipelines 0 queued, 0.0 made a second; commit left 7.1 GB"
                .to_string(),
        ];
        write_launcher_log(&dir, &log_text(&log, "Finished", ""));
        assert_eq!(
            std::fs::read_to_string(dir.join("launcher.log")).unwrap(),
            format!("{}\n", log.join("\n"))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}



