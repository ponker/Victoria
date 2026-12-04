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
use eframe::egui::{self, Color32, RichText};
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
    const ALL: [Page; 7] = [
        Page::Play,
        Page::Settings,
        Page::Controls,
        Page::Mods,
        Page::Saves,
        Page::Tools,
        Page::About,
    ];

    fn label(self) -> &'static str {
        match self {
            Page::Play => "PLAY",
            Page::Settings => "SETTINGS",
            Page::Controls => "CONTROLS",
            Page::Mods => "MODS",
            Page::Saves => "SAVES",
            Page::Tools => "TOOLS",
            Page::About => "ABOUT",
        }
    }
}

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
    hero: Option<egui::TextureHandle>,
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
        let background = if settings.background.trim().is_empty() {
            repo.join("assets").join("hero.png")
        } else {
            PathBuf::from(settings.background.trim())
        };
        let hero = theme::load_texture(&cc.egui_ctx, &background, "hero");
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
            hero,
            live: live::Live::new(),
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

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("nav")
            .frame(
                egui::Frame::default()
                    .fill(Color32::from_rgba_unmultiplied(15, 6, 30, 205))
                    .inner_margin(egui::Margin::symmetric(18, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = &self.logo {
                        let h = 34.0;
                        let w = h * logo.resolution_vec2().x / logo.resolution_vec2().y;
                        ui.add(egui::Image::new(egui::load::SizedTexture::new(
                            logo.id(),
                            egui::vec2(w, h),
                        )));
                    } else {
                        ui.label(RichText::new("VICTORIA").size(17.0).strong().color(PINK));
                    }
                    ui.add_space(20.0);
                    for page in Page::ALL {
                        tab(ui, &mut self.page, page);
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (colour, text) = self.rail_state();
                        ui.label(RichText::new(text).size(11.0).color(MUTED));
                        ui.label(RichText::new("●").size(12.0).color(colour));
                    });
                });
            });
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

    fn bottom_bar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("status")
            .frame(
                egui::Frame::default()
                    .fill(Color32::from_rgba_unmultiplied(15, 6, 30, 205))
                    .inner_margin(egui::Margin::symmetric(18, 6)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Victoria {}", self.version))
                            .size(10.5)
                            .color(FAINT),
                    );
                    let running = self
                        .job
                        .as_ref()
                        .map(|job| (job.label.clone(), job.started.elapsed().as_secs()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some((label, secs)) = running {
                            ui.label(
                                RichText::new(format!("{label} · {secs}s"))
                                    .size(10.5)
                                    .color(MUTED),
                            );
                            if ui.button("Stop").clicked() {
                                self.pending = Some(Pending::stop());
                            }
                        }
                        if let Some((text, at)) = &self.note {
                            if at.elapsed() < Duration::from_secs(8) {
                                ui.label(RichText::new(text).size(10.5).color(MUTED));
                            }
                        }
                    });
                });
            });
    }

    fn page_play(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        if let Some(hero) = &self.hero {
            let h = (width * 0.22).clamp(110.0, 190.0);
            let response = ui.add(
                egui::Image::new(egui::load::SizedTexture::new(hero.id(), egui::vec2(width, h)))
                    .corner_radius(14),
            );
            ui.painter().rect_filled(
                response.rect,
                14,
                Color32::from_rgba_unmultiplied(12, 6, 24, 38),
            );
        } else {
            egui::Frame::default()
                .fill(PANEL)
                .corner_radius(14)
                .inner_margin(egui::Margin::same(24))
                .show(ui, |ui| {
                    ui.label(RichText::new("VICTORIA").size(34.0).strong().color(PINK));
                    ui.label(
                        RichText::new("Runs your own copy of GTA VI · Unofficial")
                            .size(12.0)
                            .color(MUTED),
                    );
                });
        }
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let running = self.job.is_some();
            let (label, fill) = if running { ("STOP", DANGER) } else { ("PLAY", PINK) };
            let button = egui::Button::new(
                RichText::new(label)
                    .size(22.0)
                    .strong()
                    .color(Color32::WHITE),
            )
            .fill(fill)
            .corner_radius(28)
            .min_size(egui::vec2(190.0, 54.0));
            if ui.add(button).clicked() {
                if running {
                    self.pending = Some(Pending::stop());
                } else {
                    self.start_play(false);
                }
            }
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(RichText::new(&self.state).size(16.0).strong().color(TEXT));
                let hint = if running {
                    "Something is running. Stop it to change anything."
                } else {
                    "Runs your own copy of GTA VI · Unofficial"
                };
                ui.label(RichText::new(hint).size(11.0).color(MUTED));
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Copy my info").clicked() {
                    self.copy_info(ui.ctx());
                }
                if ui.button("Diagnostic mode").clicked() {
                    self.pending = Some(Pending::diagnostic());
                }
            });
        });

        ui.add_space(12.0);
        let run = cards::for_card(&self.settings, &self.card);
        let options = commands::switch_args(&run);
        card(ui, "This start", "What PLAY passes to scripts/play-d3d12.ps1", |ui| {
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
            if !settings::game_exe_present(&self.settings.game_dir) {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Where is your game? Choose the folder with the game's executable.")
                            .size(11.0)
                            .color(WARN),
                    );
                    if ui.button("Choose game folder").clicked() {
                        if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                            self.settings.game_dir = dir.display().to_string();
                            self.game_check = check_game(&self.settings.game_dir);
                        }
                    }
                });
            }
        });

        ui.add_space(10.0);
        card(ui, "Output", "What the runtime and the scripts say", |ui| {
            egui::Frame::default()
                .fill(FIELD)
                .stroke(egui::Stroke::new(1.0, LINE))
                .corner_radius(10)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(230.0)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if self.log.is_empty() {
                                ui.label(
                                    RichText::new("Nothing yet. Press PLAY.")
                                        .size(11.0)
                                        .color(FAINT),
                                );
                            }
                            for line in &self.log {
                                ui.label(RichText::new(line).monospace().size(11.0).color(TEXT));
                            }
                        });
                });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("Open the logs folder").clicked() {
                    self.open_folder(settings::logs_dir());
                }
                if ui.button("Clear output").clicked() {
                    self.log.clear();
                }
            });
        });
    }

    fn page_settings(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Settings").size(20.0).strong());
        ui.label(
            RichText::new("Changes apply at the next PLAY; hover any option for what it does")
                .size(11.0)
                .color(MUTED),
        );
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
            if ui
                .add(
                    egui::Button::new(RichText::new("Save").strong().color(Color32::WHITE))
                        .fill(VIOLET_DEEP)
                        .corner_radius(18)
                        .min_size(egui::vec2(110.0, 34.0)),
                )
                .clicked()
            {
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
        ui.label(RichText::new("Controls").size(20.0).strong());
        ui.label(
            RichText::new("Your own gamepad and keyboard binds, passed as LEONIDA_KBM_BINDS")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(12.0);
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
        ui.label(RichText::new("Mods").size(20.0).strong());
        ui.label(
            RichText::new("The mods in your mods folder; a switch turns one on or off")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(12.0);
        card(ui, "Installed mods", "mods/*/mod.json", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Refresh").clicked() {
                    self.refresh_mods();
                }
                if ui.button("Open mods folder").clicked() {
                    self.open_folder(settings::mods_dir_of(&self.settings, &self.repo));
                }
            });
            ui.add_space(8.0);
            if self.mods.is_empty() {
                ui.label(RichText::new("No mods with a mod.json in this folder.").size(11.0).color(FAINT));
            }
            let mut toggle: Option<(usize, bool)> = None;
            for (index, row) in self.mods.iter().enumerate() {
                ui.horizontal(|ui| {
                    let mut enabled = row.enabled;
                    if ui.checkbox(&mut enabled, "").changed() {
                        toggle = Some((index, enabled));
                    }
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&row.name).size(13.0).color(TEXT));
                        ui.label(
                            RichText::new(format!("{} · {} swap(s)", row.folder, row.swaps))
                                .size(10.5)
                                .color(MUTED),
                        );
                    });
                });
            }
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
        });
    }

    fn page_saves(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Saves").size(20.0).strong());
        ui.label(
            RichText::new("Back up and restore the runtime's save containers")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(12.0);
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
        ui.label(RichText::new("Tools").size(20.0).strong());
        ui.label(
            RichText::new("Victoria's own scripts, run in the Output panel")
                .size(11.0)
                .color(MUTED),
        );
        ui.add_space(12.0);
        card(ui, "Maintenance", "Long jobs keep running while the window is open", |ui| {
            let items: [(&'static str, &str, &str, bool); 11] = [
                ("update", "Update Victoria", "git pull, then a rebuild if the runtime changed", true),
                ("get_dlss", "Fetch NVIDIA DLSS files", "Downloads about 70 MB from NVIDIA's GitHub, once", true),
                ("get_fidelityfx", "Fetch AMD FidelityFX files", "Downloads about 29 MB from AMD's GitHub, once (FSR 3)", true),
                ("build", "Rebuild the runtime", "d3d12\\scripts\\build-nvidia.ps1 (a few minutes)", true),
                ("precompile_all", "Precompile everything", "Every pipeline the game has made, without starting it (an hour or more the first time)", true),
                ("optiscaler_on", "XeSS frame generation on", "OptiScaler for RTX 20 and 30 cards (fetched from its GitHub release once)", true),
                ("optiscaler_off", "XeSS frame generation off", "Removes OptiScaler from the game's folder", true),
                ("gpu_timeout", "Fix GPU timeouts", "Raises Windows' GPU timeout to 10 s (administrator, then restart)", true),
                ("clear_cache", "Clear shader cache", "Deletes the shaders and pipelines made so far; your saves stay", true),
                ("", "Open the logs folder", "The files -Log and the diagnostic mode write", false),
                ("", "Open the screenshots folder", "The F4 menu's screenshots, else the F9 captures", false),
            ];
            for (name, title, note, confirm) in items {
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new(RichText::new(title).size(12.5))
                                .min_size(egui::vec2(230.0, 30.0)),
                        )
                        .clicked()
                    {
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
                    ui.label(RichText::new(note).size(10.5).color(MUTED));
                });
            }
        });

        ui.add_space(10.0);
        card(ui, "Diagnostics", "For a bug report", |ui| {
            ui.horizontal(|ui| {
                if ui.button("Run in diagnostic mode").clicked() {
                    self.pending = Some(Pending::diagnostic());
                }
                if ui.button("Copy my info").clicked() {
                    self.copy_info(ui.ctx());
                }
            });
            ui.add_space(6.0);
            ui.label(
                RichText::new(
                    "Copy my info copies the Victoria commit, GPU and options for a bug report. Diagnostic mode starts with the log and crash tracing on, then opens the logs folder.",
                )
                .size(10.5)
                .color(FAINT),
            );
        });
    }

    fn page_about(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("About").size(20.0).strong());
        ui.add_space(10.0);
        ui.label(RichText::new(ABOUT).size(12.0).color(TEXT));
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

        // The cards of the previous frame: their glass is painted before this frame's content.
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
        let screen = ctx.viewport_rect();
        self.live.paint(&ctx, screen, &self.glass);

        self.top_bar(root);
        self.bottom_bar(root);

        egui::CentralPanel::default_margins()
            .frame(
                egui::Frame::default()
                    .fill(Color32::TRANSPARENT)
                    .inner_margin(egui::Margin::symmetric(22, 18)),
            )
            .show(root, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        match self.page {
                            Page::Play => self.page_play(ui),
                            Page::Settings => self.page_settings(ui),
                            Page::Controls => self.page_controls(ui),
                            Page::Mods => self.page_mods(ui),
                            Page::Saves => self.page_saves(ui),
                            Page::Tools => self.page_tools(ui),
                            Page::About => self.page_about(ui),
                        }
                    });
            });

        self.show_pending(&ctx);
        ctx.request_repaint_after(Duration::from_millis(33));
    }
}

fn tab(ui: &mut egui::Ui, current: &mut Page, page: Page) {
    let selected = *current == page;
    let text = RichText::new(t(page.label()))
        .size(12.5)
        .strong()
        .color(if selected { TEXT } else { MUTED });
    let response = ui.add(egui::Button::new(text).frame(false));
    if selected {
        let rect = response.rect;
        ui.painter().rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left() + 3.0, rect.bottom() - 1.0),
                egui::pos2(rect.right() - 3.0, rect.bottom() + 1.0),
            ),
            1,
            VIOLET,
        );
    }
    if response.clicked() {
        *current = page;
    }
}

fn card<R>(ui: &mut egui::Ui, title: &str, subtitle: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let response = egui::Frame::default()
        .fill(Color32::TRANSPARENT)
        .stroke(egui::Stroke::NONE)
        .corner_radius(16)
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t(title)).size(15.0).strong().color(TEXT));
            if !subtitle.is_empty() {
                ui.label(RichText::new(t(subtitle)).size(10.5).color(MUTED));
            }
            ui.add_space(10.0);
            add(ui)
        });
    remember_glass(ui, title, response.response.rect, 16.0);
    response.inner
}

/// Keeps this frame's card rectangle for the next frame's glass pass.
fn remember_glass(ui: &egui::Ui, title: &str, rect: egui::Rect, radius: f32) {
    let ctx = ui.ctx();
    let frame = ctx
        .data(|d| d.get_temp::<u64>(egui::Id::unique("glass_frame")).unwrap_or(0));
    let key = ui.scope_id().with(("glass", title));
    let clip = ui.clip_rect();
    ctx.data_mut(|d| {
        let mut cards: Vec<(egui::Id, egui::Rect, f32, egui::Rect, u64)> = d
            .get_temp(egui::Id::unique("glass_cards"))
            .unwrap_or_default();
        cards.retain(|(id, _, _, _, _)| *id != key);
        cards.push((key, rect, radius, clip, frame));
        d.insert_temp(egui::Id::unique("glass_cards"), cards);
    });
}

fn row(ui: &mut egui::Ui, label: &str, hint: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.push_id(label, |ui| {
        egui::Grid::new("row")
            .num_columns(2)
            .spacing([24.0, 8.0])
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_max_width(360.0);
                    ui.label(RichText::new(t(label)).size(12.5).color(TEXT));
                    if !hint.is_empty() {
                        ui.label(RichText::new(t(hint)).size(10.5).color(MUTED));
                    }
                });
                add(ui);
                ui.end_row();
            });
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
