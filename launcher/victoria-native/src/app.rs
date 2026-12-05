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
use crate::widgets::{self, Icon, Tone, heading, label, pill, remember_glass, round_icon};
use eframe::egui::{self, Color32, Pos2, Rect, RichText, Vec2};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const ABOUT: &str = "Victoria is a performance fork of mandy (formerly Leonida), tuned for RTX 20-series cards: a one-click start, XeSS frame generation on RTX 20 and 30 cards through OptiScaler, the Victoria Debug Menu (a trainer by Travers on UnknownCheats, with his permission), a full precompile and a GPU timeout fix. Like mandy, it runs your own copy of the Xbox Series build of GTA VI on a PC: a loader that maps the game's executable and a Direct3D 12 layer that draws its frames on your graphics card. It is an unofficial, independent project. It is not made, endorsed or supported by the game's publisher, and it contains none of the game: you build it from a copy you own, and nothing goes online.";

const CREDITS: &str = "Built on the work of others (full credits in README.md and README-mandy.md):
  - ProjectLeonida/mandy and its contributors: the runtime Victoria is built on
  - trustno1-coder/VIctory-NVIDIA, Kemerd/Broadside-RT, readmet3xt-lab/Foxhound, Darner and AirKyzzZ/VIctory-Turing
  - OptiScaler (GPL-3.0) for XeSS frame generation; Travers on UnknownCheats for the Victoria Debug Menu
  - VIctory by Marvisak and its contributors: the loader, the runtime services, the Direct3D 12 back end, the shader recompiler
  - avatarmanz/VIctory-7900XTX, the fork this one started from
  - fxceless/victory-fork, DexNom/VIctory, Belobug/VIctory-Belobug-AMD, FQY55kai/ZJOU-VICTORY, myokex/victory-amd, and the people named in d3d12/README.md
  - NVIDIA's DLSS and Streamline, which you fetch yourself under NVIDIA's own licences

Licence: GPL-3.0-or-later (the LICENSE file in the repository). The launcher is part of it.";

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

    fn icon(self) -> Icon {
        match self {
            Page::Play => Icon::Home,
            Page::Settings => Icon::Gear,
            Page::Controls => Icon::Pad,
            Page::Mods => Icon::Grid,
            Page::Saves => Icon::Save,
            Page::Tools => Icon::Wrench,
            Page::About => Icon::Info,
        }
    }
}

/// The window's corner radius, and the sidebar's width.
const WINDOW_RADIUS: f32 = 16.0;
const SIDEBAR: f32 = 88.0;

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
    chain: Option<Chain>,
    log: Vec<String>,
    state: String,
    note: Option<(String, Instant)>,
    last_exit: Option<i32>,
    diagnostic: bool,
    logo: Option<egui::TextureHandle>,
    /// Victoria's VI mark (assets/logo.png), at the top of the sidebar.
    mark: Option<egui::TextureHandle>,
    /// The Victoria wordmark (assets/victoria-wordmark.png), Home's title.
    wordmark: Option<egui::TextureHandle>,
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
        let mark = theme::load_trimmed_texture(&cc.egui_ctx, &repo.join("assets").join("logo.png"), "mark");
        let wordmark = theme::load_trimmed_texture(&cc.egui_ctx, &repo.join("assets").join("victoria-wordmark.png"), "wordmark");
        // The art behind the pages (assets/, kept in the repository): Home's sunset skyline, or the picture
        // the settings name, and the night skyline behind the others; either stands in for a missing other.
        let assets = repo.join("assets");
        let home_art = if settings.background.trim().is_empty() {
            assets.join("hero.png")
        } else {
            PathBuf::from(settings.background.trim())
        };
        let mut live = live::Live::new();
        let home = theme::load_image(&home_art).map(|image| live.add_art(&cc.egui_ctx, image));
        let pages = theme::load_image(&assets.join("victoria-hero.png")).map(|image| live.add_art(&cc.egui_ctx, image));
        let (art_home, art_pages) = (home.or(pages).unwrap_or(0), pages.or(home).unwrap_or(0));
        let version = git_version(&repo);
        let game_check = check_game(&settings.game_dir);
        let mut app = Self {
            repo,
            settings,
            page: Page::Play,
            job: None,
            chain: None,
            log: Vec::new(),
            state: "Ready".into(),
            note: None,
            last_exit: None,
            diagnostic: false,
            logo,
            mark,
            wordmark,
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
        self.settings.normalise();
        if !settings::game_exe_present(&self.settings.game_dir) {
            self.flash(format!(
                "Choose the game folder first: {EXPECTED_EXE} is not there."
            ));
            self.page = Page::Settings;
            return;
        }
        self.card = cards::facts_from(&self.cards, &self.settings.adapter);
        let mut own = self.settings.clone();
        if diagnostic {
            own.log = true;
        }
        let mut args = commands::switch_args(&own);
        // The "This start" text, when edited by hand, is what PLAY passes.
        if self.args_edited {
            args = commands::split_switch_line(&self.start_args);
            if diagnostic && !args.iter().any(|a| a == "-Log") {
                args.push("-Log".into());
            }
        }
        let chosen = commands::chosen_switches(&args, &self.settings.last_switches);
        let mut run = cards::for_card(&self.settings, &self.card);
        if diagnostic {
            run.log = true;
        }
        let extra: Vec<(&str, String)> = if diagnostic {
            vec![("LEONIDA_D3D12_DRED", "1".into())]
        } else {
            Vec::new()
        };
        let mask = cards::card_mask(&self.card);
        match commands::play_command(&run, &self.repo, Some(&chosen), &extra, &mask, &args) {
            Ok(command) => {
                let snapshot = serde_json::to_string(&args).unwrap_or_default();
                let fetches = if self.settings.fetch_needed {
                    cards::needed_files(&self.card, &self.repo, &run)
                } else {
                    Vec::new()
                };
                if fetches.is_empty() {
                    self.start_game(command, diagnostic, snapshot, true);
                } else {
                    self.chain = Some(Chain {
                        names: fetches,
                        game: command,
                        failed: Vec::new(),
                        first: true,
                        diagnostic,
                        snapshot,
                    });
                    self.next_fetch();
                }
            }
            Err(why) => self.flash(why),
        }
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
                if let Some(job) = self.job.as_mut() {
                    job.stop();
                }
                self.log.push("Stopping ...".into());
                self.state = "Stopping".into();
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
        ctx.copy_text(commands::info_text(&self.settings, &self.version));
        self.flash("Copied your info to the clipboard.");
    }

    /// The sidebar, as the MISTY launcher's: the mark at the top, the pages as round icons in a glass pill in
    /// the middle, About in its own glass circle at the foot, on a darker band.
    fn sidebar(&mut self, ui: &mut egui::Ui, rect: Rect) {
        // (Its darker band is the backdrop's, under the glass: `live::Live::paint`.)
        // Victoria's mark (assets/logo.png), as wide as the sidebar allows.
        if let Some(mark) = &self.mark {
            let size = mark.resolution_vec2();
            let w = (rect.width() - 22.0).min(size.x);
            let h = w * size.y / size.x.max(1.0);
            let at = Rect::from_min_size(Pos2::new(rect.center().x - w / 2.0, rect.top() + 20.0), Vec2::new(w, h));
            ui.painter().image(mark.id(), at, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
        }

        let pages = [Page::Play, Page::Mods, Page::Settings, Page::Controls, Page::Saves, Page::Tools];
        let (size, gap, pad) = (46.0, 6.0, 7.0);
        let height = pages.len() as f32 * size + (pages.len() - 1) as f32 * gap + 2.0 * pad;
        let group = Rect::from_center_size(rect.center(), Vec2::new(size + 2.0 * pad, height));
        remember_glass(ui, egui::Id::unique("sidebar group"), group, group.width() / 2.0);
        let mut inner = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(group.shrink(pad))
                .layout(egui::Layout::top_down(egui::Align::Center)),
        );
        inner.spacing_mut().item_spacing.y = gap;
        for page in pages {
            if round_icon(&mut inner, page.icon(), self.page == page, size, &t(page.label())).clicked() {
                self.page = page;
            }
        }
        let foot = Rect::from_center_size(Pos2::new(rect.center().x, rect.bottom() - 56.0), Vec2::splat(size + 2.0 * pad));
        remember_glass(ui, egui::Id::unique("sidebar foot"), foot, foot.width() / 2.0);
        let mut inner = ui.new_child(
            egui::UiBuilder::new().max_rect(foot.shrink(pad)).layout(egui::Layout::top_down(egui::Align::Center)),
        );
        if round_icon(&mut inner, Icon::Info, self.page == Page::About, size, &t("About")).clicked() {
            self.page = Page::About;
        }
    }

    /// The window's own minimise and close, thin lines in its top right corner.
    fn window_controls(&mut self, ui: &mut egui::Ui, window: Rect) {
        for (i, close) in [(0, true), (1, false)] {
            let centre = Pos2::new(window.right() - 26.0 - i as f32 * 32.0, window.top() + 22.0);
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

    /// The top row, as the MISTY launcher's: the game on the left, what runs in the middle (with a spinner),
    /// the card on the right.
    fn top_row(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let third = rect.width() / 3.0;
        let at = |i: f32| Rect::from_min_size(Pos2::new(rect.left() + i * third, rect.top()), Vec2::new(third, rect.height()));
        let found = settings::game_exe_present(&self.settings.game_dir);
        let mut left = ui.new_child(egui::UiBuilder::new().max_rect(at(0.0)).layout(egui::Layout::left_to_right(egui::Align::Center)));
        widgets::chip(&mut left, "game", Vec2::new(16.0, 8.0), |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(t("Your game")).size(10.5).color(MUTED));
                let (text, colour) = if found { ("GTA VI · Series build", TEXT) } else { ("Not chosen yet", WARN) };
                ui.label(label(&t(text), 13.0, colour));
            });
        });
        let mut middle = ui.new_child(egui::UiBuilder::new().max_rect(at(1.0)).layout(egui::Layout::top_down(egui::Align::Center)));
        middle.add_space(((rect.height() - 46.0) / 2.0).max(0.0));
        let running = self.job.as_ref().map(|job| (job.label.clone(), job.started.elapsed().as_secs()));
        widgets::chip(&mut middle, "status", Vec2::new(16.0, 8.0), |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    match &running {
                        Some((what, secs)) => {
                            ui.label(label(&self.state, 12.5, TEXT));
                            ui.label(RichText::new(format!("{what} · {secs}s")).size(10.5).color(MUTED));
                        }
                        None => {
                            let (colour, text) = self.rail_state();
                            ui.label(label(&t(text), 12.5, colour));
                            ui.label(RichText::new(format!("Victoria {}", self.version)).size(10.5).color(MUTED));
                        }
                    }
                });
                ui.add_space(6.0);
                if running.is_some() {
                    ui.add(egui::Spinner::new().size(18.0).color(PINK));
                }
            });
        });
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(at(2.0)).layout(egui::Layout::right_to_left(egui::Align::Center)));
        right.vertical(|ui| {
            ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let name = self.card.names.first().cloned().unwrap_or_else(|| t("Graphics card").to_string());
                ui.label(label(&name, 13.0, TEXT));
                let vram = if self.card.vram > 0 {
                    format!("{:.0} GB · ", self.card.vram as f64 / (1u64 << 30) as f64)
                } else {
                    String::new()
                };
                let console = if self.settings.series_s { "Series S" } else { "Series X" };
                ui.label(RichText::new(format!("{vram}{console}")).size(10.5).color(MUTED));
            });
        });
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
            None => (FAINT, "Ready"),
        }
    }

    /// Home's bottom row, as the MISTY launcher's: pills to the mods and the output on the left, the tools a
    /// bug report wants on the right; a note just said sits above it.
    fn home_bottom(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let mut left = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
        let on = self.mods.iter().filter(|m| m.enabled).count();
        if pill(&mut left, Some(Icon::Grid), &format!("{} ({on}/{})", t("Mods"), self.mods.len()), Tone::Glass, 38.0).clicked() {
            self.page = Page::Mods;
        }
        let output = if self.show_output { t("Hide output") } else { t("Output") };
        if pill(&mut left, Some(Icon::Log), &output, Tone::Glass, 38.0).clicked() {
            self.show_output = !self.show_output;
        }
        if let Some((text, at)) = &self.note {
            if at.elapsed() < Duration::from_secs(8) {
                left.add_space(8.0);
                left.label(RichText::new(text).size(11.5).color(MUTED));
            }
        }
        let mut right = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(egui::Layout::right_to_left(egui::Align::Center)));
        if pill(&mut right, Some(Icon::Folder), &t("Logs"), Tone::Glass, 38.0).clicked() {
            self.open_folder(settings::logs_dir());
        }
        if pill(&mut right, Some(Icon::Bug), &t("Diagnostic mode"), Tone::Glass, 38.0).clicked() {
            self.pending = Some(Pending::diagnostic());
        }
        if pill(&mut right, Some(Icon::Copy), &t("Copy my info"), Tone::Glass, 38.0).clicked() {
            let ctx = right.ctx().clone();
            self.copy_info(&ctx);
        }
    }

    /// The output drawer on Home's right: what the runtime and the scripts say.
    fn output_drawer(&mut self, ui: &mut egui::Ui, rect: Rect) {
        remember_glass(ui, egui::Id::unique("output drawer"), rect, 16.0);
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect.shrink(18.0)).layout(egui::Layout::top_down(egui::Align::Min)));
        inner.horizontal(|ui| {
            ui.label(heading(&t("OUTPUT"), 16.0));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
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
        ui.add_space(44.0);
        let run = cards::for_card(&self.settings, &self.card);
        let summary = start_summary(&run);
        widgets::chip(ui, "summary", Vec2::new(14.0, 6.0), |ui| {
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 3.5, if self.job.is_some() { ORANGE } else { PINK });
                ui.label(label(&summary, 11.5, TEXT));
            });
        });
        ui.add_space(14.0);
        // The title: Victoria's wordmark; the name in the heavy face only if its file is missing.
        match &self.wordmark {
            Some(wordmark) => {
                let size = wordmark.resolution_vec2();
                let h = 180.0f32.min(ui.available_height() * 0.4);
                ui.add(egui::Image::new(egui::load::SizedTexture::new(wordmark.id(), Vec2::new(h * size.x / size.y.max(1.0), h))));
            }
            None => {
                ui.label(heading("VICTORIA", 78.0));
            }
        }
        ui.add_space(4.0);
        ui.allocate_ui(Vec2::new(480.0, 0.0), |ui| {
            ui.label(
                RichText::new(t(
                    "Your own copy of the Xbox Series build of GTA VI, on your PC: tuned for RTX 20-series cards, \
                     with XeSS frame generation, the Victoria Debug Menu and a full shader precompile. Unofficial; \
                     nothing goes online.",
                ))
                .size(13.0)
                .color(MUTED),
            );
        });
        ui.add_space(24.0);
        ui.horizontal(|ui| {
            let running = self.job.is_some();
            if running {
                if pill(ui, Some(Icon::Stop), &t("Stop"), Tone::Danger, 48.0).clicked() {
                    self.pending = Some(Pending::stop());
                }
            } else if pill(ui, Some(Icon::Play), &t("Play"), Tone::Accent, 48.0).clicked() {
                self.start_play(false);
            }
            ui.add_space(4.0);
            if pill(ui, Some(Icon::Gear), &t("Configure"), Tone::Glass, 48.0).clicked() {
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
        } else if !self.card.nvidia && self.card.known {
            ui.add_space(14.0);
            ui.label(RichText::new(t("DLSS and Smooth Motion need an NVIDIA RTX card")).size(12.0).color(WARN));
        }
    }

    /// Settings' first card: what PLAY passes to scripts/play-d3d12.ps1, editable before pressing it.
    fn launch_options(&mut self, ui: &mut egui::Ui) {
        let run = cards::for_card(&self.settings, &self.card);
        let options = commands::switch_args(&run);
        card(ui, "Launch options", "What PLAY passes to scripts/play-d3d12.ps1", |ui| {
            // The launch arguments, editable up to PLAY: the box follows the settings until
            // the user types in it, and a reset hands the lead back to the settings.
            if !self.args_edited {
                self.start_args = options.join(" ");
            }
            let response = egui::TextEdit::singleline(&mut self.start_args)
                .font(egui::TextStyle::Monospace)
                .desired_width(ui.available_width())
                .hint_text(t("Default options"))
                .show(ui);
            if response.response.changed() {
                self.args_edited = true;
            }
            if self.args_edited {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t("PLAY passes this text; the settings no longer change it"))
                            .size(10.5)
                            .color(MUTED),
                    );
                    if ui.small_button(t("Follow the settings again")).clicked() {
                        self.args_edited = false;
                        self.start_args = options.join(" ");
                    }
                });
            } else {
                ui.label(
                    RichText::new(t("Click and type to change what PLAY passes"))
                        .size(10.5)
                        .color(MUTED),
                );
            }
            if !self.card.nvidia && self.card.known {
                ui.label(
                    RichText::new(t("DLSS and Smooth Motion need an NVIDIA RTX card"))
                        .size(10.5)
                        .color(WARN),
                );
            }
        });
    }

    fn page_settings(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Settings", "Changes apply at the next PLAY; hover any option for what it does");
        self.launch_options(ui);
        ui.add_space(12.0);

        card(ui, "Game folders", "Where your copy, its data and the mods are", |ui| {
            folder_row(ui, "Game folder", "The folder with game_scarlett_master.exe", &mut self.settings.game_dir);
            self.game_check = check_game(&self.settings.game_dir);
            let colour = if self.game_check.starts_with("Found") { OK } else { DANGER };
            if !self.settings.game_dir.trim().is_empty() {
                ui.label(RichText::new(&self.game_check).size(10.5).color(colour));
            }
            folder_row(ui, "Data folder", "Shader caches and saves. Empty: %LOCALAPPDATA%\\Leonida\\d3d12", &mut self.settings.data_dir);
            folder_row(ui, "Mods folder", "Empty: the mods folder of this repository", &mut self.settings.mods_dir);
        });

        ui.add_space(10.0);
        card(ui, "Picture", "How the game is drawn and scaled", |ui| {
            row(ui, "Profile", "Series X: 1080 to 1440 lines, the default. Series S: lighter, 720 lines taken to 1080 by DLSS.", |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.settings.series_s, false, "Series X");
                    ui.selectable_value(&mut self.settings.series_s, true, "Series S");
                });
            });
            row(ui, "DLSS", "NVIDIA's upscaler. Off: the picture is stretched instead.", |ui| {
                ui.add_enabled_ui(self.card.nvidia, |ui| {
                    ui.checkbox(&mut self.settings.dlss, t("On"));
                });
            });
            if !self.card.nvidia && self.card.known {
                ui.label(
                    RichText::new(t("DLSS and Smooth Motion need an NVIDIA RTX card"))
                        .size(10.5)
                        .color(WARN),
                );
            }
            row(ui, "DLSS mode", "A mode makes DLSS draw the picture from that share of the lines, on Series X too.", |ui| {
                ui.add_enabled_ui(self.card.nvidia, |ui| {
                    combo(ui, "dlss_mode", &mut self.settings.dlss_mode, &[
                        ("", "Auto"),
                        ("quality", "Quality"),
                        ("balanced", "Balanced"),
                        ("performance", "Performance"),
                        ("ultra", "Ultra performance"),
                    ], 200.0);
                });
            });
            row(ui, "Download the files my card needs", "Before PLAY: NVIDIA's DLSS files on an RTX card, AMD's FSR 3 files on other cards. Off: nothing is downloaded by itself.", |ui| {
                ui.checkbox(&mut self.settings.fetch_needed, t("On"));
            });
            row(ui, "Resolution", "Lines the game renders. Left out with a DLSS mode.", |ui| {
                combo(ui, "resolution", &mut self.settings.resolution, &[
                    ("", "Default"),
                    ("2160", "2160"),
                    ("1440", "1440"),
                    ("1080", "1080"),
                    ("720", "720"),
                    ("540", "540"),
                    ("480", "480"),
                ], 200.0);
            });
            row(ui, "Window shape", "The game still draws 16:9 inside it (-Aspect).", |ui| {
                combo(ui, "aspect", &mut self.settings.aspect, &[
                    ("", "Default"),
                    ("auto", "Auto"),
                    ("21:9", "21:9"),
                    ("32:9", "32:9"),
                    ("16:10", "16:10"),
                ], 200.0);
            });
            row(ui, "Picture in the window", "Fit: centred with black bars. Stretch: fills the window. Only with a window shape.", |ui| {
                combo(ui, "present_scale", &mut self.settings.present_scale, &[
                    ("", "Fit"),
                    ("fit", "Fit"),
                    ("stretch", "Stretch"),
                ], 200.0);
            });
            row(ui, "Steady bodies", "Fewer stretched or jumping bodies (the relay's first stage); slower.", |ui| {
                ui.checkbox(&mut self.settings.quality, "On");
            });
        });

        ui.add_space(10.0);
        card(ui, "Frame generation", "More frames shown per frame rendered", |ui| {
            row(ui, "Mode", "DLSS: NVIDIA's frame generation. FSR 3: AMD's, for other cards. Off: only the frames the game renders.", |ui| {
                let mut mode = if self.settings.no_frame_gen {
                    2
                } else if self.settings.fsr_frame_gen {
                    1
                } else {
                    0
                };
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut mode, 0, "DLSS");
                    ui.selectable_value(&mut mode, 1, "FSR 3");
                    ui.selectable_value(&mut mode, 2, "Off");
                });
                self.settings.no_frame_gen = mode == 2;
                self.settings.fsr_frame_gen = mode == 1;
            });
            row(ui, "Multiplier", "Frames shown per frame rendered, with DLSS (-FrameGen). 3x and more need an RTX 50.", |ui| {
                ui.add_enabled_ui(self.card.nvidia, |ui| {
                    let mut value = self.settings.frame_gen.to_string();
                    combo(ui, "frame_gen", &mut value, &[
                        ("0", "Auto"),
                        ("2", "2x"),
                        ("3", "3x"),
                        ("4", "4x"),
                        ("5", "5x"),
                        ("6", "6x"),
                    ], 200.0);
                    self.settings.frame_gen = value.parse().unwrap_or(0);
                });
            });
            row(ui, "Frame limit", "Auto follows your PC. A number holds the frames shown to it.", |ui| {
                combo(ui, "fg_limit", &mut self.settings.fg_limit, &[
                    ("", "Auto"),
                    ("30", "30"),
                    ("40", "40"),
                    ("60", "60"),
                    ("0", "No limit"),
                ], 200.0);
            });
            row(ui, "Smooth Motion", "NVIDIA's driver doubles the frames shown (RTX 40 and 50). A trial.", |ui| {
                ui.add_enabled_ui(self.card.nvidia, |ui| {
                    ui.checkbox(&mut self.settings.smooth_motion, t("On"));
                });
            });
            if self.settings.fsr_frame_gen {
                let note = cards::fsr3_note(
                    "fsr",
                    cards::fidelityfx_present(&self.repo),
                    self.settings.fetch_needed,
                );
                if let Some(note) = note {
                    ui.label(RichText::new(t(note)).size(10.5).color(WARN));
                }
            }
        });

        ui.add_space(10.0);
        card(ui, "Ray tracing", "Off by default", |ui| {
            row(
                ui,
                "Ray tracing",
                "Software: the game's own, on the ray-tracing cores where the card has them, else in shaders (-RayTracing). Hardware: the cores (-HardwareRT). Also in F1 > Rays & light.",
                |ui| {
                    // 0 off, 1 software, 2 hardware: the F1 menu's RAY TRACING row.
                    let mut mode = if self.settings.hardware_rt { 2 } else if self.settings.ray_tracing { 1 } else { 0 };
                    ui.horizontal(|ui| {
                        ui.selectable_value(&mut mode, 0, "Off");
                        ui.selectable_value(&mut mode, 1, "Software");
                        ui.selectable_value(&mut mode, 2, "Hardware");
                    });
                    self.settings.ray_tracing = mode == 1;
                    self.settings.hardware_rt = mode == 2;
                },
            );
        });

        ui.add_space(10.0);
        card(ui, "Shaders", "Compile before the game instead of while playing", |ui| {
            row(ui, "Prepare shaders before starting", "Compiles what the game needs first, so it stutters less. Off: -NoPrecompile.", |ui| {
                ui.checkbox(&mut self.settings.precompile, "On");
            });
            row(ui, "Precompile every pipeline", "Every pipeline, once: very long the first time. Needs Prepare shaders, which it turns on.", |ui| {
                if ui.checkbox(&mut self.settings.precompile_all, "On").changed()
                    && self.settings.precompile_all
                {
                    self.settings.precompile = true;
                }
            });
            ui.add_space(4.0);
            egui::Frame::default()
                .fill(PANEL2)
                .stroke(egui::Stroke::new(1.0, LINE))
                .corner_radius(8)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new(
                            "NVIDIA: set Shader Cache Size to Unlimited (Control Panel › Manage 3D settings › Global), or part of it is compiled again in game.",
                        )
                        .size(10.5)
                        .color(WARN),
                    );
                });
        });

        ui.add_space(10.0);
        card(ui, "General, diagnostics & advanced", "For bug reports; nothing here changes how the game looks", |ui| {
            row(ui, "Graphics card", "The card the game runs on (-Adapter). Default: Windows' own choice.", |ui| {
                let options = cards::adapter_options(&self.cards, &self.settings.adapter);
                let before = self.settings.adapter.clone();
                combo_pairs(ui, "adapter", &mut self.settings.adapter, &options, 300.0);
                if self.settings.adapter != before {
                    self.card = cards::facts_from(&self.cards, &self.settings.adapter);
                }
            });
            if self.card.known {
                let names = self.card.names.join(" · ");
                let vendor = if self.card.vendor.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", self.card.vendor)
                };
                let vram = if self.card.vram > 0 {
                    format!(" · {:.0} GB", self.card.vram as f64 / (1u64 << 30) as f64)
                } else {
                    String::new()
                };
                ui.label(
                    RichText::new(format!("{names}{vendor}{vram}"))
                        .size(10.5)
                        .color(FAINT),
                );
            }
            row(ui, "Language", "The window's language. System follows Windows.", |ui| {
                let options = i18n::options();
                let before = self.settings.language.clone();
                combo_pairs(ui, "language", &mut self.settings.language, &options, 200.0);
                if self.settings.language != before {
                    i18n::set_language(&self.repo, &self.settings.language);
                    let _ = self.settings.save();
                }
            });
            row(ui, "Log to a file", "Writes the game's output to the logs folder (-Log).", |ui| {
                ui.checkbox(&mut self.settings.log, t("On"));
            });
            row(ui, "Crash tracing (DRED)", "When the graphics card stops the game, the log says what it was doing.", |ui| {
                ui.checkbox(&mut self.settings.dred, "On");
            });
            row(ui, "Capture", "F9 saves a frame (-Capture).", |ui| {
                ui.checkbox(&mut self.settings.capture, "On");
            });
            row(ui, "Advanced options", "LEONIDA_* variables for the runtime, as NAME=value separated by ;. Only when someone asks you to.", |ui| {
                ui.add(
                    egui::TextEdit::multiline(&mut self.settings.advanced)
                        .desired_rows(3)
                        .desired_width(f32::INFINITY)
                        .font(egui::TextStyle::Monospace)
                        .hint_text("LEONIDA_EXAMPLE=1; LEONIDA_OTHER=2"),
                );
            });
            let (_, wrong) = commands::parse_advanced(&self.settings.advanced);
            self.advanced_wrong = wrong;
            if !self.advanced_wrong.is_empty() {
                ui.label(
                    RichText::new(format!(
                        "Not passed (not NAME=value with a LEONIDA_ name): {}",
                        self.advanced_wrong.join("; ")
                    ))
                    .size(10.5)
                    .color(DANGER),
                );
            }
        });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if pill(ui, Some(Icon::Check), &t("Save"), Tone::Accent, 40.0).clicked() {
                self.settings.normalise();
                match self.settings.save() {
                    Ok(()) => self.flash("Saved to %APPDATA%\\Leonida\\launcher.json"),
                    Err(why) => self.flash(why),
                }
                self.card = cards::facts_from(&self.cards, &self.settings.adapter);
                i18n::set_language(&self.repo, &self.settings.language);
                self.refresh_mods();
                self.refresh_saves();
            }
            if ui.button("Copy my info").clicked() {
                self.copy_info(ui.ctx());
            }
            if ui.button("Run in diagnostic mode").clicked() {
                self.pending = Some(Pending::diagnostic());
            }
        });
    }

    fn page_controls(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Controls", "Your own gamepad and keyboard binds, passed as LEONIDA_KBM_BINDS");
        card(ui, "Binds", "One entry per line or separated by ; — Action=Key, e.g. Cross=Space", |ui| {
            ui.add(
                egui::TextEdit::multiline(&mut self.settings.kbm_binds)
                    .desired_rows(12)
                    .desired_width(f32::INFINITY)
                    .font(egui::TextStyle::Monospace)
                    .hint_text("Cross=Space; Circle=Esc; Triangle=Tab; Square=R"),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Save").clicked() {
                    self.settings.normalise();
                    match self.settings.save() {
                        Ok(()) => self.flash("Binds saved."),
                        Err(why) => self.flash(why),
                    }
                }
                if ui.button("Clear").clicked() {
                    self.settings.kbm_binds.clear();
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Keys: letters, digits, F1–F12, Numpad0–Numpad9, Space, Enter, Tab, Esc, Backspace, LShift, RShift, LCtrl, RCtrl, Up, Down, Left, Right, Insert, Delete, Home, End, PageUp, PageDown, MouseLeft, MouseRight.",
                )
                .size(10.5)
                .color(FAINT),
            );
        });
    }

    fn page_mods(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Mods", "The mods in your mods folder; a switch turns one on or off");
        ui.horizontal(|ui| {
            if pill(ui, Some(Icon::Check), &t("Refresh"), Tone::Glass, 34.0).clicked() {
                self.refresh_mods();
            }
            if pill(ui, Some(Icon::Folder), &t("Open mods folder"), Tone::Glass, 34.0).clicked() {
                self.open_folder(settings::mods_dir_of(&self.settings, &self.repo));
            }
        });
        ui.add_space(14.0);
        if self.mods.is_empty() {
            ui.label(RichText::new(t("No mods with a mod.json in this folder.")).size(12.0).color(FAINT));
        }
        let mut toggle: Option<(usize, bool)> = None;
        grid(ui, self.mods.len(), |ui, index| {
            let row = &self.mods[index];
            tile(ui, ("mod", index), |ui| {
                ui.horizontal(|ui| {
                    let (dot, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                    widgets::draw_icon(ui.painter(), Icon::Grid, dot.center(), 16.0, if row.enabled { PINK } else { FAINT });
                    ui.label(heading(&row.name.to_uppercase(), 17.0));
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    widgets::tag(ui, &row.folder);
                    widgets::tag(ui, &format!("{} {}", row.swaps, t("swaps")));
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let (text, colour) = if row.enabled { (t("On"), OK) } else { (t("Off"), FAINT) };
                    ui.label(label(&text, 12.0, colour));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut enabled = row.enabled;
                        if ui.add(toggle_switch(&mut enabled)).changed() {
                            toggle = Some((index, enabled));
                        }
                    });
                });
            });
        });
        if let Some((index, enabled)) = toggle {
            let path = self.mods[index].path.clone();
            match mods::set_enabled(&path, enabled) {
                Ok(()) => self.refresh_mods(),
                Err(why) => self.flash(why),
            }
        }
        if !self.mod_errors.is_empty() {
            ui.add_space(8.0);
            for error in &self.mod_errors {
                ui.label(RichText::new(error).size(10.5).color(DANGER));
            }
        }
    }

    fn page_saves(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Saves", "Back up and restore the runtime's save containers");
        card(ui, "Your saves", "Close the game before restoring", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Back up all saves").clicked() {
                    self.backup_all();
                }
                if ui.button("Restore a backup…").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .add_filter("Save backups", &["zip"])
                        .pick_file()
                    {
                        self.pending = Some(Pending::new(
                            "Restore a backup",
                            format!(
                                "Put the containers of {} back, replacing the same ones? The current saves are backed up first.",
                                path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
                            ),
                            "Restore",
                            Action::Restore(path),
                        ));
                    }
                }
                if ui.button("Open saves folder").clicked() {
                    self.open_folder(saves::saves_root(&self.settings.data_root()));
                }
            });
            if let Some((note, at)) = &self.save_note {
                if at.elapsed() < Duration::from_secs(10) {
                    ui.add_space(6.0);
                    ui.label(RichText::new(note).size(10.5).color(MUTED));
                }
            }
            ui.add_space(10.0);
            if self.containers.is_empty() {
                ui.label(RichText::new("No save containers found.").size(11.0).color(FAINT));
            } else {
                egui::Grid::new("containers").num_columns(4).spacing([18.0, 6.0]).show(ui, |ui| {
                    ui.label(RichText::new("Save").size(10.5).color(FAINT));
                    ui.label(RichText::new("Version").size(10.5).color(FAINT));
                    ui.label(RichText::new("Size").size(10.5).color(FAINT));
                    ui.label(RichText::new("Changed").size(10.5).color(FAINT));
                    ui.end_row();
                    for container in &self.containers {
                        let name = if container.display.is_empty() {
                            &container.name
                        } else {
                            &container.display
                        };
                        ui.label(RichText::new(name).size(12.0).color(TEXT))
                            .on_hover_text(format!(
                                "{}/{}/{}",
                                container.user, container.config, container.folder
                            ));
                        ui.label(RichText::new(format!("v{}", container.version)).size(11.0).color(MUTED));
                        ui.label(RichText::new(saves::size_text(container.size)).size(11.0).color(MUTED));
                        ui.label(
                            RichText::new(saves::time_text(container.modified))
                                .size(11.0)
                                .color(MUTED),
                        );
                        ui.end_row();
                    }
                });
            }
        });

        ui.add_space(10.0);
        card(ui, "Backups", "The ZIP files in the data folder's save-backups", |ui| {
            if self.backups.is_empty() {
                ui.label(RichText::new("No backups yet.").size(11.0).color(FAINT));
            }
            let mut restore: Option<PathBuf> = None;
            for backup in &self.backups {
                ui.horizontal(|ui| {
                    let name = backup
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    ui.label(RichText::new(name).size(11.5).color(TEXT));
                    if ui.button("Restore").clicked() {
                        restore = Some(backup.clone());
                    }
                });
            }
            if let Some(path) = restore {
                self.pending = Some(Pending::new(
                    "Restore a backup",
                    "Put this backup's containers back, replacing the same ones? The current saves are backed up first.",
                    "Restore",
                    Action::Restore(path),
                ));
            }
        });
    }

    fn page_tools(&mut self, ui: &mut egui::Ui) {
        self.page_head(ui, "Tools", "Victoria's own scripts; what they say shows in Home's output");
        let items: [(&'static str, &str, &str, bool, Icon); 11] = [
            ("update", "Update Victoria", "git pull, then a rebuild if the runtime changed", true, Icon::Check),
            ("get_dlss", "Fetch NVIDIA DLSS files", "Downloads about 70 MB from NVIDIA's GitHub, once", true, Icon::Card),
            ("get_fidelityfx", "Fetch AMD FidelityFX files", "Downloads about 29 MB from AMD's GitHub, once (FSR 3)", true, Icon::Card),
            ("build", "Rebuild the runtime", "d3d12\\scripts\\build-nvidia.ps1 (a few minutes)", true, Icon::Wrench),
            ("precompile_all", "Precompile everything", "Every pipeline the game has made, without starting it (an hour or more the first time)", true, Icon::Grid),
            ("optiscaler_on", "XeSS frame generation on", "OptiScaler for RTX 20 and 30 cards (fetched from its GitHub release once)", true, Icon::Play),
            ("optiscaler_off", "XeSS frame generation off", "Removes OptiScaler from the game's folder", true, Icon::Stop),
            ("gpu_timeout", "Fix GPU timeouts", "Raises Windows' GPU timeout to 10 s (administrator, then restart)", true, Icon::Gear),
            ("clear_cache", "Clear shader cache", "Deletes the shaders and pipelines made so far; your saves stay", true, Icon::Bug),
            ("", "Open the logs folder", "The files -Log and the diagnostic mode write", false, Icon::Folder),
            ("", "Open the screenshots folder", "The F4 menu's screenshots, else the F9 captures", false, Icon::Folder),
        ];
        let mut clicked: Option<usize> = None;
        grid(ui, items.len(), |ui, i| {
            let (_, title, note, confirm, icon) = items[i];
            tile(ui, ("tool", i), |ui| {
                ui.horizontal(|ui| {
                    let (spot, _) = ui.allocate_exact_size(Vec2::splat(20.0), egui::Sense::hover());
                    widgets::draw_icon(ui.painter(), icon, spot.center(), 16.0, PINK);
                    ui.label(heading(&t(title).to_uppercase(), 15.0));
                });
                ui.add_space(2.0);
                ui.label(RichText::new(t(note)).size(11.0).color(MUTED));
                ui.add_space(8.0);
                // One row high: a right-to-left layout on its own would take the column's whole height.
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (text, icon) = if confirm { (t("Run"), Icon::Play) } else { (t("Open"), Icon::Folder) };
                        if pill(ui, Some(icon), &text, Tone::Glass, 32.0).clicked() {
                            clicked = Some(i);
                        }
                    });
                });
            });
        });
        if let Some(i) = clicked {
            let (name, title, note, confirm, _) = items[i];
                        if !confirm {
                            if title.starts_with("Open the logs") {
                                self.open_folder(settings::logs_dir());
                            } else {
                                self.open_screenshots();
                            }
                        } else if name == "update" {
                            self.pending = Some(Pending::new(
                                "Update Victoria",
                                "Run git pull in the Victoria folder, then rebuild the runtime if it changed (a few minutes)?",
                                "Update",
                                Action::Tool("update"),
                            ));
                        } else if name == "get_dlss" || name == "get_fidelityfx" {
                            self.pending = Some(Pending::new(
                                title,
                                note,
                                "Download",
                                Action::Tool(name),
                            ));
                        } else if name == "clear_cache" {
                            let path = commands::cache_dir(&self.settings, &self.repo);
                            let size = saves::size_text(commands::folder_size(&path));
                            self.pending = Some(Pending::new(
                                title,
                                format!(
                                    "This deletes {} ({}): the shaders and pipelines made so far. The next start makes them again, which takes a while.\n\nYour saves are not touched.",
                                    path.display(),
                                    size
                                ),
                                "Delete",
                                Action::ClearCache,
                            ));
                        } else {
                            self.pending = Some(Pending::new(title, note, "Run", Action::Tool(name)));
                        }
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
                self.state = commands::state_for_line(&self.state, &line);
                self.log.push(line);
            }
            if self.log.len() > 4000 {
                let extra = self.log.len() - 4000;
                self.log.drain(0..extra);
            }
            if let Some(code) = job.poll() {
                for line in job.drain() {
                    self.state = commands::state_for_line(&self.state, &line);
                    self.log.push(line);
                }
                let label = job.label.clone();
                let kind = job.kind;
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
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }

        self.live.update(&ctx);
        let window = ctx.viewport_rect();
        let art = if self.page == Page::Play { self.art_home } else { self.art_pages };
        // The layout, as the MISTY launcher's: the sidebar, then the page under a row of chips.
        let side = Rect::from_min_max(window.min, Pos2::new(window.left() + SIDEBAR, window.bottom()));
        self.live.paint(&ctx, window, WINDOW_RADIUS, art, side, &self.glass);
        self.sidebar(root, side);
        let content = Rect::from_min_max(Pos2::new(side.right() + 40.0, window.top()), Pos2::new(window.right() - 40.0, window.bottom()));
        // The window moves by its top (it has no title bar of Windows' own); a double click maximises it.
        let top = Rect::from_min_max(Pos2::new(side.right(), window.top()), Pos2::new(window.right() - 80.0, window.top() + 96.0));
        let drag = root.interact(top, egui::Id::unique("window drag"), egui::Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag.double_clicked() {
            let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
        self.top_row(root, Rect::from_min_max(Pos2::new(content.left(), window.top() + 40.0), Pos2::new(content.right(), window.top() + 92.0)));

        let home = self.page == Page::Play;
        let bottom = if home { window.bottom() - 96.0 } else { window.bottom() - 20.0 };
        let page = Rect::from_min_max(Pos2::new(content.left(), window.top() + 108.0), Pos2::new(content.right(), bottom));
        let mut ui = root.new_child(egui::UiBuilder::new().max_rect(page).layout(egui::Layout::top_down(egui::Align::Min)));
        ui.set_clip_rect(page.expand2(Vec2::new(24.0, 0.0)));
        if home {
            self.page_play(&mut ui);
            if self.show_output || (self.job.is_some() && !self.log.is_empty()) {
                let drawer = Rect::from_min_max(Pos2::new(page.center().x + 40.0, page.top() + 30.0), Pos2::new(page.right(), page.bottom() - 8.0));
                self.output_drawer(root, drawer);
            }
            let row = Rect::from_min_max(Pos2::new(content.left(), window.bottom() - 82.0), Pos2::new(content.right(), window.bottom() - 34.0));
            self.home_bottom(root, row);
        } else {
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
