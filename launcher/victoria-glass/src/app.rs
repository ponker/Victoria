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
use crate::shell::{self, Header, RADIUS};
use crate::sunset;
use crate::{assets, pages, theme, window};

/// The backdrop's size in pixels. The scene is rendered per pixel — sky gradient, clouds, stars, lit
/// windows — so this is a real detail budget. At 240x155 whole stars fell between samples and the lit
/// windows smeared into nothing, which is what made it look blurry stretched over a wide window; the
/// stars in particular are only ~6 px wide at 1000 px, so they need the resolution to exist at all.
/// Costs ~20 ms to render, but only at `sunset::FPS`, not per display frame.
const BACKDROP_GRID: (usize, usize) = (1020, 645);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Play,
    Settings,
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
    Tool(&'static str),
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

/// Everything one install does, in order, reporting each step through `say`.
///
/// The repository is read from the mod's own page when the catalogue has not cached it yet, because
/// the listing's cards do not link repositories.
pub fn run_install(repo: Option<&str>, dest: &std::path::Path, say: &dyn Fn(&str, bool)) -> Result<String, String> {
    let repo = repo.ok_or("this mod's page has not been read yet. Read the listing again.")?;
    say("Reading the newest release", false);
    let plan = crate::install::plan(repo)?;
    say(&format!("Downloading {} ({:.1} MB)", plan.asset, plan.size as f64 / 1_048_576.0), false);
    let work = crate::install::fresh_work(&plan.asset);
    let staged = crate::install::stage(&plan, &work)?;
    say("Unpacking", false);
    let folder = dest.join(crate::install::install_folder(&staged));
    // Nothing is overwritten without saying so: an earlier copy of the same mod is reported in the
    // line the page keeps, and the files are replaced in place as an update.
    let replaced = crate::install::place(&staged, &folder)?;
    let _ = std::fs::remove_dir_all(&work);
    let checked = if staged.verified { "checksum verified" } else { "no checksum published" };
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
}

pub struct Launcher {
    pub repo: PathBuf,
    pub settings: Settings,
    pub page: Page,
    pub job: Option<Job>,
    pub activity: Activity,
    pub state: String,
    pub log: Vec<String>,
    pub last_exit: Option<i32>,
    pub diagnostic: bool,
    /// The game's processes, as the process table last said: the title may run under a launch whose script has
    /// ended, or have been started from `Play-Victoria.cmd` by hand.
    pub game: crate::game::Watcher,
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
    pub saves: Option<Vec<crate::saves::Container>>,
    /// The mod catalogue from allgta6mods, and how the last read of it went.
    pub catalog: Option<crate::catalog::Catalog>,
    pub catalog_state: CatalogState,
    /// What the browse list is filtered and searched by.
    pub catalog_query: String,
    pub catalog_larp_only: bool,
    /// The read in flight, if one is: see `read_catalog`.
    catalog_job: Option<CatalogSlot>,
    /// The install in flight, both here and on its own thread.
    pub installing: Option<Install>,
    install_slot: InstallSlot,
    /// The slug whose finished note has already been shown.
    install_settled: Option<String>,
    // Artwork.
    backdrop: Option<ImageId>,
    /// When the backdrop texture was last rendered, in seconds since start.
    backdrop_at: f32,
    mark: Option<ImageId>,
    wordmark: Option<ImageId>,
    /// The finished game's logo, drawn small on the bar's breadcrumb.
    game_logo: Option<ImageId>,
    started: Instant,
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
            last_exit: None,
            diagnostic: false,
            game: crate::game::Watcher::new(),
            taskbar_icon: std::sync::OnceLock::new(),
            small_icon: std::sync::OnceLock::new(),
            note: None,
            pending: None,
            asking: false,
            mods: None,
            saves: None,
            catalog: crate::catalog::load(),
            catalog_state: CatalogState::Idle,
            catalog_query: String::new(),
            catalog_larp_only: true,
            catalog_job: None,
            installing: None,
            install_slot: Arc::new(Mutex::new(None)),
            install_settled: None,
            backdrop: None,
            backdrop_at: -1.0,
            mark: None,
            wordmark: None,
            game_logo: None,
            started: Instant::now(),
        }
    }

    /// The wordmark, if the artwork loaded.
    pub fn wordmark(&self) -> Option<ImageId> {
        self.wordmark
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

    pub fn open_logs(&mut self) {
        self.open_folder(settings::logs_dir());
    }

    fn spawn_job(&mut self, label: &str, kind: Kind, command: Vec<String>, state: &str, clear: bool) {
        if self.job.is_some() {
            self.flash("Something is already running. Stop it first.");
            return;
        }
        if clear {
            self.log.clear();
        }
        self.log.push(format!("> {}", command.join(" ")));
        match Job::spawn(label.to_string(), kind, &command, &self.repo) {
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
        let command = commands::larp_play_command(&self.settings, &self.repo, diagnostic);
        // The switches this launch used, so the next one can be compared with it.
        self.settings.last_switches = command.join(" ");
        let _ = self.settings.save();
        self.diagnostic = diagnostic;
        self.spawn_job("the game", Kind::Game, command, "Starting", true);
    }

    pub fn run_tool(&mut self, name: &'static str) -> Result<(), String> {
        let command = commands::tool_command(name, &self.repo)?;
        self.spawn_job(name, Kind::Tool, command, "Working", false);
        Ok(())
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
        self.job.as_ref().is_some_and(|job| job.kind == crate::runner::Kind::Game && !job.finished)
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
        let Some(job) = self.job.as_mut() else { return };
        if job.kind != crate::runner::Kind::Game {
            return;
        }
        job.poll();
        let lines = job.drain();
        let finished = job.finished;
        let code = job.exit;
        let running = self.game.running();
        for line in lines {
            self.activity.observe(&line);
            self.log.push(line);
        }
        // Still warming pipelines or starting the title: the launch goes on.
        if !finished {
            return;
        }
        // The script ended but the title it started is up: the launch ends when the title does.
        if running {
            return;
        }
        self.activity.checkpoint(true);
        self.last_exit = code;
        self.state = match code {
            Some(0) => "Finished".to_string(),
            Some(code) => format!("Stopped (code {code})"),
            None => "Stopped".to_string(),
        };
        self.job = None;
        self.game.forget();
    }

    /// Ends the game, wherever it was started from, and the launch that started it: what STOP says it does. The
    /// script that started the runtime is ended first, then the game by name, since Windows does not always take
    /// the game's own tree with the script (see `game::end_game`).
    pub fn stop_game(&mut self) {
        let pids = self.game.pids();
        if let Some(job) = &mut self.job {
            job.stop();
        }
        let was_game = self.job.as_ref().is_some_and(|job| job.kind == crate::runner::Kind::Game);
        if !pids.is_empty() {
            if let Err(why) = crate::game::end_game(&pids) {
                self.flash(why);
            }
        }
        self.game.forget();
        if was_game {
            self.state = "Stopped".to_string();
            self.last_exit = None;
            self.job = None;
        }
    }
    /// Collects what the child said, and notices when it ended.
    fn settle(&mut self) {
        let Some(job) = &mut self.job else { return };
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
            let result = match crate::install::pipe_children() {
                Ok(()) => run_install(
                    if repo_hint.is_empty() { None } else { Some(repo_hint.as_str()) },
                    &dest,
                    &|text, _| {
                        if let Ok(mut guard) = slot.lock()
                            && let Some(install) = guard.as_mut()
                        {
                            install.line = text.to_string();
                        }
                    },
                ),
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
        self.mark = assets::upload_trimmed(ctx, &assets.join("victoria-logo.png"));
        self.wordmark = assets::upload_png(ctx, &assets.join("victoria-wordmark.png"));
        self.game_logo = assets::upload_trimmed(ctx, &assets.join("game-logo.png"));
    }

    fn close_requested(&mut self, _ctx: &mut Context) -> bool {
        // Closing the window ends what the launcher started, as its own close button does: the launch, and the
        // game itself wherever it was started from, so no window and no task bar button is left behind.
        if let Some(job) = &mut self.job {
            job.stop();
        }
        let mut game = crate::game::Watcher::new();
        let pids = game.pids();
        if !pids.is_empty() {
            let _ = crate::game::end_game(&pids);
        }
        true
    }

    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let screen = ctx.screen;
        theme::install(ctx, &self.settings.glass);
        self.settle();
        self.settle_catalog();
        self.settle_install();
        // The game's processes are remembered after the launch settles: see `settle_game`.
        self.settle_game();

        // The launcher's own sunset. It is rendered per pixel — sky, clouds, stars, lit windows — so at a
        // resolution fine enough to not look blurry it costs ~20 ms. That is far too much to pay on every
        // update, so it is only re-rendered a few times a second: the scene drifts and twinkles slowly
        // enough that nobody can tell. The texture is kept and reused on the frames in between.
        let time = self.started.elapsed().as_secs_f32();
        if self.backdrop.is_none() || time - self.backdrop_at >= 1.0 / sunset::FPS {
            let (w, h) = BACKDROP_GRID;
            let rgba: Vec<u8> = sunset::render([w, h], time).into_iter().flatten().collect();
            if let Some(old) = self.backdrop {
                ctx.remove_image(old);
            }
            self.backdrop = Some(ctx.add_image(w as u32, h as u32, rgba));
            self.backdrop_at = time;
        }
        let backdrop = self.backdrop.expect("the backdrop was just rendered if it was missing");

        let (sx, sy) = (time * 0.008, time * 0.013);
        let uv = Rect::from_min_size(vec2(sx.sin().abs() * 0.04, sy.cos().abs() * 0.03), vec2(0.92, 0.94));
        // Drawn larger than the window, so the glass at the border has something to bend.
        ctx.background().image(screen.expand(24.0), RADIUS, backdrop, uv, Color::WHITE);

        let mut page = self.page;
        let body = shell::header(ctx, &mut Header { page: &mut page });
        self.page = page;

        match self.page {
            Page::Play => pages::play(self, ctx, body),
            Page::Settings => pages::settings(self, ctx, body),
            Page::Controls => pages::controls(self, ctx, body),
            Page::Mods => pages::mods(self, ctx, body),
            Page::Saves => pages::saves(self, ctx, body),
            Page::Tools => pages::tools(self, ctx, body),
            Page::About => pages::about(self, ctx, body),
        }
        // Drawn last so the edges sit above the pages, after their widgets have taken their input.
        shell::edges(ctx);
        pages::ask(self, ctx);

        // The sunset redraws at its own slower rate; nothing else here animates, so ask for a frame
        // just often enough to keep it flowing.
        ctx.request_repaint_after(Duration::from_millis((1000.0 / sunset::FPS) as u64));
    }
}
