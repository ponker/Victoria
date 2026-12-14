// SPDX-License-Identifier: GPL-3.0-or-later

//! The window: Play, Settings, Controls, Mods, Saves, Tools and About, in Victoria's own look.

use crate::cards;
use crate::commands;
use crate::i18n::{self, t};
use crate::live;
use crate::mods;
use crate::runner::{Job, Kind};
use crate::saves;
use crate::settings::{self, EXPECTED_EXE, Settings};
use crate::theme;
use crate::theme::*;
use crate::widgets::{self, Icon, Tone, heading, label, pill, remember_glass};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Vec2};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const ABOUT: &str = "Victoria runs your own copy of the Xbox Series title on PC using the LARP compatibility layer. It is an unofficial, independent project.";
const CREDITS: &str = "LarpCity and its contributors — the runtime and shader translator. ProjectLeonida and the Mandy contributors — Victoria’s previous base. See the source repository for full credits and the GPL-3.0-or-later license.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Play,
    Settings,
    Controls,
    Mods,
    Saves,
    Tools,
    About,
}

impl Page {
    fn label(self) -> &'static str {
        match self {
            Page::Play => "Home",
            Page::Settings => "Settings",
            Page::Controls => "Controls",
            Page::Mods => "Mods",
            Page::Saves => "Saves",
            Page::Tools => "Tools",
            Page::About => "About",
        }
    }

}

/// The window's corner radius and navigation height.
const WINDOW_RADIUS: f32 = 16.0;
const HEADER_HEIGHT: f32 = 52.0;

enum Action {
    Stop,
    Diagnostic,
    Tool(&'static str),
    ClearCache,
    Restore(PathBuf),
}

struct Pending {
    title: String,
    body: String,
    confirm: String,
    action: Action,
}

impl Pending {
    fn new(title: &str, body: impl Into<String>, confirm: &str, action: Action) -> Self {
        Self {
            title: title.to_string(),
            body: body.into(),
            confirm: confirm.to_string(),
            action,
        }
    }

    fn stop() -> Self {
        Self::new(
            "Stop",
            "Stop what is running? Everything it started is ended.",
            "Stop",
            Action::Stop,
        )
    }

    fn diagnostic() -> Self {
        Self::new(
            "Run in diagnostic mode",
            "This starts the game with a log file and crash tracing (DRED), a little slower. When the game closes or stops, the logs folder opens.",
            "Start",
            Action::Diagnostic,
        )
    }
}

struct Chain {
    names: Vec<&'static str>,
    game: Vec<String>,
    failed: Vec<&'static str>,
    first: bool,
    diagnostic: bool,
    snapshot: String,
}

pub struct VictoriaApp {
    repo: PathBuf,
    settings: Settings,
    page: Page,
    job: Option<Job>,
    activity: crate::activity::Activity,
    chain: Option<Chain>,
    log: Vec<String>,
    state: String,
    note: Option<(String, Instant)>,
    last_exit: Option<i32>,
    diagnostic: bool,
    logo: Option<egui::TextureHandle>,
    /// Victoria's wordmark for the header, and the supplied game logo for Home.
    wordmark: Option<egui::TextureHandle>,
    game_logo: Option<egui::TextureHandle>,
    /// The backdrop's art: Home's, and the other pages' ([`live::Live::add_art`] indices).
    art_home: usize,
    art_pages: usize,
    /// The output drawer on Home (opens by itself while something runs).
    show_output: bool,
    live: live::Live,
    version: String,
    game_check: String,
    cards: Vec<cards::Card>,
    card: cards::CardFacts,
    glass: Vec<(egui::Rect, f32, egui::Rect)>,
    frame: u64,
    mods: Vec<mods::ModRow>,
    mod_errors: Vec<String>,
    containers: Vec<saves::Container>,
    backups: Vec<PathBuf>,
    save_note: Option<(String, Instant)>,
    pending: Option<Pending>,
    advanced_wrong: Vec<String>,
    /// The Play page's "This start" text: what PLAY passes, editable before pressing it.
    start_args: String,
    /// True once the user edited "This start" by hand; the text then no longer follows the settings.
    args_edited: bool,
}

impl VictoriaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, repo: PathBuf) -> Self {
        theme::install_fonts(&cc.egui_ctx, &repo);
        theme::apply(&cc.egui_ctx);
        let settings = Settings::load();
        i18n::set_language(&repo, &settings.language);
        let cards = cards::read_entries();
        let card = cards::facts_from(&cards, &settings.adapter);
        let logo = theme::load_trimmed_texture(
            &cc.egui_ctx,
            &repo.join("assets").join("victoria-logo.png"),
            "logo",
        );
        let wordmark = theme::load_trimmed_texture(&cc.egui_ctx, &repo.join("assets").join("victoria-wordmark.png"), "wordmark");
        let game_logo = theme::load_trimmed_texture(&cc.egui_ctx, &repo.join("assets").join("game-logo.png"), "game-logo");
        // The art behind the pages (assets/, kept in the repository): Home's sunset skyline, or the picture
        // the settings name, and the night skyline behind the others; either stands in for a missing other.
        let assets = repo.join("assets");
        let default_art = default_home_art(&repo);
        let home_art = if settings.background.trim().is_empty() { default_art.clone() } else { PathBuf::from(settings.background.trim()) };
        let mut live = live::Live::new();
        let home = theme::load_image(&home_art).or_else(|| theme::load_image(&default_art))
            .map(|image| live.add_art(&cc.egui_ctx, image, false));
        let pages = theme::load_image(&assets.join("victoria-hero.png")).map(|image| live.add_art(&cc.egui_ctx, image, true));
        let (art_home, art_pages) = (home.or(pages).unwrap_or(0), pages.or(home).unwrap_or(0));
        let version = git_version(&repo);
        let game_check = check_game(&settings.game_dir);
        let mut app = Self {
            repo,
            settings,
            page: Page::Play,
            job: None,
            activity: crate::activity::Activity::load(),
            chain: None,
            log: Vec::new(),
            state: "Ready".into(),
            note: None,
            last_exit: None,
            diagnostic: false,
            logo,
            wordmark,
            game_logo,
            art_home,
            art_pages,
            show_output: false,
            live,
            version,
            game_check,
            cards,
            card,
            glass: Vec::new(),
            frame: 0,
            mods: Vec::new(),
            mod_errors: Vec::new(),
            containers: Vec::new(),
            backups: Vec::new(),
            save_note: None,
            pending: None,
            advanced_wrong: Vec::new(),
            start_args: String::new(),
            args_edited: false,
        };
        app.refresh_mods();
        app.refresh_saves();
        app
    }

    fn flash(&mut self, text: impl Into<String>) {
        self.note = Some((text.into(), Instant::now()));
    }

    fn set_background(&mut self, ctx: &egui::Context, path: Option<PathBuf>) -> Result<(), String> {
        let image_path = path.clone().unwrap_or_else(|| default_home_art(&self.repo));
        let image = theme::load_image(&image_path).ok_or_else(|| "Could not open that image. Choose a PNG or JPEG file.".to_string())?;
        self.settings.background = path.map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        if self.art_home == self.art_pages {
            self.art_home = self.live.add_art(ctx, image, false);
        } else {
            self.live.replace_art(ctx, self.art_home, image);
        }
        Ok(())
    }

    fn refresh_mods(&mut self) {
        let dir = settings::mods_dir_of(&self.settings, &self.repo);
        let (rows, errors) = mods::list(&dir);
        self.mods = rows;
        self.mod_errors = errors;
    }

    fn refresh_saves(&mut self) {
        let data = self.settings.data_root();
        self.containers = saves::scan(&saves::saves_root(&data));
        self.backups = saves::list_backups(&saves::backups_dir(&data));
    }

    fn spawn_job(
        &mut self,
        label: &str,
        kind: Kind,
        command: Vec<String>,
        state: &str,
        clear: bool,
    ) {
        if self.job.is_some() {
            self.flash("Something is already running. Stop it first.");
            return;
        }
        if clear {
            self.log.clear();
        }
        self.log.push(format!("> {}", display_command(&command)));
        match Job::spawn(label.to_string(), kind, &command, &self.repo) {
            Ok(job) => {
                self.job = Some(job);
                self.show_output = true;
                self.state = state.to_string();
                self.last_exit = None;
            }
            Err(why) => {
                self.log.push(why);
                self.state = "Could not start".into();
            }
        }
    }

    fn start_play(&mut self, diagnostic: bool) {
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
        self.start_game(command, diagnostic, String::new(), true);
    }

    fn start_game(&mut self, command: Vec<String>, diagnostic: bool, snapshot: String, clear: bool) {
        self.settings.last_switches = snapshot;
        let _ = self.settings.save();
        self.diagnostic = diagnostic;
        self.spawn_job("the game", Kind::Game, command, "Starting", clear);
    }

    /// Runs PLAY's fetches one after another, then the game, whether they worked or not.
    fn next_fetch(&mut self) {
        let Some(mut chain) = self.chain.take() else {
            return;
        };
        if chain.names.is_empty() {
            if !chain.failed.is_empty() {
                self.log.push(String::new());
                self.log.push(
                    "Not every file could be downloaded: the game starts without them (Tools can fetch them later)."
                        .into(),
                );
            }
            self.start_game(chain.game, chain.diagnostic, chain.snapshot, false);
            return;
        }
        let name = chain.names.remove(0);
        let first = chain.first;
        chain.first = false;
        let command = commands::tool_command(name, &self.repo);
        self.chain = Some(chain);
        match command {
            Ok(command) => {
                self.spawn_job(
                    tool_label(name),
                    Kind::Tool,
                    command,
                    "Fetching the files your card needs",
                    first,
                );
                if self.job.is_none() {
                    if let Some(chain) = self.chain.as_mut() {
                        chain.failed.push(name);
                    }
                    self.next_fetch();
                }
            }
            Err(_) => {
                if let Some(chain) = self.chain.as_mut() {
                    chain.failed.push(name);
                }
                self.next_fetch();
            }
        }
    }

    fn run_tool(&mut self, name: &'static str) {
        match commands::tool_command(name, &self.repo) {
            Ok(command) => {
                self.page = Page::Play;
                let kind = if name == "update" { Kind::Update } else { Kind::Tool };
                self.spawn_job(tool_label(name), kind, command, tool_state(name), true);
            }
            Err(why) => self.flash(why),
        }
    }

    fn run_action(&mut self, action: Action) {
        match action {
            Action::Stop => {
                self.chain = None;
                if let Some(mut job) = self.job.take() {
                    job.stop();
                    if job.kind == Kind::Game { self.activity.checkpoint(true); }
                }
                self.log.push("Stopped.".into());
                self.state = "Stopped".into();
                self.last_exit = None;
            }
            Action::Diagnostic => self.start_play(true),
            Action::Tool(name) => self.run_tool(name),
            Action::ClearCache => {
                match commands::clear_cache(&self.settings, &self.repo) {
                    Ok(message) => self.flash(message),
                    Err(why) => self.flash(why),
                }
                self.refresh_saves();
            }
            Action::Restore(path) => {
                let data = self.settings.data_root();
                let root = saves::saves_root(&data);
                let backups = saves::backups_dir(&data);
                match saves::restore(&root, &backups, &path) {
                    Ok(before) => {
                        let note = if before.as_os_str().is_empty() {
                            "Saves restored.".to_string()
                        } else {
                            format!("Saves restored. The previous saves are in {}.", before.display())
                        };
                        self.save_note = Some((note, Instant::now()));
                        self.refresh_saves();
                    }
                    Err(why) => self.save_note = Some((why, Instant::now())),
                }
            }
        }
    }

    fn backup_all(&mut self) {
        let data = self.settings.data_root();
        let root = saves::saves_root(&data);
        let containers = saves::scan(&root);
        match saves::backup(&root, &saves::backups_dir(&data), &containers, "") {
            Ok(path) => {
                self.save_note = Some((format!("Backed up to {}.", path.display()), Instant::now()));
                self.refresh_saves();
            }
            Err(why) => self.save_note = Some((why, Instant::now())),
        }
    }

    fn open_folder(&mut self, path: PathBuf) {
        let _ = std::fs::create_dir_all(&path);
        #[cfg(windows)]
        let result = Command::new("explorer").arg(&path).spawn();
        #[cfg(not(windows))]
        let result = Command::new("xdg-open").arg(&path).spawn();
        if result.is_err() {
            self.flash(format!("Could not open {}.", path.display()));
        }
    }

    fn open_screenshots(&mut self) {
        let menu = self
            .repo
            .join("d3d12")
            .join("target")
            .join("diag")
            .join("screenshots");
        let path = if menu.is_dir() { menu } else { settings::captures_dir() };
        self.open_folder(path);
    }

    fn copy_info(&mut self, ctx: &egui::Context) {
        ctx.copy_text(format!("Victoria {}\nRuntime: LARP\nProfile: {}", self.version,
            if self.settings.series_s { "Series S" } else { "Series X" }));
        self.flash("Copied your info to the clipboard.");
    }

    /// A single baseline for the wordmark, centered navigation, and window controls.
    fn navigation(&mut self, ui: &mut egui::Ui, window: Rect) {
        let y = window.top() + HEADER_HEIGHT * 0.5;
        if let Some(wordmark) = &self.wordmark {
            let size = wordmark.resolution_vec2();
            let scale = (94.0 / size.x.max(1.0)).min(31.0 / size.y.max(1.0));
            let rect = Rect::from_center_size(Pos2::new(window.left() + 62.0, y), size * scale);
            ui.painter().image(wordmark.id(), rect, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        } else {
            ui.painter().text(Pos2::new(window.left() + 62.0, y), egui::Align2::CENTER_CENTER,
                "VICTORIA", egui::FontId::new(15.0, theme::heavy()), TEXT);
        }
        let pages = [Some(Page::Play), Some(Page::Settings), Some(Page::Controls), Some(Page::Mods),
            Some(Page::Saves), Some(Page::Tools), Some(Page::About), None];
        let font = egui::FontId::new(11.0, theme::semi());
        let tabs = pages.map(|page| {
            let label = page.map_or_else(|| t("Output"), |page| t(page.label())).to_uppercase();
            let width = ui.painter().layout_no_wrap(label.clone(), font.clone(), TEXT).size().x;
            (page, label, width + 24.0)
        });
        let mut x = window.center().x - 0.5 * tabs.iter().map(|tab| tab.2).sum::<f32>();
        for (page, label, width) in tabs {
            let rect = Rect::from_min_size(Pos2::new(x, y - 16.0), Vec2::new(width, 32.0));
            let resp = ui.put(rect, egui::Button::new(RichText::new(label).font(font.clone())
                .color(if page == Some(self.page) || (page.is_none() && self.page == Page::Play && self.show_output) { TEXT } else { MUTED }))
                .frame(false));
            let active = if page.is_none() { self.page == Page::Play && self.show_output }
                else { page == Some(self.page) && (self.page != Page::Play || !self.show_output) };
            if active {
                let point = Pos2::new(rect.center().x, rect.bottom() - 1.0);
                ui.painter().line_segment([point - Vec2::new(9.0, 0.0), point + Vec2::new(9.0, 0.0)], egui::Stroke::new(2.0, PINK));
            }
            if resp.clicked() {
                if let Some(page) = page {
                    self.page = page;
                    if page == Page::Play { self.show_output = false; }
                } else {
                    self.show_output = self.page != Page::Play || !self.show_output;
                    self.page = Page::Play;
                }
            }
            x += width;
        }
    }

    /// The window's own minimise and close, thin lines in its top right corner.
    fn window_controls(&mut self, ui: &mut egui::Ui, window: Rect) {
        for (i, close) in [(0, true), (1, false)] {
            let centre = Pos2::new(window.right() - 26.0 - i as f32 * 32.0, window.top() + HEADER_HEIGHT * 0.5);
            let rect = Rect::from_center_size(centre, Vec2::splat(26.0));
            let response = ui
                .interact(rect, egui::Id::unique(("window control", i)), egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            let colour = if response.hovered() { TEXT } else { FAINT };
            let stroke = egui::Stroke::new(1.4, colour);
            let painter = ui.painter();
            if close {
                painter.line_segment([centre + Vec2::new(-6.0, -6.0), centre + Vec2::new(6.0, 6.0)], stroke);
                painter.line_segment([centre + Vec2::new(-6.0, 6.0), centre + Vec2::new(6.0, -6.0)], stroke);
            } else {
                painter.line_segment([centre + Vec2::new(-7.0, 3.0), centre + Vec2::new(7.0, 3.0)], stroke);
            }
            if response.clicked() {
                let command = if close { egui::ViewportCommand::Close } else { egui::ViewportCommand::Minimized(true) };
                ui.ctx().send_viewport_cmd(command);
            }
        }
    }

    /// The edges and corners of the window, which resize it (it has no frame of Windows' own).
    fn resize_edges(&mut self, ui: &mut egui::Ui, window: Rect) {
        use egui::ResizeDirection as D;
        let e = 6.0;
        let (l, r, t, b) = (window.left(), window.right(), window.top(), window.bottom());
        let edges = [
            (Rect::from_min_max(Pos2::new(l, t + e), Pos2::new(l + e, b - e)), D::West, egui::CursorIcon::ResizeHorizontal),
            (Rect::from_min_max(Pos2::new(r - e, t + e), Pos2::new(r, b - e)), D::East, egui::CursorIcon::ResizeHorizontal),
            (Rect::from_min_max(Pos2::new(l + e, b - e), Pos2::new(r - e, b)), D::South, egui::CursorIcon::ResizeVertical),
            (Rect::from_min_max(Pos2::new(l + e, t), Pos2::new(r - e, t + e)), D::North, egui::CursorIcon::ResizeVertical),
            (Rect::from_min_max(Pos2::new(r - 2.0 * e, b - 2.0 * e), Pos2::new(r, b)), D::SouthEast, egui::CursorIcon::ResizeNwSe),
            (Rect::from_min_max(Pos2::new(l, b - 2.0 * e), Pos2::new(l + 2.0 * e, b)), D::SouthWest, egui::CursorIcon::ResizeNeSw),
            (Rect::from_min_max(Pos2::new(r - 2.0 * e, t), Pos2::new(r, t + 2.0 * e)), D::NorthEast, egui::CursorIcon::ResizeNeSw),
            (Rect::from_min_max(Pos2::new(l, t), Pos2::new(l + 2.0 * e, t + 2.0 * e)), D::NorthWest, egui::CursorIcon::ResizeNwSe),
        ];
        for (i, (rect, direction, cursor)) in edges.into_iter().enumerate() {
            let response = ui.interact(rect, egui::Id::unique(("resize", i)), egui::Sense::drag()).on_hover_cursor(cursor);
            if response.drag_started() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
            }
        }
    }

    /// A page's head: the way back to Home, its name in the heavy face, and what it is for.
    fn page_head(&mut self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        if pill(ui, Some(Icon::Back), &t("Back"), Tone::Glass, 30.0).clicked() {
            self.page = Page::Play;
        }
        ui.add_space(10.0);
        ui.label(heading(&t(title).to_uppercase(), 44.0));
        ui.label(RichText::new(t(subtitle)).size(12.5).color(MUTED));
        ui.add_space(16.0);
    }

    fn rail_state(&self) -> (Color32, &str) {
        if self.job.is_some() {
            return (PINK, "Running");
        }
        match self.last_exit {
            Some(0) => (OK, "Ready"),
            Some(_) => (DANGER, "Stopped"),
            None => (OK, "Ready"),
        }
    }

    /// The three dashboard shortcuts sit below the hero, beside the session card.
    fn home_bottom(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Min)));
        row.spacing_mut().item_spacing.x = 12.0;
        let available = (rect.width() - 24.0).max(1.0);
        for (index, page, title, description) in [
            (0, Page::Saves, "SAVES", "Your local profiles"),
            (1, Page::Mods, "MODS", "Manage your mods"),
            (2, Page::Tools, "TOOLS", "Diagnostics & more"),
        ] {
            let width = if index == 0 { available * 0.42 } else { available * 0.29 };
            let (tile, response) = row.allocate_exact_size(Vec2::new(width, rect.height()), egui::Sense::click());
            remember_glass(&row, response.id, tile, 12.0);
            let paint = row.painter();
            if response.hovered() { paint.rect_filled(tile, 12.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)); }
            let mut text_x = tile.left() + 15.0;
            if index == 0 && width >= 210.0 {
                if let Some(texture) = self.live.texture(self.art_home) {
                    let thumb = Rect::from_min_size(tile.min + Vec2::new(12.0, 12.0), Vec2::new(88.0, tile.height() - 24.0));
                    paint.image(texture, thumb, Rect::from_min_max(Pos2::new(0.22, 0.28), Pos2::new(0.78, 0.88)), Color32::WHITE);
                    text_x = thumb.right() + 12.0;
                }
            }
            paint.text(Pos2::new(text_x, tile.top() + 16.0), egui::Align2::LEFT_TOP, title, egui::FontId::new(12.0, theme::semi()), TEXT);
            paint.text(Pos2::new(text_x, tile.top() + 40.0), egui::Align2::LEFT_TOP, description, egui::FontId::proportional(10.5), MUTED);
            let text = paint.text(Pos2::new(text_x, tile.bottom() - 14.0), egui::Align2::LEFT_BOTTOM, "Open", egui::FontId::proportional(10.5), ORANGE);
            let start = Pos2::new(text.right() + 6.0, text.center().y);
            let tip = start + Vec2::new(7.0, 0.0);
            let stroke = egui::Stroke::new(1.2, ORANGE);
            paint.line_segment([start, tip], stroke);
            paint.line_segment([tip + Vec2::new(-3.0, -3.0), tip], stroke);
            paint.line_segment([tip, tip + Vec2::new(-3.0, 3.0)], stroke);
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() { self.page = page; }
        }
    }

    /// Only report session details that Victoria can actually observe.
    fn home_status(&mut self, ui: &mut egui::Ui, rect: Rect) {
        remember_glass(ui, egui::Id::unique("home status"), rect, 14.0);
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(17.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut inner, |inner| {
            inner.spacing_mut().item_spacing.y = 3.0;
            inner.label(RichText::new("SESSION ACTIVITY").size(11.0).color(MUTED));
            inner.add_space(7.0);
            let (colour, state) = self.rail_state();
            let seconds = self.activity.seconds();
            let last = self.activity.last_started().and_then(|n| i64::try_from(n).ok()).and_then(|n| chrono::DateTime::from_timestamp(n, 0))
                .map(|t| t.with_timezone(&chrono::Local).format("%b %d, %H:%M").to_string())
                .unwrap_or_else(|| "No launches yet".to_string());
            let detail = if self.state != state { self.state.clone() }
                else if self.job.is_some() { "Launch in progress".to_string() }
                else if state == "Stopped" { "Last run ended".to_string() }
                else { "Waiting for the next launch".to_string() };
            let rows = [
                (t(state).to_string(), detail, colour),
                ("Launcher playtime".to_string(), format!("{}h {:02}m, including menus", seconds / 3600, (seconds % 3600) / 60), ORANGE),
                ("Last launched".to_string(), last, ORANGE),
            ];
            let mut previous: Option<Pos2> = None;
            for (title, detail, dot_colour) in rows {
                let response = inner.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::new(16.0, 35.0), egui::Sense::hover());
                    let center = Pos2::new(dot.center().x, dot.top() + 10.0);
                    if let Some(prior) = previous {
                        ui.painter().line_segment([prior + Vec2::new(0.0, 5.0), center - Vec2::new(0.0, 5.0)], egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 190, 165, 110)));
                    }
                    ui.painter().circle_filled(center, 5.0, dot_colour);
                    previous = Some(center);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new(title).size(12.0).color(TEXT));
                        ui.label(RichText::new(detail).size(10.5).color(MUTED));
                    });
                });
                response.response.on_hover_text("Time is measured by Victoria while the game is running.");
            }
            inner.add_space(6.0);
            widgets::glass_divider(inner);
            inner.add_space(5.0);
            inner.label(RichText::new("LAUNCH SETTINGS").size(10.5).color(MUTED));
            inner.label(RichText::new(if self.settings.series_s { "Xbox Series S" } else { "Xbox Series X" }).size(12.0).color(TEXT));
            inner.label(RichText::new(if self.settings.precompile { "Pipeline preload enabled" } else { "Pipeline preload off" }).size(10.5).color(MUTED));
            inner.add_space(5.0);
            widgets::glass_divider(inner);
            inner.add_space(4.0);
            inner.horizontal_wrapped(|inner| {
                if inner.button("Output").clicked() { self.show_output = true; }
                if inner.button("Logs").clicked() { self.open_folder(settings::logs_dir()); }
                if inner.button("Copy info").clicked() { self.copy_info(inner.ctx()); }
            });
            if let Some((note, at)) = &self.note {
                if at.elapsed() < Duration::from_secs(8) { inner.label(RichText::new(note).size(10.0).color(MUTED)); }
            }
        });
    }

    /// The output drawer on Home's right: what the runtime and the scripts say.
    fn output_drawer(&mut self, ui: &mut egui::Ui, rect: Rect) {
        remember_glass(ui, egui::Id::unique("output drawer"), rect, 16.0);
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(18.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        inner.horizontal(|ui| {
            ui.label(heading(&t("OUTPUT"), 16.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(t("Hide")).clicked() {
                    self.show_output = false;
                }
                if ui.small_button(t("Clear")).clicked() {
                    self.log.clear();
                }
            });
        });
        inner.add_space(6.0);
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(&mut inner, |ui| {
                if self.log.is_empty() {
                    ui.label(RichText::new(t("Nothing yet. Press PLAY.")).size(11.0).color(FAINT));
                }
                for line in &self.log {
                    ui.label(RichText::new(line).monospace().size(10.5).color(TEXT));
                }
            });
    }

    /// Home, as the MISTY launcher's server screen: a small pill saying what this start will be, the name in
    /// the heavy face, a few lines on what it is, PLAY and CONFIGURE.
    fn page_play(&mut self, ui: &mut egui::Ui) {
        ui.add_space(35.0);
        // The player's game logo, with a text fallback if its file is missing.
        match &self.game_logo {
            Some(game_logo) => {
                let size = game_logo.resolution_vec2();
                let h = 140.0f32.min(ui.available_height() * 0.43);
                ui.add(egui::Image::new(egui::load::SizedTexture::new(game_logo.id(), Vec2::new(h * size.x / size.y.max(1.0), h))));
            }
            None => {
                ui.label(heading("GRAND THEFT AUTO VI", 34.0));
            }
        }
        ui.add_space(4.0);
        ui.label(RichText::new("YOUR GAME  ·  SINGLE PLAYER").size(14.0).color(MUTED));
        ui.add_space(10.0);
        widgets::glass_divider(ui);
        ui.add_space(5.0);
        let seconds = self.activity.seconds();
        ui.label(RichText::new(format!("Launcher playtime: {}h {:02}m   ·   {}", seconds / 3600, (seconds % 3600) / 60,
            if self.settings.series_s { "Xbox Series S" } else { "Xbox Series X" })).size(11.0).color(MUTED));
        ui.add_space(16.0);
        ui.horizontal(|ui| {
            let running = self.job.is_some();
            if running {
                if pill(ui, Some(Icon::Stop), &t("Stop"), Tone::Danger, 48.0).clicked() {
                    self.pending = Some(Pending::stop());
                }
            } else if pill(ui, Some(Icon::Play), &t("Launch game"), Tone::Accent, 44.0).clicked() {
                self.start_play(false);
            }
            ui.add_space(4.0);
            if pill(ui, Some(Icon::Gear), &t("Options"), Tone::Glass, 44.0).clicked() {
                self.page = Page::Settings;
            }
        });
        if !settings::game_exe_present(&self.settings.game_dir) {
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(t("Where is your game? Choose the folder with the game's executable.")).size(12.0).color(WARN));
                if ui.button(t("Choose game folder")).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        self.settings.game_dir = dir.display().to_string();
                        self.game_check = check_game(&self.settings.game_dir);
                        let _ = self.settings.save();
                    }
                }
            });
        }
    }

    fn page_settings(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Settings", "Choose your game folder and console profile. Use F10 in game for graphics and controls.");
        card(ui, "Game folder", "Select the folder containing game_scarlett_master.exe", |ui| {
            folder_row(ui, "Game folder", "Your own copy of the game", &mut self.settings.game_dir);
            ui.label(check_game(&self.settings.game_dir));
        });
        card(ui, "Console profile", "Series S uses less memory", |ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.settings.series_s, true, "Series S");
                ui.selectable_value(&mut self.settings.series_s, false, "Series X");
            });
        });
        card(ui, "Pipeline preload", "Warm pipelines from earlier runs before starting play", |ui| {
            ui.checkbox(&mut self.settings.precompile, "Preload pipelines before play");
            ui.checkbox(&mut self.settings.use_eight_pipeline_workers, "Use 8 pipeline workers (32 GB RAM)");
            ui.label("Overrides automatic sizing. Try it if Auto uses more than 8 workers and fills RAM.");
            ui.checkbox(&mut self.settings.skip_intro, "Skip the intro video");
        });
        card(ui, "Liquid glass", "Changes preview immediately. Select Save to keep them.", |ui| {
            let glass = &mut self.settings.glass;
            ui.add(egui::Slider::new(&mut glass.frost, 0.0..=1.0).text("Frost"));
            ui.add(egui::Slider::new(&mut glass.refraction, 0.0..=1.0).text("Refraction"));
            ui.add(egui::Slider::new(&mut glass.highlight, 0.0..=1.0).text("Edge lighting"));
            ui.add(egui::Slider::new(&mut glass.tint, 0.0..=0.8).text("Dark tint"));
            if ui.button("Reset glass").clicked() { *glass = settings::GlassSettings::default(); }
        });
        card(ui, "Dashboard artwork", "Choose a PNG or JPEG from your computer", |ui| {
            let name = if self.settings.background.is_empty() { "Default sunset" } else { &self.settings.background };
            ui.label(RichText::new(name).size(11.0).color(MUTED));
            ui.horizontal(|ui| {
                if ui.button("Choose image").clicked() {
                    if let Some(path) = rfd::FileDialog::new().add_filter("Images", &["png", "jpg", "jpeg"]).pick_file() {
                        match self.set_background(ui.ctx(), Some(path)) {
                            Ok(()) => self.flash("Artwork updated. Select Save to keep it."),
                            Err(error) => self.flash(error),
                        }
                    }
                }
                if ui.button("Use default").clicked() {
                    match self.set_background(ui.ctx(), None) {
                        Ok(()) => self.flash("Default artwork restored. Select Save to keep it."),
                        Err(error) => self.flash(error),
                    }
                }
            });
            if let Some((note, at)) = &self.note {
                if at.elapsed() < Duration::from_secs(8) { ui.label(RichText::new(note).size(11.0).color(TEXT)); }
            }
        });
        if ui.button("Save").clicked() {
            match self.settings.save() {
                Ok(()) => self.flash("Settings saved."),
                Err(why) => self.flash(why),
            }
        }
    }

    fn page_controls(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Controls", "Open F10, then Controls in game to edit your bindings.");
    }

    fn page_mods(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Mods", "LARP can load compatible DLL and ASI mods from its mods folder.");
        ui.label("If Victoria’s Menyoo is installed, press F4 in game to open it. Safe Mode and LARP_NO_MODS disable mods.");
        if ui.button("Open mods folder").clicked() {
            if let Some(local) = std::env::var_os("LOCALAPPDATA") {
                self.open_folder(PathBuf::from(local).join("larp").join("mods"));
            } else {
                self.flash("LOCALAPPDATA is not set; LARP's local mods folder is unavailable.");
            }
        }
    }

    fn page_saves(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Saves", "Keep saves and storage together when backing up or migrating your profile.");
        if ui.button("Open LARP profile").clicked() {
            self.open_folder(settings::larp_data_root().join("7952987A"));
        }
        if ui.button("Open legacy Victoria profile").clicked() {
            self.open_folder(self.settings.data_root().join("data").join("7952987A"));
        }
    }

    fn page_tools(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Tools", "Diagnostics and optional frame generation");
        ui.horizontal(|ui| {
            for (tool, title, details) in [
                ("optiscaler_on", "Enable OptiScaler", "Restore the bundled OptiScaler for the next launch."),
                ("optiscaler_off", "Disable OptiScaler", "Turn off Victoria’s OptiScaler for the next launch and keep your settings."),
            ] {
                if ui.add_enabled(self.job.is_none(), egui::Button::new(title)).clicked() {
                    self.pending = Some(Pending::new(title, details, "Continue", Action::Tool(tool)));
                }
            }
        });
        if ui.button("Run in diagnostic mode").clicked() {
            self.pending = Some(Pending::diagnostic());
        }
        if ui.button("Open logs folder").clicked() {
            self.open_folder(settings::logs_dir());
        }
    }

    fn page_about(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "About", "What Victoria is, and whose work it stands on");
        if let Some(logo) = &self.logo {
            let h = 64.0;
            let w = h * logo.resolution_vec2().x / logo.resolution_vec2().y;
            ui.add(egui::Image::new(egui::load::SizedTexture::new(logo.id(), egui::vec2(w, h))));
            ui.add_space(10.0);
        }
        ui.allocate_ui(Vec2::new(ui.available_width().min(760.0), 0.0), |ui| {
            ui.label(RichText::new(ABOUT).size(12.5).color(TEXT));
        });
        ui.add_space(14.0);
        ui.label(RichText::new("Dashboard photo: Miami Sunset by Joe deSousa (CC0), Wikimedia Commons.").size(10.5).color(MUTED));
        for line in CREDITS.lines() {
            if line.trim().is_empty() {
                ui.add_space(6.0);
            } else if let Some(item) = line.strip_prefix("  - ") {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("•").size(11.0).color(FAINT));
                    ui.label(RichText::new(item).size(11.0).color(MUTED));
                });
            } else {
                ui.label(RichText::new(line).size(11.0).color(MUTED));
            }
        }
    }

    fn show_pending(&mut self, ctx: &egui::Context) {
        let Some(pending) = self.pending.take() else {
            return;
        };
        let mut run = false;
        let mut keep = true;
        egui::Window::new(&pending.title)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_max_width(470.0);
                ui.label(RichText::new(&pending.body).size(12.0).color(TEXT));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new(&pending.confirm)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(PINK)
                            .corner_radius(16),
                        )
                        .clicked()
                    {
                        run = true;
                        keep = false;
                    }
                    if ui.button("Cancel").clicked() {
                        keep = false;
                    }
                });
            });
        if run {
            self.run_action(pending.action);
        } else if keep {
            self.pending = Some(pending);
        }
    }
}

impl eframe::App for VictoriaApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        self.frame += 1;
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique("glass_frame"), self.frame));

        // The glass shapes of the previous frame: their glass is painted before this frame's content.
        let stored: Vec<(egui::Id, egui::Rect, f32, egui::Rect, u64)> = ctx
            .data(|d| d.get_temp(egui::Id::unique("glass_cards")).unwrap_or_default());
        self.glass = stored
            .into_iter()
            .filter(|(_, _, _, _, frame)| *frame + 1 >= self.frame)
            .map(|(_, rect, radius, clip, _)| (rect, radius, clip))
            .collect();

        if let Some(job) = self.job.as_mut() {
            let lines = job.drain();
            for line in lines {
                if job.kind == Kind::Game { self.activity.observe(&line); }
                self.state = commands::state_for_line(&self.state, &line);
                self.log.push(line);
            }
            if self.log.len() > 4000 {
                let extra = self.log.len() - 4000;
                self.log.drain(0..extra);
            }
            if let Some(code) = job.poll() {
                for line in job.drain() {
                    if job.kind == Kind::Game { self.activity.observe(&line); }
                    self.state = commands::state_for_line(&self.state, &line);
                    self.log.push(line);
                }
                let label = job.label.clone();
                let kind = job.kind;
                if kind == Kind::Game { self.activity.checkpoint(true); }
                self.job = None;
                self.last_exit = code;
                self.state = match code {
                    Some(0) => format!("{label}: done"),
                    Some(code) => format!("{label}: stopped (code {code})"),
                    None => format!("{label}: stopped"),
                };
                if kind == Kind::Tool && self.chain.is_some() {
                    self.next_fetch();
                } else if kind == Kind::Game && self.diagnostic {
                    self.diagnostic = false;
                    self.open_folder(settings::logs_dir());
                }
            } else {
                if job.kind == Kind::Game { self.activity.checkpoint(false); }
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }

        self.live.update(&ctx);
        let window = ctx.viewport_rect();
        let art = if self.page == Page::Play { self.art_home } else { self.art_pages };
        // A quiet header and a wide artwork-led dashboard.
        let header = Rect::from_min_max(window.min, Pos2::new(window.right(), window.top() + HEADER_HEIGHT));
        self.live.paint(&ctx, window, WINDOW_RADIUS, art, header, &self.glass, self.settings.glass);
        let drag_regions = [
            Rect::from_min_max(window.min + Vec2::new(8.0, 8.0), window.min + Vec2::new(146.0, HEADER_HEIGHT - 3.0)),
            Rect::from_min_max(Pos2::new(window.right() - 146.0, window.top() + 8.0), Pos2::new(window.right() - 76.0, header.bottom() - 3.0)),
        ];
        for (i, rect) in drag_regions.into_iter().enumerate() {
            let drag = root.interact(rect, egui::Id::unique(("window drag", i)), egui::Sense::click_and_drag());
            if drag.drag_started() { ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag); }
            if drag.double_clicked() {
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
            }
        }
        self.navigation(root, window);
        let content = Rect::from_min_max(Pos2::new(window.left() + 38.0, window.top() + HEADER_HEIGHT + 14.0), Pos2::new(window.right() - 38.0, window.bottom() - 28.0));
        let home = self.page == Page::Play;
        let bottom = if home { content.bottom() - 112.0 } else { content.bottom() };
        let page = Rect::from_min_max(content.min, Pos2::new(content.right(), bottom));
        if home {
            let rail_width = 270.0;
            let rail = Rect::from_min_max(Pos2::new(page.right() - rail_width, page.top() + 70.0), Pos2::new(page.right(), content.bottom()));
            let hero = Rect::from_min_max(page.min, Pos2::new(rail.left() - 24.0, page.bottom()));
            let mut ui = root.new_child(egui::UiBuilder::new().max_rect(hero).layout(egui::Layout::top_down(egui::Align::Min)));
            ui.set_clip_rect(hero);
            self.page_play(&mut ui);
            if self.show_output {
                self.output_drawer(root, rail);
            } else {
                self.home_status(root, rail);
            }
            self.home_bottom(root, Rect::from_min_max(Pos2::new(content.left(), content.bottom() - 96.0), Pos2::new(rail.left() - 24.0, content.bottom())));
        } else {
            let mut ui = root.new_child(egui::UiBuilder::new().max_rect(page).layout(egui::Layout::top_down(egui::Align::Min)));
            ui.set_clip_rect(page);
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(&mut ui, |ui| {
                ui.set_width(ui.available_width() - 8.0);
                match self.page {
                    Page::Settings => self.page_settings(ui),
                    Page::Controls => self.page_controls(ui),
                    Page::Mods => self.page_mods(ui),
                    Page::Saves => self.page_saves(ui),
                    Page::Tools => self.page_tools(ui),
                    Page::About => self.page_about(ui),
                    Page::Play => {}
                }
                ui.add_space(24.0);
            });
        }

        self.window_controls(root, window);
        self.resize_edges(root, window);
        // A thin rim round the window.
        ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("window rim"))).rect_stroke(
            window.shrink(0.5),
            WINDOW_RADIUS,
            egui::Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 22)),
            egui::StrokeKind::Inside,
        );

        self.show_pending(&ctx);
        ctx.request_repaint_after(Duration::from_millis(if self.job.is_some() { 33 } else { 250 }));
    }

    /// The window is see-through where it is not drawn: its corners are round.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }
}

/// A card: a glass slab with a heading in the heavy face, a line under it, and `add` inside.
fn card<R>(ui: &mut egui::Ui, title: &str, subtitle: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let response = egui::Frame::default().inner_margin(egui::Margin::same(20)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(heading(&t(title).to_uppercase(), 17.0));
        if !subtitle.is_empty() {
            ui.label(RichText::new(t(subtitle)).size(11.0).color(MUTED));
        }
        ui.add_space(12.0);
        add(ui)
    });
    remember_glass(ui, ui.scope_id().with(("card", title)), response.response.rect, 16.0);
    ui.add_space(4.0);
    response.inner
}

/// `count` items in three columns (two when narrow), as the MISTY launcher's server list: `add` draws item `i`.
fn grid(ui: &mut egui::Ui, count: usize, mut add: impl FnMut(&mut egui::Ui, usize)) {
    let columns = if ui.available_width() > 720.0 { 3 } else { 2 };
    ui.columns(columns, |cols| {
        for i in 0..count {
            add(&mut cols[i % columns], i);
        }
    });
}

/// One tile of a [`grid`]: a glass slab as tall as what it holds.
fn tile(ui: &mut egui::Ui, key: impl std::hash::Hash + std::fmt::Debug, add: impl FnOnce(&mut egui::Ui)) {
    let response = egui::Frame::default().inner_margin(egui::Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        add(ui);
    });
    remember_glass(ui, ui.scope_id().with(key), response.response.rect, 14.0);
    ui.add_space(6.0);
}

/// An on/off switch: a pill with a knob, violet when on.
fn toggle_switch(on: &mut bool) -> impl egui::Widget + '_ {
    move |ui: &mut egui::Ui| {
        let size = Vec2::new(40.0, 22.0);
        let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::click());
        if response.clicked() {
            *on = !*on;
            response.mark_changed();
        }
        let t = ui.ctx().animate_bool_responsive(response.id, *on);
        let fill = if *on { PINK } else { Color32::from_rgba_unmultiplied(255, 255, 255, 30) };
        ui.painter().rect_filled(rect, size.y / 2.0, fill);
        let x = egui::lerp(rect.left() + 11.0..=rect.right() - 11.0, t);
        ui.painter().circle_filled(Pos2::new(x, rect.center().y), 8.0, Color32::WHITE);
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

/// What this start will be, for Home's pill: the console, the upscaling, frame generation, ray tracing.
fn start_summary(run: &Settings) -> String {
    let mut parts = vec![if run.series_s { "Series S" } else { "Series X" }.to_string()];
    if run.dlss {
        parts.push(if run.dlss_mode.is_empty() { "DLSS".into() } else { format!("DLSS {}", run.dlss_mode) });
    }
    if run.fsr_frame_gen {
        parts.push("FSR 3 frame gen".into());
    } else if !run.no_frame_gen && run.frame_gen > 1 {
        parts.push(format!("Frame gen {}x", run.frame_gen));
    }
    if run.hardware_rt {
        parts.push("Ray tracing (hardware)".into());
    } else if run.ray_tracing {
        parts.push("Ray tracing".into());
    }
    parts.join(" · ").to_uppercase()
}

/// A setting: its name and what it does in a column of fixed width, so that every row's control starts at the
/// same place, then the control.
fn row(ui: &mut egui::Ui, label: &str, hint: &str, add: impl FnOnce(&mut egui::Ui)) {
    const NAMES: f32 = 340.0;
    ui.push_id(label, |ui| {
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(Vec2::new(NAMES, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(NAMES);
                ui.label(widgets::label(&t(label), 13.0, TEXT));
                if !hint.is_empty() {
                    ui.label(RichText::new(t(hint)).size(10.5).color(MUTED));
                }
            });
            ui.add_space(16.0);
            add(ui);
        });
        ui.add_space(6.0);
    });
}

fn default_home_art(repo: &Path) -> PathBuf {
    // Joe deSousa, Miami Sunset, CC0: https://commons.wikimedia.org/wiki/File:Miami_Sunset_(45863661094).jpg
    let photo = repo.join("assets").join("miami-sunset.png");
    if photo.is_file() { photo } else { repo.join("assets").join("hero.png") }
}

fn folder_row(ui: &mut egui::Ui, label: &str, hint: &str, value: &mut String) {
    row(ui, label, hint, |ui| {
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(value).desired_width(380.0));
            if ui.button(t("Browse ...")).clicked() {
                let mut dialog = rfd::FileDialog::new();
                if !value.trim().is_empty() {
                    dialog = dialog.set_directory(value.trim());
                }
                if let Some(dir) = dialog.pick_folder() {
                    *value = dir.display().to_string();
                }
            }
        });
    });
}

fn combo(ui: &mut egui::Ui, id: &str, current: &mut String, options: &[(&str, &str)], width: f32) {
    let selected = options
        .iter()
        .find(|(value, _)| value == current)
        .map(|(_, label)| *label)
        .unwrap_or(current.as_str())
        .to_string();
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(t(&selected))
        .show_ui(ui, |ui| {
            for (value, label) in options {
                ui.selectable_value(current, (*value).to_string(), t(label));
            }
        });
}

fn combo_pairs(
    ui: &mut egui::Ui,
    id: &str,
    current: &mut String,
    options: &[(String, String)],
    width: f32,
) {
    let selected = options
        .iter()
        .find(|(value, _)| value == current)
        .map(|(_, label)| label.clone())
        .unwrap_or_else(|| current.clone());
    egui::ComboBox::from_id_salt(id)
        .width(width)
        .selected_text(t(&selected))
        .show_ui(ui, |ui| {
            for (value, label) in options {
                ui.selectable_value(current, value.clone(), t(label));
            }
        });
}

fn check_game(folder: &str) -> String {
    if folder.trim().is_empty() {
        String::new()
    } else if settings::game_exe_present(folder) {
        format!("Found {EXPECTED_EXE}")
    } else {
        format!("{EXPECTED_EXE} is not in this folder")
    }
}

fn display_command(command: &[String]) -> String {
    command
        .iter()
        .map(|arg| {
            if arg.contains(' ') {
                format!("\"{arg}\"")
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn tool_label(name: &str) -> &'static str {
    match name {
        "update" => "the update",
        "get_dlss" => "the DLSS download",
        "get_fidelityfx" => "the FidelityFX download",
        "build" => "the runtime build",
        "precompile_all" => "the full precompile",
        "optiscaler_on" | "optiscaler_off" => "OptiScaler",
        "gpu_timeout" => "the GPU timeout fix",
        _ => "the tool",
    }
}

fn tool_state(name: &str) -> &'static str {
    match name {
        "update" => "Updating",
        "get_dlss" => "Fetching the DLSS files",
        "get_fidelityfx" => "Fetching the FidelityFX files",
        "build" => "Rebuilding the runtime",
        "precompile_all" => "Preparing shaders",
        _ => "Running",
    }
}

fn git_version(repo: &Path) -> String {
    if let Ok(build) = std::fs::read_to_string(repo.join("BUILD.txt"))
        && let Some(revision) = build.lines().next().and_then(|s| s.strip_prefix("Victoria source: "))
        && revision.len() == 40 && revision.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return revision[..12].into();
    }
    let output = Command::new("git")
        .args(["-C", &repo.to_string_lossy(), "rev-parse", "--short", "HEAD"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    match output {
        Ok(out) if out.status.success() => String::from_utf8_lossy(&out.stdout).trim().to_string(),
        _ => "unknown".into(),
    }
}
