//! From Windows' first call into our library to the engine's own entry point (`docs/PC_SYSTEM.md`, "The start").
//!
//! The game's program starts like any other: Windows maps it and calls its entry point. In the PC version of the file that one is ours
//! ([`crate::system::program`]), so all the parts of the engine that reached for the console are replaced while nothing of it has run, on the thread
//! its own beginning runs on. Then that thread goes on there.
//!
//! The order counts. What aims the engine's instructions elsewhere comes before what copies some of them; the settings before whom they concern;
//! the card before the renderer; and last the system, which fills in what the program asks others for.
use std::path::{Path, PathBuf};

use victoria_native_core::Config;
use windows_sys::Win32::System::Console::{GetStdHandle, STD_ERROR_HANDLE};
use windows_sys::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace;
use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};

use crate::system::{self, Game};
use crate::{benchmark, engine, panels, player, render, rows, scale, scene, session, settings, title};

/// The player's settings for this engine, beside the other one's: that one has its own, and neither writes into the other's.
const SETTINGS: &str = "native-settings.ini";

/// Everything of ours is in place when this comes back: with where the thread goes on, at the engine's own entry point. If the game cannot start, the
/// process ends here and says why.
pub fn begin() -> usize {
    // (Before anybody else is given an address.)
    render::space::keep_low();
    victoria_native_core::logging::init();
    tracing::info!("the game's PC version, build {}", option_env!("VICKI_NATIVE_BUILD_ID").unwrap_or("dev"));
    let why = match std::panic::catch_unwind(set_up) {
        Ok(Ok(Some(entry))) => return entry,
        // (It was started to do something for the game, and that is done.)
        Ok(Ok(None)) => system::gone(0),
        Ok(Err(why)) => why,
        // (What it was stands in the panic's own message.)
        Err(_) => "something of ours failed while starting".into(),
    };
    tracing::error!("the game cannot start: {why}");
    // (Without what was to be compiled before play it starts all the same, and is waiting.)
    if render::only_compiles().is_none() {
        tell(&why);
    }
    system::gone(1)
}

/// Says it in a window if nobody can read the log.
fn tell(why: &str) {
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    // SAFETY: plain calls, with texts that have an end.
    unsafe {
        if GetStdHandle(STD_ERROR_HANDLE).is_null() {
            let (text, name) = (wide(&format!("The game cannot start: {why}.")), wide("Grand Theft Auto VI"));
            MessageBoxW(std::ptr::null_mut(), text.as_ptr(), name.as_ptr(), MB_OK | MB_ICONERROR);
        }
    }
}

/// Where everything is.
struct Folders {
    /// The game's own files.
    game: PathBuf,
    /// Ours beside the program.
    program: PathBuf,
    /// What the player would miss: saves, settings, what else the game keeps.
    data: PathBuf,
    /// The one with the saves of the profile that plays.
    own: PathBuf,
    /// What can be made again.
    cache: Config,
}

impl Folders {
    fn find() -> Result<Folders, String> {
        let config = Config::load().map_err(said)?;
        let program = std::env::current_exe().ok().and_then(|exe| Some(exe.parent()?.to_owned())).ok_or("the program does not know where it is")?;
        // The game's folder is the one named, else that of the program.
        let game = config.game_dir.clone().unwrap_or_else(|| program.clone());
        if !game.join(title::PROGRAM).is_file() {
            return Err(format!("the game's files are not in {} (VICKI_NATIVE_GAME_DIR names their folder)", game.display()));
        }
        let data = config.data_subdir(&format!("{:08X}", title::ID)).map_err(said)?;
        Ok(Folders { game, program, own: data.clone(), data, cache: config })
    }

    /// A folder of the player's, which is there afterwards.
    fn kept(&self, name: &str) -> Result<PathBuf, String> {
        let folder = self.own.join(name);
        std::fs::create_dir_all(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        Ok(folder)
    }

    fn made(&self, name: &str) -> Result<PathBuf, String> {
        self.cache.cache_subdir(name).map_err(said)
    }
}

fn said(why: impl Into<Box<dyn std::error::Error>>) -> String {
    let why = why.into();
    let causes = std::iter::successors(Some(&*why), |e| e.source());
    causes.map(ToString::to_string).collect::<Vec<_>>().join(": ")
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|text| !text.trim().is_empty())
}

/// The game as the system is told of it.
fn game(at: &Folders) -> Result<Game, String> {
    // The engine has its settings for two consoles, and asks which of them it is on: the larger one's are the usual, `VICKI_NATIVE_CONSOLE=series-s` asks for
    // the smaller one's, which cost less.
    let small = variable(CONSOLE).is_some_and(|which| which.trim().eq_ignore_ascii_case("series-s"));
    // Textures are kept as they are once unpacked, up to so many bytes.
    let gigabytes = variable("VICKI_NATIVE_DSTORAGE_CACHE_GB").and_then(|text| text.trim().parse::<u64>().ok()).unwrap_or(20);
    Ok(Game {
        id: title::ID,
        folder: at.game.clone(),
        temporary: at.kept("temp")?,
        unpacked: if gigabytes == 0 { None } else { Some((at.made("dstorage")?, gigabytes.saturating_mul(1 << 30))) },
        saves: at.kept("saves")?,
        storage: at.kept("storage")?,
        storage_bytes: title::STORAGE_BYTES,
        model: if small { "Xbox Series S" } else { "Xbox Series X" },
        copies: at.made("images")?,
        answers: victoria_native_input::imports().into_iter().chain(victoria_native_sound::imports()).collect(),
        messages: |window, message, wparam, lparam| victoria_native_input::window_message(window as isize, message, wparam, lparam),
        stop: victoria_native_input::shut_down,
        says: victoria_native_sound::line,
        stream_budget: variable("VICKI_NATIVE_STREAM_BUDGET_MB").and_then(|text| text.trim().parse::<u64>().ok()).map(|mb| mb << 20),
    })
}

/// `nv-profile --mb <MiB>`: the menu's row for the driver's store of programs starts the program so, as administrator.
fn asks_for_room(mut arguments: impl Iterator<Item = String>) -> Option<u32> {
    let asked = arguments.next()? == "nv-profile" && arguments.next()? == "--mb";
    arguments.next().filter(|_| asked)?.parse().ok().filter(|mib| [1024, 2048].contains(mib))
}

/// Where the game begins; nothing: this process is not for playing.
fn set_up() -> Result<Option<usize>, String> {
    if let Some(mib) = asks_for_room(std::env::args().skip(1)) {
        render::keep_room(mib)?;
        tracing::info!("the driver keeps {mib} MiB for this program's programs from the next start on");
        return Ok(None);
    }
    system::after_the_one_before();
    system::process();
    let own = system::program::own().ok_or("this is not the game's PC program (`victoria-native pc-program` makes it)")?;
    let is = own.hash.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    if is != title::BUILD {
        return Err(format!("the program was made from another build of the game ({is})"));
    }
    if !own.name.is_empty() {
        tracing::info!("this version: {}", own.name);
    }
    let mut at = Folders::find()?;
    tracing::info!("the game's files: {}; the player's: {}; what can be made again: {}", at.game.display(), at.data.display(), at.cache.cache_dir.display());
    let places = render::Places {
        programs: variable("VICKI_NATIVE_RENDER_PACK").map_or_else(|| at.program.join("render.pack"), PathBuf::from),
        pipelines: at.made("pipelines")?,
    };
    if let Some(threads) = render::only_compiles() {
        system::somebody_waits();
        let [set, style] = mandys(&at.data);
        settings::of_the_card(&at.data.join(SETTINGS), &given(&set, &style));
        render::card()?;
        return render::compile_everything(&places, threads).map(|()| None);
    }
    if !system::alone(&at.data)? {
        tracing::warn!("the game runs already, with what is in {}: it is in front now", at.data.display());
        return Ok(None);
    }
    tracing::info!("the PC: {}", panels::pc());
    // (Early: its runner waits a minute and a half for the word that it is loaded.)
    let benchmark = benchmark::load()?;
    at.own = player::begins(&at.data);
    render::begins_again(&places);
    render::streamline::remembers_in(&places.pipelines);
    let image = victoria_native_loader::own_program(own.info, at.game.join(title::PROGRAM)).map_err(said)?;
    let base = image.base();
    // SAFETY: the program of this build, and nothing of it has run.
    unsafe { victoria_native_input::mods_are_in(base) };
    // (What the player set in Mandy is what counts, with its defaults for the rest.)
    let [set, style] = mandys(&at.data);
    // (Whoever starts it without a word has the console the menu's file says, as with the usual engine. All that asks for it reads the variable.)
    if variable(CONSOLE).is_none() && asked().is_small(&style) {
        BY_THE_FILES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(CONSOLE.to_owned());
        // SAFETY: the program's first thread, before there is another that reads the environment.
        unsafe { std::env::set_var(CONSOLE, "series-s") };
    }
    system::comfort::notes_in(&at.data);
    settings::load(at.data.join(SETTINGS), &given(&set, &style), |key| victoria_native_menu::turn_off(&at.data, key));
    if asked().has_pro(&set, &style) {
        PRO.store(true, std::sync::atomic::Ordering::Relaxed);
        tracing::info!("the picture: the PS5 Pro's, for every option left at its default");
        if let Err(why) = victoria_native_menu::pro_runs(&at.data) {
            tracing::warn!("the picture: that it was the PS5 Pro's is not written down: {why}");
        }
    }
    for (name, value) in victoria_native_menu::variables(&style).into_iter().filter(|(name, _)| variable(name).is_none()) {
        tracing::info!("{name}={value}, as the menu's file has it");
        BY_THE_FILES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(name.to_owned());
        // SAFETY: the program's first thread, before there is another that reads the environment.
        unsafe { std::env::set_var(name, value) };
    }
    rows::begins(base, image.info().size_of_image as usize);
    crashes(&at, base);
    let game = game(&at)?;
    session::begins(&game, &at.data);
    let host = victoria_native_input::Host { image: image.clone(), frame: render::frames::now, world_drawn: render::frames::world_drawn, held_out: panels::takes_all, first_look: |_, _| victoria_native_input::Look::Games, ask: panels::asked, tell: panels::brief, controls_ready: || false, hold: |_| {} };
    // SAFETY: the program of this build, by the hash of the file it was made from; nothing of it has run, and this is its first thread.
    unsafe {
        // (First of all: it finds its places by the game's code as it is.)
        trainer(&image, victoria_native_menu::has_trainer(&set));
        // (Kept for the player who hosts or joins a session; nothing of the game's code is changed before that.)
        panels::session::provide(&image, &is, &sections(&image), &at.data);
        engine::threads::recording_threads(base);
        // (Before this process has a device: see there.)
        render::before_the_card(&places);
        render::card()?;
        scale::install(base)?;
        let hooks = victoria_native_game::hooks::hooks(title::BUILD).ok_or("the engine: there is no table for this build")?;
        render::upscaler::install(base, hooks, settings::upscaler_kept())?;
        render::reflex::install(base, hooks);
        victoria_native_sound::install(base, victoria_native_sound::Host::from_env())?;
        victoria_native_usual::ahead(base);
        engine::install(base)?;
        render::watch_scene_bars(base);
        settings::install(base)?;
        render::install(base, &places)?;
        panels::install(&at.data);
        // (Only with `VICKI_NATIVE_SCENE`: a test's.)
        scene::install(base, image.info(), &game.temporary);
        system::install(title::BUILD, base, game)?;
        victoria_native_input::install(base, host)?;
        // (Last: each looks first at whether the game's code is still as it was, and is left out where not.)
        let weather = if engine::own_weather() { victoria_native_usual::Weather::Theirs } else { victoria_native_usual::Weather::Ours };
        rows::begun();
        victoria_native_usual::install(base, victoria_native_usual::Host { end: system::end, updates: render::reflex::sees_updates(), weather, rays: render::light::rays(), without_rays: settings::without_rays, screen_peak: render::hdr::peak, peak_is_chosen: settings::peak_is_chosen });
    }
    let libraries = system::libraries();
    let programs: Vec<_> = std::iter::once((title::PROGRAM, &image)).chain(libraries.iter().map(|(name, library)| (&**name, library))).collect();
    // (Only with `VICKI_NATIVE_CENSUS`.)
    system::census::install(&programs)?;
    // SAFETY: as above; all of ours is in place.
    unsafe { victoria_native_usual::mods::begin(base, image.info().size_of_image, image.info().entry_rva) };
    if let Some(benchmark) = &benchmark {
        // SAFETY: as above.
        unsafe { benchmark.title_mapped(base, image.info().size_of_image as usize, &at.game.join(title::PROGRAM)) }?;
    }
    system::file_reads::look();
    tracing::info!("everything is in place; the game begins");
    victoria_native_core::logging::write_behind();
    // (Only with `VICKI_NATIVE_STACKS`.)
    victoria_native_loader::dump_stacks_on_schedule();
    // SAFETY: all that the program and its libraries ask for is filled in.
    unsafe { image.enter(libraries, || {}) }.map(Some).map_err(said)
}

/// The variables this start has set itself, by what the player's files say.
static BY_THE_FILES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn said_by_the_files() -> Vec<String> {
    BY_THE_FILES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

/// What stands in Mandy's two files of settings: the options, and those of the start with the menu's own.
fn mandys(data: &Path) -> [String; 2] {
    ["settings.ini", "menu_style.ini"].map(|name| victoria_native_core::text::read(&data.join(name)).unwrap_or_default())
}

/// The same in this engine's words.
fn given(set: &str, style: &str) -> Vec<(&'static str, &'static str)> {
    victoria_native_menu::given(set, style, system::window::first_screen().map(|[w, h]| (w, h)), asked())
}

/// The console, as whoever starts this says it (the launcher does at every start): `series-s`, or anything else for the larger one.
const CONSOLE: &str = "VICKI_NATIVE_CONSOLE";

/// What counts more than the player's files: the console, the picture, and options by the usual engine's names for them.
fn asked() -> victoria_native_menu::Asked {
    victoria_native_menu::Asked::by(variable)
}

/// This start has the PS5 Pro's picture.
static PRO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether this start has the PS5 Pro's picture.
pub(crate) fn pro_start() -> bool {
    PRO.load(std::sync::atomic::Ordering::Relaxed)
}

/// What the game runs as, for the log's lines: the console, and the picture over it.
pub(crate) fn runs_as() -> &'static str {
    if pro_start() { "Xbox Series X with the PS5 Pro's picture" } else { system::model() }
}

/// The same for the panel over the game, in the words of the menu's console row.
pub(crate) fn shown_as() -> &'static str {
    named(PRO.load(std::sync::atomic::Ordering::Relaxed), system::model())
}

fn named(pro: bool, model: &'static str) -> &'static str {
    if pro { "PS5 Pro" } else { model.trim_start_matches("Xbox ") }
}

/// The trainer's actions, where the player has it `on` (`trainer` in `settings.ini`): the game's own code is changed for nobody else.
///
/// # Safety
/// The program of this build, of which nothing has run.
unsafe fn trainer(image: &victoria_native_loader::LoadedImage, on: bool) {
    victoria_native_menu::trainer::set_trainer(on);
    // SAFETY: the caller's promise.
    unsafe { victoria_native_online::install(image.base(), image.info().size_of_image, &sections(image)) };
}

/// The parts of the game's program, for who looks for a place in it by the shape of its code.
fn sections(image: &victoria_native_loader::LoadedImage) -> Vec<victoria_native_online::Section> {
    let of = |s: &victoria_native_pe::SectionInfo| victoria_native_online::Section { name: s.name.clone(), rva: s.rva, size: s.virtual_size, characteristics: s.characteristics };
    image.info().sections.iter().map(of).collect()
}

/// What a crash leaves behind for whoever looks for its cause.
fn crashes(at: &Folders, base: usize) {
    victoria_native_loader::report_crashes();
    victoria_native_loader::log_crashes_to(at.data.join("native-crashes.log"));
    victoria_native_usual::keep_last_steps(at.data.join("last-steps.txt"));
    if variable("VICKI_NATIVE_PARACHUTE_GUARD").is_some_and(|on| on.trim() == "1") {
        // (A mission in which the engine reads past the end of what a parachute has.)
        let on = victoria_native_loader::enable_parachute_guard(title::BUILD, base);
        tracing::info!("the parachute mission's guard is {}", if on { "on" } else { "not for this program" });
    }
    // (A mission's script that calls on something already gone.)
    let on = victoria_native_loader::answer_gone_objects(base);
    tracing::info!("a script's call on an object that is gone is {}", if on { "answered (VICKI_NATIVE_SCRIPT_NULL=0: not)" } else { "left to crash" });
    // (A mission's script that lets go of what it never had, a search that finds no model, a number no table has.)
    let on = victoria_native_loader::guard_scripts(base);
    tracing::info!("a script's clean-up and a search without their data are {}", if on { "answered (VICKI_NATIVE_SCRIPT_NULL=0: not)" } else { "left to crash" });
    // (A frame so long that its jobs find the ones before still at work.)
    if !victoria_native_loader::wait_for_contexts(base) {
        tracing::warn!("jobs that find no context free are left to crash: another program");
    }
    // (A thread that asks for a frame's memory before another has set its pools up: a few starts in a hundred.)
    if !victoria_native_loader::wait_for_pools(base) {
        tracing::warn!("a frame pool asked before it is set up is left to crash: another program");
    }
    // An end the C library brings about (a library's own check that failed, an exception nobody took) passes every handler of crashes by.
    extern "C" fn aborted(_: i32) {
        let mut callers = [std::ptr::null_mut(); 40];
        // SAFETY: room for so many callers.
        let n = unsafe { RtlCaptureStackBackTrace(0, callers.len() as u32, callers.as_mut_ptr(), std::ptr::null_mut()) };
        let callers: Vec<_> = callers[..usize::from(n)].iter().map(|&at| victoria_native_loader::locate(at as usize)).collect();
        victoria_native_loader::log_crash(&format!("the process ends itself (exit code 3), called for by: {}", callers.join(" < ")));
    }
    unsafe extern "C" {
        fn signal(which: i32, handler: extern "C" fn(i32)) -> usize;
    }
    const ABORT: i32 = 22;
    // SAFETY: the C library's own function, with a handler as it wants it.
    unsafe { signal(ABORT, aborted) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_panel_names_the_console_as_the_menus_row_does() {
        let shown = [(false, "Xbox Series S"), (false, "Xbox Series X"), (true, "Xbox Series X")].map(|(pro, model)| named(pro, model));
        assert_eq!(shown, ["Series S", "Series X", "PS5 Pro"]);
    }

    #[test]
    fn an_error_is_said_with_its_causes() {
        let inner = std::io::Error::other("the disk is full");
        #[derive(Debug)]
        struct Outer(std::io::Error);
        impl std::fmt::Display for Outer {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("making the folder")
            }
        }
        impl std::error::Error for Outer {
            fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
                Some(&self.0)
            }
        }
        assert_eq!(said(Outer(inner)), "making the folder: the disk is full");
        assert_eq!(said("plain"), "plain");
    }
}
