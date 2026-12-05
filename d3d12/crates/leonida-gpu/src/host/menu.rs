//! LOCAL (11/26), redrawn 12/04 after Darner's F1 menu (GPL-3.0): the F1 settings menu. F1
//! shows and hides it while our window has the focus. Up/Down pick a row, Left/Right change it
//! (held, they repeat), Page Up/Page Down turn the page, Enter runs the line picked (save, save
//! and restart, reset, close), Esc closes. The mouse works it too: the row under it is picked,
//! a left click changes it (left of its value steps back, on or right of it steps on) or runs
//! it, a click on a tab turns to that page, a right click closes. While it is shown the title
//! sees no keyboard and lets go of the mouse (`crate::SETTINGS_MENU_OPEN`, read by the input
//! module); a pad still works.
//!
//! Most settings are read once at start, so a change is saved to the file `LEONIDA_MENU_FILE`
//! names (play-nvidia.ps1 sets it to leonida-settings.txt and applies it at every start) and
//! takes effect at the next start; "SAVE AND RESTART" starts the script again
//! (`LEONIDA_MENU_PLAY`, with `LEONIDA_MENU_ARGS`) and ends this run. Lines marked LIVE change at
//! once. `LEONIDA_MENU_...` rows are the script's own choices, which it turns into the runtime's
//! switches (RAY TRACING: `LEONIDA_BVH_BUILDER` / `LEONIDA_HW_RT`, as Darner's play does).
//!
//! Drawn with Windows' own anti-aliased text (`super::font`) in the launcher's colours, scaled by
//! the picture's height, copied onto the swap chain's buffer in the middle of the picture. While
//! it is closed the frame-rate line is drawn the same way, in a small box in the top left corner.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetCursorPos};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_DOWN, VK_ESCAPE, VK_F1, VK_LBUTTON, VK_LEFT, VK_NEXT, VK_PRIOR, VK_RBUTTON, VK_RETURN, VK_RIGHT, VK_UP,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::font::{Canvas, Face, Rgb, border, bpp, layout_scale, s, shadow, text_px, theme, ui_scale};
use super::{Host, HostList, transition};

/// The longest line of text in the box, in characters: a row's description, a note.
#[cfg(test)]
const COLUMNS: usize = 60;
/// The rows of the list shown at once: a longer list scrolls, the row picked in its middle.
const ROWS: usize = 16;
const TITLE: &str = "VICTORIA SETTINGS";
const HINT: &str = "F1, ESC OR RIGHT CLICK CLOSES";
const HELP: &str = "ARROWS PICK AND CHANGE   PG UP/DN: PAGE   ENTER OR CLICK";
const UPLOADS: usize = 4;

/// The page shown ([`PAGES`]). Only the menu reads it: it is never saved.
const PAGE: &str = "LEONIDA_MENU_PAGE";
/// Ray tracing in one row: off, the title's own (its structure builder, `LEONIDA_BVH_BUILDER`),
/// or the card's ray tracing cores (`LEONIDA_HW_RT`). play-nvidia.ps1 sets the switches from it.
const RT: &str = "LEONIDA_MENU_RT";
/// The pages: their value, their name on the PAGE row, and on their tab.
const PAGES: [(&str, &str, &str); 6] = [
    ("picture", "PICTURE", "PICTURE"),
    ("framegen", "FRAME GENERATION", "FRAME GEN"),
    ("rays", "RAY TRACING AND LIGHT", "RAYS & LIGHT"),
    ("display", "DISPLAY", "DISPLAY"),
    ("stats", "STATS PANEL", "STATS"),
    ("advanced", "ADVANCED (FOR TESTS)", "ADVANCED"),
];
const PAGE_VALUES: &[(&str, &str)] = &[
    (PAGES[0].0, PAGES[0].1),
    (PAGES[1].0, PAGES[1].1),
    (PAGES[2].0, PAGES[2].1),
    (PAGES[3].0, PAGES[3].1),
    (PAGES[4].0, PAGES[4].1),
    (PAGES[5].0, PAGES[5].1),
];

/// Whether the frame-rate line and the stats panel stand in the top right corner
/// (`LEONIDA_HUD_SIDE=right`, F1's FPS AND STATS POSITION), else the top left. Read at each use:
/// the menu changes it while the game runs.
pub(super) fn hud_right() -> bool {
    std::env::var("LEONIDA_HUD_SIDE").is_ok_and(|v| v.trim().eq_ignore_ascii_case("right"))
}

/// A setting: the variable, its name in the menu, the values it takes (`""`: not set, the
/// build's own default), whether a change applies at once, its page (`""`: every page), and
/// what it does in three lines under the list.
struct Item {
    var: &'static str,
    label: &'static str,
    values: &'static [(&'static str, &'static str)],
    live: bool,
    page: &'static str,
    about: [&'static str; 3],
}

const OFF_ON: &[(&str, &str)] = &[("0", "OFF"), ("1", "ON")];
const SHOWN_HIDDEN: &[(&str, &str)] = &[("", "SHOWN"), ("0", "HIDDEN")];
const UNSET_ON: &[(&str, &str)] = &[("", "OFF"), ("1", "ON")];
const TEST: &str = "A TEST SWITCH.";

#[rustfmt::skip]
const ITEMS: &[Item] = &[
    Item { var: PAGE, label: "PAGE", values: PAGE_VALUES, live: false, page: "", about: [
        "WHICH SETTINGS ARE SHOWN. LEFT AND RIGHT, PAGE UP AND",
        "PAGE DOWN, OR A CLICK ON A TAB TURN THE PAGE.", ""] },

    // PICTURE
    Item { var: "LEONIDA_MENU_CONSOLE", label: "CONSOLE", values: &[("series-s", "SERIES S (FASTER)"), ("series-x", "SERIES X")], live: false, page: "picture", about: [
        "THE CONSOLE THE GAME THINKS IT RUNS ON. SERIES S IS",
        "LIGHTER: 720 LINES, UPSCALED. SERIES X: 1080 TO 1440",
        "LINES, THE BETTER PICTURE, MORE WORK FOR THE CARD."] },
    // Series S: the game's own is FSR, slow here. Series X: its own temporal upscaler; with DLSS (or the stretch) the
    // launcher makes the title upscale through FidelityFX there (LEONIDA_FSR_UPSCALER), where DLSS takes over.
    Item { var: "LEONIDA_UPSCALE", label: "UPSCALER", values: &[("dlss", "DLSS"), ("stretch", "STRETCH"), ("", "GAME OWN (S: FSR SLOW)")], live: false, page: "picture", about: [
        "DLSS: NVIDIA'S UPSCALER (RTX CARDS). STRETCH: A PLAIN",
        "SCALE TO THE WINDOW. GAME OWN: THE GAME'S UPSCALER",
        "(ON SERIES S THAT IS FSR, SLOW ON THESE CARDS)."] },
    // DLSS's mode is its render height: of the output's lines 2/3 (quality), 0.6 (balanced), 1/2 (performance), 1/3
    // (ultra performance). Unset: Series S renders its own 2/3; the launcher gives Series X 2/3 with DLSS.
    // 1 is what -Resolution makes at the output's own height (1440 on Series X). On Series S it ended the title at
    // its own breakpoint on the loading screen (2026-12-01, RTX 3060), hence the note.
    Item { var: "LEONIDA_RENDER_SCALE", label: "RENDER SCALE (DLSS MODE)", values: &[("", "GAME"), ("0.6667", "0.667 QUALITY"), ("0.6", "0.6 BALANCED"), ("0.5", "0.5 PERFORMANCE"), ("0.3333", "0.333 ULTRA PERF."), ("0.75", "0.75"), ("1", "1 NATIVE (SERIES X)")], live: false, page: "picture", about: [
        "THE SIZE THE GAME RENDERS AT, OF THE PICTURE'S HEIGHT.",
        "LOWER IS FASTER AND SOFTER. NATIVE (1) ONLY ON SERIES X:",
        "ON SERIES S IT STOPS THE GAME ON THE LOADING SCREEN."] },
    // The lowest scale of the title's own dynamic resolution (-Lowest; the loader's hooks.rs): it picks the scale
    // above it by itself. The render scale above wins over it when both are set.
    Item { var: "LEONIDA_RENDER_SCALE_MIN", label: "LOWEST SCALE (DYNAMIC RES)", values: &[("", "GAME"), ("0.75", "0.75 (1080 OF 1440)"), ("0.6667", "0.667"), ("0.5", "0.5")], live: false, page: "picture", about: [
        "THE LOWEST SCALE THE GAME'S DYNAMIC RESOLUTION MAY",
        "PICK: IT GOES HIGHER BY ITSELF WHILE FRAMES ARE QUICK.",
        "THE RENDER SCALE ABOVE WINS WHEN BOTH ARE SET."] },
    Item { var: "LEONIDA_DLSS_PRESET", label: "DLSS MODEL", values: &[("", "DEFAULT (K)"), ("K", "K TRANSFORMER"), ("J", "J TRANSFORMER"), ("M", "M TRANSFORMER"), ("L", "L TRANSFORMER")], live: false, page: "picture", about: [
        "THE MODEL DLSS UPSCALES WITH. K IS THE DEFAULT; J, M",
        "AND L LOOK A LITTLE DIFFERENT. ONLY WITH DLSS.", ""] },
    Item { var: "LEONIDA_DLSS_SHARPNESS", label: "DLSS SHARPNESS", values: &[("0", "0"), ("0.25", "0.25"), ("0.5", "0.5"), ("0.75", "0.75"), ("1", "1")], live: true, page: "picture", about: [
        "HOW MUCH DLSS SHARPENS ITS PICTURE. 0: NOT AT ALL.",
        "CHANGES AT ONCE.", ""] },
    Item { var: "LEONIDA_OWN_UPSCALER", label: "OWN UPSCALER", values: UNSET_ON, live: false, page: "picture", about: [
        "THE GAME'S OWN UPSCALER, WHATEVER THE UPSCALER ROW",
        "SAYS (THE OLDER PATH, WITHOUT DLSS).", ""] },
    // The game patches after VI-Patch that have a switch (docs/vi_patch.md); the loader reads them when it maps the title.
    Item { var: "LEONIDA_VIPATCH_NO_VIGNETTE", label: "NO VIGNETTE (VI-PATCH)", values: UNSET_ON, live: false, page: "picture", about: [
        "TAKES AWAY THE DARK EDGES THE GAME DRAWS ROUND THE",
        "PICTURE (A VI-PATCH FIX).", ""] },
    Item { var: "LEONIDA_ADAPTER", label: "GRAPHICS CARD", values: &[("", "WINDOWS DEFAULT"), ("#0", "CARD 0"), ("#1", "CARD 1"), ("#2", "CARD 2")], live: false, page: "picture", about: [
        "ON A PC WITH MORE THAN ONE CARD, THE ONE THE GAME RUNS",
        "ON. WINDOWS DEFAULT IS USUALLY THE FASTEST ONE.", ""] },

    // FRAME GENERATION
    // On Series X the launcher turns DLSS on with it: the generator's depth and motion vectors come from that upscale.
    Item { var: "LEONIDA_FRAME_GEN", label: "DLSS FRAME GENERATION", values: &[("", "OFF"), ("2", "2X"), ("3", "3X"), ("4", "4X"), ("5", "5X"), ("6", "6X (MOST)")], live: false, page: "framegen", about: [
        "MORE FRAMES SHOWN FOR EACH ONE RENDERED. NEEDS AN RTX 40",
        "OR LATER, OR OPTISCALER'S XEFG. RUNS WITH RAY TRACING",
        "TOO, EXCEPT ON SERIES X WITH UNDER 20 GB OF VIDEO MEMORY."] },
    // Leonida: AMD's FSR 3 frame generation (crate::fsr), 2X, for cards without DLSS frame generation (RTX 20 and 30).
    // Turned on, it applies at the next start (the swap chain is FidelityFX's); off and on again while it runs.
    Item { var: "LEONIDA_FSR_FRAMEGEN", label: "FSR 3 FRAME GEN 2X", values: UNSET_ON, live: false, page: "framegen", about: [
        "AMD'S FRAME GENERATION, 2X, FOR RTX 20 AND 30 CARDS.",
        "NEVER WITH DLSS FRAME GENERATION: TURNING ONE ON LEAVES",
        "THE OTHER OFF."] },
    Item { var: "LEONIDA_MENU_SMOOTH_MOTION", label: "SMOOTH MOTION", values: &[("1", "ON"), ("0", "OFF")], live: false, page: "framegen", about: [
        "NVIDIA'S DRIVER FRAME GENERATION (RTX 40 AND LATER).",
        "LEFT OFF WHILE DLSS OR FSR 3 FRAME GENERATION RUNS.", ""] },
    // The title's own pace is 60 with the loader's frame-rate patch (`leonida-loader`'s `vipatch.rs`), which is always on.
    Item { var: "LEONIDA_FPS_CAP", label: "FRAME RATE CAP", values: &[("", "GAME (60)"), ("30", "30"), ("60", "60"), ("120", "120"), ("0", "NONE")], live: true, page: "framegen", about: [
        "THE MOST FRAMES A SECOND THE GAME RENDERS. GAME: ITS",
        "OWN 60. NONE: AS MANY AS IT CAN. CHANGES AT ONCE.", ""] },

    // RAY TRACING AND LIGHT
    // Off by default. SOFTWARE runs on the card's ray tracing cores where it has them (Darner's play: about 16 against
    // 28 fps on an RTX 5080); LEONIDA_RT_HARDWARE=0 keeps it in shaders. HARDWARE: the cores always (crate::hwrt).
    Item { var: "LEONIDA_MENU_RT", label: "RAY TRACING", values: &[("off", "OFF"), ("software", "SOFTWARE"), ("hardware", "HARDWARE")], live: false, page: "rays", about: [
        "THE GAME'S OWN LIGHT, SHADOWS AND REFLECTIONS. SOFTWARE:",
        "ON THE RAY TRACING CORES WHERE THE CARD HAS THEM, ELSE",
        "IN SHADERS. HARDWARE: THE CORES. OFF: STAND-IN LIGHT."] },
    Item { var: "LEONIDA_AMBIENT", label: "AMBIENT STAND-IN", values: OFF_ON, live: false, page: "rays", about: [
        "A LIGHT ESTIMATE IN PLACE OF THE RAY TRACED LIGHT WHILE",
        "RAY TRACING IS OFF. WITH RAY TRACING ON IT IS LEFT OFF.", ""] },
    Item { var: "LEONIDA_AMBIENT_AIR", label: "FOG CAP", values: &[("1.5", "1.5"), ("1", "1"), ("2", "2"), ("", "NONE")], live: false, page: "rays", about: [
        "THE MOST FOG THE STAND-IN LIGHT ADDS. LOWER IS CLEARER;",
        "NONE LEAVES IT AS THE ESTIMATE MAKES IT.", ""] },

    // DISPLAY
    // The window's shape, and the game's 16:9 picture in a window of another shape (`crate::aspect`).
    Item { var: "LEONIDA_ASPECT", label: "WINDOW SHAPE", values: &[("", "16:9 (GAME)"), ("21:9", "21:9"), ("32:9", "32:9"), ("auto", "AS THE SCREEN")], live: false, page: "display", about: [
        "THE WINDOW'S SHAPE. THE GAME STILL DRAWS 16:9 INSIDE IT;",
        "THE ROW BELOW SAYS HOW IT FILLS ANOTHER SHAPE.", ""] },
    Item { var: "LEONIDA_PRESENT_SCALE", label: "PICTURE IN ANOTHER SHAPE", values: &[("", "BY WINDOW SHAPE"), ("fit", "BARS"), ("stretch", "STRETCH")], live: true, page: "display", about: [
        "HOW THE 16:9 PICTURE FILLS A WINDOW OF ANOTHER SHAPE:",
        "BLACK BARS BESIDE IT, OR STRETCHED. CHANGES AT ONCE.", ""] },
    // Leonida: the title's window borderless over its monitor from the start (leonida-hle's lifecycle.rs); Alt+Enter
    // switches while it runs either way.
    Item { var: "LEONIDA_FULLSCREEN", label: "FULLSCREEN (NO BORDER)", values: UNSET_ON, live: false, page: "display", about: [
        "THE GAME'S WINDOW BORDERLESS OVER ITS MONITOR FROM THE",
        "START. ALT+ENTER SWITCHES WHILE IT RUNS EITHER WAY.", ""] },
    Item { var: "LEONIDA_FPS_LINE", label: "FPS AT THE TOP", values: &[("1", "ON"), ("0", "OFF")], live: true, page: "display", about: [
        "THE FRAME RATE IN THE TOP LEFT CORNER, WITH THE FRAMES",
        "SHOWN WHILE FRAME GENERATION RUNS. CHANGES AT ONCE.", ""] },

    // STATS PANEL (super::panel, diagnostics builds): shown, where, and which of its parts.
    Item { var: "LEONIDA_PANEL", label: "STATS PANEL (F3)", values: UNSET_ON, live: true, page: "stats", about: [
        "THE STATS PANEL (ALSO F3): FRAME TIMES, GPU, MEMORY, CPU",
        "AND GRAPHS OF THE LAST MINUTE. THE ROWS BELOW PICK ITS",
        "PARTS. IN DIAGNOSTICS BUILDS (VICTORIA'S ARE)."] },
    Item { var: "LEONIDA_HUD_SIDE", label: "FPS AND STATS POSITION", values: &[("", "TOP LEFT"), ("right", "TOP RIGHT")], live: true, page: "stats", about: [
        "WHERE THE FRAME RATE LINE AND THE STATS PANEL STAND.",
        "CHANGES AT ONCE.", ""] },
    Item { var: "LEONIDA_PANEL_FPS", label: "FPS AND FRAME TIME", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "FRAMES A SECOND, THOSE SHOWN WITH FRAME GENERATION, HOW",
        "LONG A FRAME TAKES, AND THE LONGEST FRAME LATELY.", ""] },
    Item { var: "LEONIDA_PANEL_GPU", label: "GPU TIME AND DRAWS", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "HOW LONG THE CARD WORKS AND WAITS A FRAME, THE DRAWS,",
        "AND THOSE DROPPED (RED WHEN ANY ARE).", ""] },
    Item { var: "LEONIDA_PANEL_SUBMIT", label: "SUBMIT AND COPIES", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "OUR OWN WORK A FRAME: SUBMITTING, RECORDING, COPIES",
        "BACK, WAITS FOR SHADERS, AND THE MEGABYTES SENT.", ""] },
    Item { var: "LEONIDA_PANEL_MEMORY", label: "GAME RAM AND VRAM", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "THE GAME'S MEMORY, AND THE CARD'S AGAINST ITS BUDGET",
        "(RED PAST 85%), WITH WHAT IS SHARED WITH THE CARD.", ""] },
    Item { var: "LEONIDA_PANEL_CPU", label: "CPU USE AND FREE RAM", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "THE GAME'S AND THE PC'S CPU USE, THE PC'S FREE MEMORY,",
        "AND WHETHER SHADERS ARE STILL BEING MADE.", ""] },
    Item { var: "LEONIDA_PANEL_STALLS", label: "FRAME TIME SPREAD", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "FRAME TIMES BY PERCENTILE AND THE FRAMES OVER 100 MS AND",
        "1 S, FROM THE LAST FIVE SECONDS. THE STUTTER SHOWS HERE.", ""] },
    Item { var: "LEONIDA_PANEL_GRAPHS", label: "GRAPHS", values: SHOWN_HIDDEN, live: true, page: "stats", about: [
        "THE LAST MINUTE AS GRAPHS: FPS OF 60, THE GAME'S CPU USE,",
        "ITS RAM OF THE PC'S, AND VRAM OF THE BUDGET.", ""] },
    Item { var: "LEONIDA_PANEL_COST", label: "WHAT THE PANEL COSTS", values: UNSET_ON, live: true, page: "stats", about: [
        "THE PANEL'S OWN TIME A FRAME, IN MICROSECONDS.", "", ""] },

    // ADVANCED
    Item { var: "LEONIDA_RELAY", label: "RELAY (SPEED, TRIANGLES)", values: &[("2", "2"), ("1", "1"), ("0", "0 OFF")], live: false, page: "advanced", about: [
        "HOW MUCH OF THE VERTEX WORK IS RELAYED. 2 IS THE",
        "FASTEST; 1 KEEPS BODIES STEADIER; 0 TURNS IT OFF.", ""] },
    Item { var: "LEONIDA_RELAY_COPY", label: "RELAY COPY QUEUE", values: OFF_ON, live: false, page: "advanced", about: [
        "THE RELAY'S COPIES ON A COPY QUEUE OF THEIR OWN.", TEST, ""] },
    Item { var: "LEONIDA_FETCH_CHECK", label: "FETCH CHECK", values: OFF_ON, live: false, page: "advanced", about: [
        "VERTEX FETCHES CHECKED AGAINST THEIR BUFFERS (FOR",
        "STRETCHED TRIANGLES).", TEST] },
    Item { var: "LEONIDA_WIDE_BACK", label: "WIDE COPY BACK", values: OFF_ON, live: false, page: "advanced", about: [
        "THE CARD'S WRITES COPIED BACK TO THE GAME IN WIDE BLOCKS.", TEST, ""] },
    Item { var: "LEONIDA_CARD_STEPS", label: "CARD STEPS", values: &[("2", "2"), ("1", "1"), ("0", "0 OFF")], live: false, page: "advanced", about: [
        "WORK DONE ON THE CARD IN PLACE OF THE CPU. 2 IS THE",
        "MOST; 0 OFF (STEADIER, SLOWER).", ""] },
    Item { var: "LEONIDA_TEXTURE_NO_WAIT", label: "TEXTURE NO WAIT", values: OFF_ON, live: false, page: "advanced", about: [
        "TEXTURES STILL ON THEIR WAY ARE DRAWN WITHOUT WAITING:",
        "FEWER STUTTERS, NOW AND THEN A BLURRY MOMENT.", ""] },
    Item { var: "LEONIDA_HEAP_RECHECK_EVERY", label: "TEXTURE RECHECK (OIL TEST)", values: &[("", "OFF"), ("60", "EVERY 60 FRAMES"), ("15", "EVERY 15 FRAMES")], live: false, page: "advanced", about: [
        "TEXTURES THAT MAY HAVE CHANGED CHECKED AGAIN EVERY N",
        "FRAMES (A TEST FOR OIL-SLICK TEXTURES). COSTS CPU TIME.", ""] },
    Item { var: "LEONIDA_NULL_SAMPLER_LINEAR", label: "LINEAR STAND-IN SAMPLER", values: UNSET_ON, live: false, page: "advanced", about: [
        "EMPTY TEXTURE SLOTS SAMPLED WITH A SMOOTH FILTER.", TEST, ""] },
    Item { var: "LEONIDA_NAN_SCRUB", label: "NAN SCRUB (SHADERS REBUILD)", values: OFF_ON, live: false, page: "advanced", about: [
        "BROKEN NUMBERS IN SHADERS REPLACED (BLACK OR WHITE",
        "SPECKS). THE SHADERS ARE TRANSLATED AGAIN NEXT START.", ""] },
    Item { var: "LEONIDA_THIN", label: "THIN", values: OFF_ON, live: false, page: "advanced", about: [
        "THE GAME'S COMMAND LISTS RECORDED ON OUR OWN THREADS.", TEST, ""] },
    Item { var: "LEONIDA_JOIN_PARTS", label: "JOIN PARTS", values: &[("8", "8"), ("4", "4"), ("16", "16"), ("1", "1")], live: false, page: "advanced", about: [
        "HOW MANY SMALL SUBMISSIONS ARE JOINED INTO ONE: FEWER,",
        "LARGER SUBMISSIONS COST LESS CPU.", ""] },
    Item { var: "LEONIDA_JOIN_COPIES", label: "JOIN COPIES", values: OFF_ON, live: false, page: "advanced", about: [
        "COPIES JOINED WITH THE SUBMISSIONS AROUND THEM.", TEST, ""] },
    Item { var: "LEONIDA_UPLOAD_AHEAD", label: "UPLOAD AHEAD", values: OFF_ON, live: false, page: "advanced", about: [
        "THE NEXT FRAME'S DATA UPLOADED WHILE THIS ONE DRAWS.", TEST, ""] },
    Item { var: "LEONIDA_INDIRECT_WINDOW", label: "INDIRECT WINDOW", values: OFF_ON, live: false, page: "advanced", about: [
        "INDIRECT DRAWS READ THEIR ARGUMENTS THROUGH A WINDOW,",
        "NOT A COPY.", TEST] },
    Item { var: "LEONIDA_INDIRECT_BATCH", label: "INDIRECT BATCH", values: &[("2", "2"), ("1", "1"), ("0", "0 OFF")], live: false, page: "advanced", about: [
        "INDIRECT DRAWS BATCHED TOGETHER. 2 IS THE MOST; 0 OFF.", "", ""] },
    Item { var: "LEONIDA_CARD_REHASH_RUNS", label: "CARD REHASH RUNS", values: OFF_ON, live: false, page: "advanced", about: [
        "CHANGED RUNS HASHED AGAIN ON THE CARD.", TEST, ""] },
    Item { var: "LEONIDA_MAP_THREADS", label: "MAP THREADS", values: OFF_ON, live: false, page: "advanced", about: [
        "MEMORY MAPPING ON THREADS OF ITS OWN.", TEST, ""] },
    Item { var: "LEONIDA_TITLE_PRIORITIES", label: "TITLE THREAD PRIORITIES", values: OFF_ON, live: false, page: "advanced", about: [
        "THE GAME'S THREADS KEEP THE PRIORITIES IT ASKS FOR.",
        "OFF: ALL OF THEM AT NORMAL.", ""] },
    Item { var: "LEONIDA_TITLE_PRIORITY_MAX", label: "TITLE PRIORITY TOP", values: &[("", "2 AS ASKED"), ("0", "0 NORMAL"), ("1", "1 ABOVE"), ("2", "2 HIGHEST")], live: false, page: "advanced", about: [
        "THE HIGHEST PRIORITY A GAME THREAD MAY HAVE (TIME",
        "CRITICAL ONES ASIDE). LOWER LEAVES ROOM FOR OUR OWN.", ""] },
    Item { var: "LEONIDA_CARD_AWAKE", label: "KEEP CARD AWAKE", values: OFF_ON, live: false, page: "advanced", about: [
        "THE GRAPHICS CARD KEPT AT FULL CLOCKS BY A SMALL LOOP OF",
        "ITS OWN, SO IT DOES NOT SLOW DOWN BETWEEN FRAMES.", ""] },
    Item { var: "LEONIDA_SHOW_AFTER", label: "SHOW AFTER", values: OFF_ON, live: false, page: "advanced", about: [
        "A FRAME SHOWN ONLY AFTER THE CARD HAS FINISHED IT.", TEST, ""] },
    Item { var: "LEONIDA_PIPELINE_WAIT_MS", label: "SHADER WAIT MS", values: &[("10000", "10000"), ("30000", "30000"), ("1000", "1000"), ("0", "0 SKIP")], live: false, page: "advanced", about: [
        "HOW LONG A FRAME WAITS FOR A SHADER STILL BEING MADE.",
        "0: NEVER (SOME THINGS ARE MISSING FOR A MOMENT).", ""] },
    Item { var: "LEONIDA_DYNAMIC_SLOTS", label: "DESCRIPTOR SLOTS", values: &[("524288", "524288"), ("262144", "262144"), ("1000000", "1000000")], live: false, page: "advanced", about: [
        "HOW MANY DESCRIPTOR SLOTS THE CARD KEEPS. MORE USES",
        "MORE VIDEO MEMORY.", ""] },
    Item { var: "LEONIDA_CARD_BUFFERS_MB", label: "CARD BUFFERS MB", values: &[("1536", "1536"), ("1024", "1024"), ("2048", "2048"), ("3072", "3072"), ("4096", "4096 16GB+"), ("6144", "6144 24GB+"), ("8192", "8192 32GB+"), ("512", "512"), ("0", "0 OFF")], live: false, page: "advanced", about: [
        "VIDEO MEMORY KEPT FOR COPIES OF THE GAME'S BUFFERS.",
        "MORE IS FASTER ON A CARD WITH THE ROOM FOR IT.", ""] },
    Item { var: "LEONIDA_D3D12_DRED", label: "CRASH BREADCRUMBS", values: &[("light", "LIGHT"), ("", "OFF")], live: false, page: "advanced", about: [
        "SAYS WHERE THE CARD STOPPED IF IT CRASHES. COSTS 20 TO",
        "30 MS A FRAME: ONLY FOR BUG REPORTS.", ""] },
];

/// The lines after the settings, on every page.
const ACTIONS: [&str; 4] = ["SAVE AND RESTART NOW", "SAVE FOR NEXT START", "RESET ALL TO PLAY DEFAULTS", "CLOSE"];
const ABOUT_ACTIONS: [[&str; 3]; 4] = [
    ["SAVES THE CHANGES AND STARTS THE GAME AGAIN WITH THEM.", "", ""],
    ["SAVES THE CHANGES: THEY APPLY AT THE NEXT START.", "", ""],
    ["DELETES THE SAVED SETTINGS: THE PLAY DEFAULTS APPLY AT", "THE NEXT START.", ""],
    ["CLOSES THE MENU. LIVE CHANGES ARE ALREADY IN USE; THE", "OTHERS WAIT FOR A SAVE.", ""],
];
const NOTE: &str = "* = CHANGED: APPLIES AT THE NEXT START UNLESS LIVE";

fn get(var: &str) -> String {
    std::env::var(var).unwrap_or_default()
}

/// The RAY TRACING row's value at the start: what the script said (`LEONIDA_MENU_RT`), else
/// what the switches it would have said it from are.
fn rt_at_start() -> String {
    match get(RT).as_str() {
        v @ ("off" | "software" | "hardware") => v.to_owned(),
        _ if get("LEONIDA_HW_RT") == "1" => "hardware".to_owned(),
        _ if get("LEONIDA_BVH_BUILDER") == "1" => "software".to_owned(),
        _ => "off".to_owned(),
    }
}

/// Whether the frame-rate line is shown at the top while the menu is closed
/// (`LEONIDA_FPS_LINE=0`: not; the menu changes it).
fn fps_line_on() -> &'static AtomicBool {
    static ON: OnceLock<AtomicBool> = OnceLock::new();
    ON.get_or_init(|| AtomicBool::new(std::env::var_os("LEONIDA_FPS_LINE").is_none_or(|v| v != "0")))
}

/// That line: the frames rendered a second and, while frame generation shows more, those shown.
fn fps_line() -> Option<String> {
    if !fps_line_on().load(Ordering::Relaxed) {
        return None;
    }
    // The stats panel has that corner (diagnostics builds, F3), and so has the trainer menu.
    #[cfg(feature = "diagnostics")]
    if super::panel::shown().load(Ordering::Relaxed) {
        return None;
    }
    if leonida_menu::work() & leonida_menu::DRAW != 0 {
        return None;
    }
    let fps = f64::from(super::METER_FPS_TENTHS.load(Ordering::Relaxed)) / 10.0;
    if fps <= 0.0 {
        return None;
    }
    let line = match crate::fg::shown_per_frame() {
        1 => format!("FPS {fps:.1}"),
        per => format!("FPS {fps:.1}  FG {:.1}", fps * f64::from(per)),
    };
    // While host pipelines are still being made (minutes after a change of the translator or the driver):
    // frames wait for them and things drawn with them are missing, so the player is told how many are left.
    Some(match crate::pipeline::making() {
        0 => line,
        left => format!("{line}  SHADERS COMPILING: {left} LEFT"),
    })
}

/// Whether a change of `item` shows at once.
fn live(item: &Item) -> bool {
    item.live
        || (item.var == "LEONIDA_FRAME_GEN" && crate::fg::active())
        || (item.var == "LEONIDA_FSR_FRAMEGEN" && crate::fsr::live_swap_chain())
}

/// The index of `value` among the item's values.
fn index_of(item: &Item, value: &str) -> Option<usize> {
    item.values.iter().position(|(v, _)| *v == value)
}

/// What a setting shows for `value`: its name, or (a value set by hand) the value itself.
fn shown_value(item: &Item, value: &str) -> String {
    index_of(item, value).map_or_else(|| value.to_ascii_uppercase(), |i| item.values[i].1.to_owned())
}

/// The colour a setting's value is shown in: what is on, what is off, the big choices, the rest.
fn value_colour(var: &str, shown: &str) -> Rgb {
    match shown {
        _ if var == PAGE => theme::PINK,
        "ON" | "SHOWN" | "2X" | "3X" | "4X" | "5X" | "6X (MOST)" | "SOFTWARE" | "HARDWARE" => theme::MINT,
        "OFF" | "HIDDEN" | "NONE" | "0 OFF" | "0 SKIP" => theme::MUTED,
        _ if matches!(var, "LEONIDA_MENU_CONSOLE" | "LEONIDA_UPSCALE" | "LEONIDA_RENDER_SCALE") => theme::VIOLET,
        _ => theme::TEXT,
    }
}

/// How long an arrow key is held before it repeats, and how often it repeats from then on.
const REPEAT_DELAY: Duration = Duration::from_millis(300);
const REPEAT_EVERY: Duration = Duration::from_millis(60);

/// Whether a watched key makes a press at this look (Darner's `key_press`). `held`: since when it
/// is down and the presses it has made (none while it is up); `down`: whether it is held `now`;
/// `repeats`: whether it may repeat now (an arrow, the menu open). A key that may not repeat at
/// some look while it is held makes no more presses until it is let go, so an arrow held from
/// the game does not run through the rows.
fn key_press(held: &mut Option<(Instant, u32)>, down: bool, now: Instant, repeats: bool) -> bool {
    if !down {
        *held = None;
        return false;
    }
    match held {
        None => {
            *held = Some((now, if repeats { 1 } else { u32::MAX }));
            true
        }
        Some((_, made)) if !repeats => {
            *made = u32::MAX;
            false
        }
        Some((since, made)) => {
            let for_ = now.saturating_duration_since(*since);
            let due = if for_ < REPEAT_DELAY { 1 } else { 2 + ((for_ - REPEAT_DELAY).as_millis() / REPEAT_EVERY.as_millis()) as u32 };
            let press = due > *made;
            *made = (*made).max(due);
            press
        }
    }
}

/// Keys and mouse buttons pressed since the last frame.
static MENU_KEYS: Mutex<Vec<u16>> = Mutex::new(Vec::new());

/// Whether one of our windows is in front.
fn focused() -> bool {
    let mut process = 0;
    // SAFETY: plain queries; room for the answer.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

/// Keys and mouse buttons gathered on a thread of their own every 10 ms: a frame lasts 50 ms and
/// more, and a short press or click would fall between two frames. Mouse buttons count only while
/// the menu is open; an arrow held while it is open repeats ([`key_press`]).
fn watch_keys() {
    static WATCH: std::sync::Once = std::sync::Once::new();
    WATCH.call_once(|| {
        let _ = std::thread::Builder::new().name("settings menu keys".into()).spawn(|| {
            const WATCHED: [u16; 11] = [VK_F1, VK_UP, VK_DOWN, VK_LEFT, VK_RIGHT, VK_RETURN, VK_ESCAPE, VK_PRIOR, VK_NEXT, VK_LBUTTON, VK_RBUTTON];
            let mut held: [Option<(Instant, u32)>; WATCHED.len()] = [None; WATCHED.len()];
            loop {
                std::thread::sleep(Duration::from_millis(10));
                let ours = focused();
                let open = Menu::open();
                let now = Instant::now();
                for (i, &vk) in WATCHED.iter().enumerate() {
                    // SAFETY: a plain query.
                    let down = ours && unsafe { GetAsyncKeyState(i32::from(vk)) } < 0;
                    let mouse = vk == VK_LBUTTON || vk == VK_RBUTTON;
                    let repeats = open && matches!(vk, VK_UP | VK_DOWN | VK_LEFT | VK_RIGHT);
                    if key_press(&mut held[i], down, now, repeats) && (!mouse || open) {
                        MENU_KEYS.lock().unwrap_or_else(|e| e.into_inner()).push(vk);
                    }
                }
            }
        });
    });
}

/// The box's measures at a scale, in pixels from its upper left corner. The picture is drawn by
/// them ([`render`]) and the mouse is mapped by them ([`Layout::hit`]), so a click lands on what
/// is drawn under it at every scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    pct: u32,
    width: u32,
    height: u32,
    /// The coloured bar along the top, and the text's left and right margins.
    bar: u32,
    pad: u32,
    title_y: u32,
    title_px: u32,
    hint_y: u32,
    hint_px: u32,
    help_y: u32,
    help_px: u32,
    /// The page tabs: their band's top and height, and their text.
    tabs_y: u32,
    tabs_h: u32,
    tab_text: u32,
    tab_px: u32,
    divider_y: u32,
    /// The rows: the first band's top, a band's height, its left and right edges, and how far
    /// under a band's top its text lies.
    rows_y: u32,
    row_h: u32,
    row_x0: u32,
    row_x1: u32,
    row_text: u32,
    row_px: u32,
    /// A row's name, the left arrow of its value, and the value: a click left of the value steps
    /// back, one on it or right of it steps on.
    label_x: u32,
    value_x: u32,
    step_x: u32,
    mark_px: u32,
    /// The line under the rows, the description (three lines `foot_step` apart) and the note.
    footer_y: u32,
    about_y: u32,
    foot_step: u32,
    note_y: u32,
    foot_px: u32,
}

impl Layout {
    fn new(pct: u32) -> Layout {
        let lp = layout_scale(pct);
        let u = |base: u32| s(base, lp);
        let width = u(676);
        let bar = u(3);
        let title_y = bar + u(10);
        let tabs_y = bar + u(52);
        let tabs_h = u(24);
        let divider_y = tabs_y + tabs_h + u(6);
        let rows_y = divider_y + u(6);
        let row_h = u(21);
        let footer_y = rows_y + ROWS as u32 * row_h + u(10);
        let about_y = footer_y + u(8);
        let foot_step = u(15);
        let note_y = about_y + 3 * foot_step + u(4);
        let row_px = text_px(13, pct);
        let value_x = u(366);
        Layout {
            pct,
            width,
            height: note_y + u(26),
            bar,
            pad: u(16),
            title_y,
            title_px: text_px(18, pct),
            hint_y: title_y + u(4),
            hint_px: text_px(11, pct),
            help_y: title_y + u(25),
            help_px: text_px(11, pct),
            tabs_y,
            tabs_h,
            tab_text: u(5),
            tab_px: text_px(12, pct),
            divider_y,
            rows_y,
            row_h,
            row_x0: u(10),
            row_x1: width - u(10),
            row_text: u(2),
            row_px,
            label_x: u(22),
            value_x,
            // Two characters on: the arrow and the space after it.
            step_x: value_x + row_px * 11 / 10,
            mark_px: text_px(11, pct),
            footer_y,
            about_y,
            foot_step,
            note_y,
            foot_px: text_px(11, pct),
        }
    }

    /// The band of the row in `slot`: its top and its bottom.
    fn band(&self, slot: usize) -> (u32, u32) {
        let top = self.rows_y + slot as u32 * self.row_h;
        (top, top + self.row_h)
    }

    /// The left and right edges of page `i`'s tab: the tabs share the width between the margins.
    fn tab(&self, i: usize) -> (u32, u32) {
        let (n, span) = (PAGES.len() as u32, self.width - 2 * self.pad);
        (self.pad + span * i as u32 / n, self.pad + span * (i as u32 + 1) / n)
    }

    /// What lies at the point `(x, y)` of the box: a tab, or the slot of a row.
    fn hit(&self, (x, y): (u32, u32)) -> Option<Spot> {
        if (self.tabs_y..self.tabs_y + self.tabs_h).contains(&y) {
            return (0..PAGES.len()).find(|&i| (self.tab(i).0..self.tab(i).1).contains(&x)).map(Spot::Tab);
        }
        if x < self.row_x0 || x >= self.row_x1 {
            return None;
        }
        let slot = (y.checked_sub(self.rows_y)? / self.row_h) as usize;
        (slot < ROWS).then_some(Spot::Slot { slot, x })
    }

    /// Where the box lies in a picture of `width` x `height`: in the middle, as much of it as the
    /// picture holds. Its left, its top, and the size shown.
    fn placed(&self, (width, height): (u32, u32)) -> (u32, u32, u32, u32) {
        let (w, h) = (self.width.min(width), self.height.min(height));
        ((width - w) / 2, (height - h) / 2, w, h)
    }
}

/// A place in the box the mouse can be on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    Tab(usize),
    Slot { slot: usize, x: u32 },
}

/// What the mouse is on: a tab, or a row (by its index in settings then actions) and how far from
/// the box's left edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Tab(usize),
    Row { row: usize, x: u32 },
}

/// The mouse in one of our windows in front, in coordinates of a swap chain of `(width, height)`.
fn cursor_on((width, height): (u32, u32)) -> Option<(u32, u32)> {
    if width == 0 || height == 0 {
        return None;
    }
    // SAFETY: plain window and cursor queries against the foreground window.
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut process = 0;
        GetWindowThreadProcessId(hwnd, &mut process);
        if process != std::process::id() {
            return None;
        }
        let hwnd = HWND(hwnd);
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() || !ScreenToClient(hwnd, &mut pt).as_bool() {
            return None;
        }
        let mut rect = RECT::default();
        if GetClientRect(hwnd, &mut rect).is_err() {
            return None;
        }
        let (cw, ch) = (rect.right - rect.left, rect.bottom - rect.top);
        if cw <= 0 || ch <= 0 || pt.x < 0 || pt.y < 0 || pt.x >= cw || pt.y >= ch {
            return None;
        }
        let bx = (pt.x as u64 * u64::from(width) / cw as u64) as u32;
        let by = (pt.y as u64 * u64::from(height) / ch as u64) as u32;
        Some((bx.min(width - 1), by.min(height - 1)))
    }
}

/// A row of the list as it is drawn.
#[derive(Clone, Debug, PartialEq)]
enum Row {
    /// A setting: its name, the value shown between its arrows in `colour`, and its mark
    /// (`*`: changed, `LIVE`: applies at once).
    Setting { label: &'static str, value: String, colour: Rgb, mark: &'static str },
    /// A line that does something when picked.
    Line { text: &'static str, colour: Rgb },
}

/// What the box shows, top to bottom.
#[derive(Clone, Debug, PartialEq)]
struct View {
    page: usize,
    rows: Vec<Row>,
    picked: Option<usize>,
    about: [&'static str; 3],
    about_colour: Rgb,
    note: String,
}

/// The box's picture: `view` drawn by `layout`.
fn render(view: &View, l: &Layout) -> Option<Canvas> {
    let mut c = Canvas::new(l.width, l.height)?;
    let (line, shade) = (border(l.pct), shadow(l.pct));
    let (left, right) = (l.pad as i32, (l.width - l.pad) as i32);
    let lp = layout_scale(l.pct);

    c.clear(theme::BG);
    c.stroke_border(line, l.height, theme::BORDER);
    c.top_gradient_bar(l.width, l.bar, theme::PINK, theme::VIOLET);
    c.text(left, l.title_y as i32, TITLE, Face::head(l.title_px), theme::TEXT, shade);
    c.text_right(right, l.hint_y as i32, HINT, Face::mono(l.hint_px, false), theme::MUTED, shade);
    c.text(left, l.help_y as i32, HELP, Face::mono(l.help_px, false), theme::MUTED, shade);

    // The page tabs: the one shown lit, with a pink line under it.
    for (i, (_, _, short)) in PAGES.iter().enumerate() {
        let (x0, x1) = l.tab(i);
        let on = i == view.page;
        if on {
            c.fill_rect(x0, l.tabs_y, x1, l.tabs_y + l.tabs_h, theme::TAB_HI);
            c.fill_rect(x0, l.tabs_y + l.tabs_h - s(2, lp).max(2), x1, l.tabs_y + l.tabs_h, theme::PINK);
        }
        let face = Face::mono(l.tab_px, on);
        let text = c.fitted(short, face, (x1 - x0) as i32);
        let x = x0 as i32 + ((x1 - x0) as i32 - c.text_width(text, face)) / 2;
        c.text(x, (l.tabs_y + l.tab_text) as i32, text, face, if on { theme::TEXT } else { theme::MUTED }, shade);
    }
    c.fill_rect(l.pad, l.divider_y, l.width - l.pad, l.divider_y + line, theme::DIVIDER);

    for (i, row) in view.rows.iter().enumerate().take(ROWS) {
        let picked = view.picked == Some(i);
        let (top, bottom) = l.band(i);
        if picked {
            // A bar behind the row, a little less high than its band, with a mark at its left.
            let bottom = bottom - s(1, lp);
            c.fill_rect(l.row_x0, top, l.row_x1, bottom, theme::ROW_HI);
            c.fill_rect(l.row_x0, top, l.row_x0 + s(3, lp), bottom, theme::PINK);
        }
        let y = (top + l.row_text) as i32;
        let face = Face::mono(l.row_px, picked);
        match row {
            Row::Setting { label, value, colour, mark } => {
                c.text(l.label_x as i32, y, label, face, if picked { theme::TEXT } else { theme::LABEL }, shade);
                let mark_face = Face::mono(l.mark_px, true);
                let mark_room = if mark.is_empty() { 0 } else { c.text_width(mark, mark_face) + c.text_width(" ", mark_face) };
                // `< VALUE >`: the value begins where a click begins to step on. One too long (a value
                // set by hand) is cut before the mark.
                let room = right - mark_room - l.step_x as i32 - c.text_width(" >", face);
                let value = c.fitted(value, face, room);
                c.text(l.value_x as i32, y, "<", face, *colour, shade);
                c.text(l.step_x as i32, y, value, face, *colour, shade);
                let end = l.step_x as i32 + c.text_width(value, face);
                c.text(end, y, " >", face, *colour, shade);
                if !mark.is_empty() {
                    let colour = if mark.starts_with('*') { theme::AMBER } else { theme::MINT };
                    c.text_right(right, y + s(2, lp) as i32, mark, mark_face, colour, shade);
                }
            }
            Row::Line { text, colour } => {
                c.text(l.label_x as i32, y, text, Face::mono(l.row_px, true), *colour, shade);
            }
        }
    }

    c.fill_rect(l.pad, l.footer_y, l.width - l.pad, l.footer_y + line, theme::DIVIDER);
    let foot = Face::mono(l.foot_px, false);
    for (i, about) in view.about.iter().enumerate() {
        c.text(left, (l.about_y + i as u32 * l.foot_step) as i32, about, foot, view.about_colour, shade);
    }
    let note = c.fitted(&view.note, foot, right - left);
    c.text(left, l.note_y as i32, note, foot, theme::AMBER, shade);
    Some(c)
}

/// The frame-rate line's picture, shown in the corner while the menu is closed: a small box as
/// wide as its text, in a picture as wide as the menu's buffers. The picture, and the box's size.
fn render_pill(text: &str, l: &Layout) -> Option<(Canvas, (u32, u32))> {
    let lp = layout_scale(l.pct);
    let height = s(30, lp);
    let mut c = Canvas::new(l.width, height)?;
    let face = Face::mono(text_px(14, l.pct), true);
    let pad = s(10, lp);
    let width = (c.text_width(text, face).max(0) as u32 + 2 * pad).min(l.width);
    let bar = s(2, lp).max(2);
    let line = border(l.pct);
    c.clear(theme::BG);
    c.fill_rect(0, 0, width, height, theme::BORDER);
    c.fill_rect(line, line, width - line, height - line, theme::BG);
    c.top_gradient_bar(width, bar, theme::PINK, theme::VIOLET);
    let text = c.fitted(text, face, (width - 2 * pad) as i32);
    c.text(pad as i32, (bar + s(5, lp)) as i32, text, face, theme::TEXT, shadow(l.pct));
    Some((c, (width, height)))
}

struct Buffers {
    format: DXGI_FORMAT,
    /// The scale they were made for, and the box's size at it.
    pct: u32,
    width: u32,
    height: u32,
    pitch: u32,
    uploads: Vec<(ID3D12Resource, *mut u8)>,
    card: ID3D12Resource,
    turn: usize,
    fresh: bool,
    /// The card's buffer was copied into before (it is in the copy-source state; at first it is
    /// in the common state, promoted by the first copy).
    used: bool,
    /// The size of the picture written last, from the buffers' upper left corner (the whole box,
    /// or the frame-rate line's); none before the first.
    drawn: Option<(u32, u32)>,
}

// SAFETY: free-threaded resources, and memory only written under the presenter's lock.
unsafe impl Send for Buffers {}

impl Buffers {
    fn new(host: &Host, format: DXGI_FORMAT, pct: u32) -> Option<Buffers> {
        let layout = Layout::new(pct);
        let (width, height) = (layout.width, layout.height);
        let pitch = (width * bpp(format)?).next_multiple_of(256);
        let bytes = u64::from(pitch) * u64::from(height);
        let uploads = (0..UPLOADS).map(|_| host.upload_buffer(bytes)).collect::<Option<Vec<_>>>()?;
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: bytes,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            ..Default::default()
        };
        let mut card: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer.
        unsafe {
            host.device
                .CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_COMMON, None, &mut card)
                .ok()?;
        }
        Some(Buffers { format, pct, width, height, pitch, uploads, card: card?, turn: 0, fresh: false, used: false, drawn: None })
    }

    /// Writes the picture `canvas`, as wide as the buffers and no higher, of which `drawn` is shown.
    fn write(&mut self, canvas: &Canvas, drawn: (u32, u32)) {
        if canvas.width != self.width || canvas.height > self.height {
            return;
        }
        let Some(picture) = canvas.pack(self.format, self.pitch as usize) else { return };
        self.drawn = Some((drawn.0.min(canvas.width), drawn.1.min(canvas.height)));
        self.turn = (self.turn + 1) % UPLOADS;
        // SAFETY: a mapped upload buffer of the picture's size or more, which the card read frames ago.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }
}

/// The menu of a presenter.
pub(super) struct Menu {
    /// The values chosen, by item (as at start until changed).
    values: Vec<String>,
    /// The values at start, then at the last save.
    started: Vec<String>,
    /// The line picked: an item, or an action after them.
    at: usize,
    note: String,
    changed: bool,
    /// What the buffer holds: the frame-rate line, or (none) the menu.
    painted: Option<String>,
    buffers: Option<Buffers>,
    /// The picture the buffers could not be made for: a change of it tries again.
    failed_at: Option<(DXGI_FORMAT, u32)>,
    /// The swap chain's size, as the last draw had it: the mouse is mapped by it.
    backbuffer: (u32, u32),
    /// Where the mouse was: a mouse that does not move does not take the pick from the keys.
    last_cursor: Option<(u32, u32)>,
}

impl Menu {
    pub(super) fn new() -> Menu {
        // Start the key thread now: F1 must be seen while the menu is closed.
        watch_keys();
        let values: Vec<String> = ITEMS
            .iter()
            .map(|i| match i.var {
                PAGE => PAGES[0].0.to_owned(),
                RT => rt_at_start(),
                var => get(var),
            })
            .collect();
        Self::with_values(values)
    }

    fn with_values(values: Vec<String>) -> Menu {
        Menu {
            started: values.clone(),
            values,
            at: 0,
            note: String::new(),
            changed: true,
            painted: None,
            buffers: None,
            failed_at: None,
            backbuffer: (0, 0),
            last_cursor: None,
        }
    }

    fn open() -> bool {
        crate::SETTINGS_MENU_OPEN.load(Ordering::Relaxed)
    }

    /// The index of the page shown.
    fn page(&self) -> usize {
        let at = ITEMS.iter().position(|i| i.var == PAGE).map_or("", |i| self.values[i].as_str());
        PAGES.iter().position(|(v, _, _)| *v == at).unwrap_or(0)
    }

    /// Row `row` is left out: a setting of another page.
    fn hidden(&self, row: usize) -> bool {
        ITEMS.get(row).is_some_and(|i| !i.page.is_empty() && i.page != PAGES[self.page()].0)
    }

    /// The rows shown, settings then actions.
    fn rows(&self) -> Vec<usize> {
        (0..ITEMS.len() + ACTIONS.len()).filter(|r| !self.hidden(*r)).collect()
    }

    /// The rows in the window of [`ROWS`] shown now, the picked one in its middle.
    fn window(&self) -> Vec<usize> {
        let rows = self.rows();
        let at = rows.iter().position(|r| *r == self.at).unwrap_or(0);
        let first = at.saturating_sub(ROWS / 2).min(rows.len().saturating_sub(ROWS));
        rows[first..(first + ROWS).min(rows.len())].to_vec()
    }

    /// The row shown `step` (+1 / -1) from the one picked, round the ends.
    fn step(&self, step: isize) -> usize {
        let rows = self.rows();
        let n = rows.len() as isize;
        match rows.iter().position(|r| *r == self.at) {
            Some(p) => rows[(p as isize + step).rem_euclid(n) as usize],
            None => rows.iter().copied().find(|r| *r > self.at).unwrap_or(rows[0]),
        }
    }

    /// What the box shows now.
    fn view(&self) -> View {
        let window = self.window();
        let rows = window
            .iter()
            .map(|&row| match ITEMS.get(row) {
                Some(item) => {
                    let value = &self.values[row];
                    let shown = shown_value(item, value);
                    let mark = if item.var == PAGE {
                        ""
                    } else if *value != self.started[row] {
                        if live(item) { "*LIVE" } else { "*" }
                    } else if live(item) {
                        "LIVE"
                    } else {
                        ""
                    };
                    Row::Setting { label: item.label, colour: value_colour(item.var, &shown), value: shown, mark }
                }
                None => {
                    let action = row - ITEMS.len();
                    let colour = match action {
                        0 => theme::PINK,
                        1 => theme::VIOLET,
                        2 => theme::AMBER,
                        _ if row == self.at => theme::TEXT,
                        _ => theme::LABEL,
                    };
                    Row::Line { text: ACTIONS[action], colour }
                }
            })
            .collect();
        let (about, about_colour) = match ITEMS.get(self.at) {
            Some(item) if item.var == "LEONIDA_D3D12_DRED" || item.var == "LEONIDA_NAN_SCRUB" => (item.about, theme::AMBER),
            Some(item) => (item.about, theme::LABEL),
            None => (ABOUT_ACTIONS[self.at - ITEMS.len()], if self.at - ITEMS.len() == 2 { theme::AMBER } else { theme::LABEL }),
        };
        let note = if self.note.is_empty() { NOTE.to_owned() } else { self.note.clone() };
        View { page: self.page(), rows, picked: window.iter().position(|r| *r == self.at), about, about_colour, note }
    }

    /// Changes item `i` by `step` (+1 / -1) through its values. A value set by hand (not in the
    /// list) goes to the list's first or last.
    fn change(&mut self, i: usize, step: isize) {
        let item = &ITEMS[i];
        let n = item.values.len() as isize;
        let now = index_of(item, &self.values[i]).map_or(-1, |x| x as isize);
        let next = if now < 0 { if step > 0 { 0 } else { n - 1 } } else { (now + step).rem_euclid(n) };
        self.values[i] = item.values[next as usize].0.to_owned();
        if live(item) {
            self.apply_live(i);
        }
        self.note.clear();
    }

    /// Turns to page `page`, the PAGE row picked.
    fn turn_to(&mut self, page: usize) {
        if let Some(i) = ITEMS.iter().position(|i| i.var == PAGE) {
            self.values[i] = PAGES[page % PAGES.len()].0.to_owned();
            self.at = i;
        }
        self.note.clear();
    }

    /// Applies a live setting at once. With a start that had frame generation on, its amount (and
    /// off) changes while running; from a start without it, turning it on needs the restart.
    fn apply_live(&self, i: usize) {
        let (var, value) = (ITEMS[i].var, &self.values[i]);
        // SAFETY: the variables changed here are read by this build with std::env::var at each
        // use; Windows' environment block is locked by the process heap's routines, and std holds
        // its own lock.
        unsafe {
            if value.is_empty() {
                std::env::remove_var(var);
            } else {
                std::env::set_var(var, value);
            }
        }
        match var {
            "LEONIDA_FPS_CAP" => crate::frame::set_cap(value),
            "LEONIDA_FPS_LINE" => fps_line_on().store(value != "0", Ordering::Relaxed),
            "LEONIDA_PRESENT_SCALE" => crate::aspect::changed(),
            #[cfg(feature = "diagnostics")]
            "LEONIDA_PANEL" => super::panel::shown().store(!value.is_empty(), Ordering::Relaxed),
            _ => {}
        }
    }

    /// Leonida: the settings that change while running are shown as they are now when the menu
    /// opens: F3 and the trainer menu (`super::trainer`) change the panel, the frame-rate cap and
    /// DLSS's sharpness too.
    fn refresh_live(&mut self) {
        for (i, item) in ITEMS.iter().enumerate() {
            if !item.live {
                continue;
            }
            self.values[i] = match item.var {
                #[cfg(feature = "diagnostics")]
                "LEONIDA_PANEL" if super::panel::shown().load(Ordering::Relaxed) => "1".to_owned(),
                "LEONIDA_PANEL" => String::new(),
                var => get(var),
            };
        }
    }

    /// The settings file's lines with the changed values written over them. The PAGE row is the
    /// menu's own and is never saved; a RAY TRACING choice replaces the switches the older menu
    /// saved for it (RAY TRACING (REAL LIGHTING), HARDWARE RAY TRACING (TRIAL)).
    fn saved_text(&self, old: &str) -> String {
        let mut kept: Vec<(String, String)> = old
            .lines()
            .filter_map(|l| l.split_once('=').map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned())))
            .filter(|(k, _)| k.starts_with("LEONIDA_"))
            .collect();
        for (i, item) in ITEMS.iter().enumerate() {
            if item.var == PAGE || self.values[i] == self.started[i] {
                continue;
            }
            if item.var == RT {
                kept.retain(|(k, _)| k != "LEONIDA_BVH_BUILDER" && k != "LEONIDA_HW_RT");
            }
            kept.retain(|(k, _)| k != item.var);
            kept.push((item.var.to_owned(), self.values[i].clone()));
        }
        let mut text = String::from("# Saved by the F1 menu; play.ps1 applies these after its own settings (an empty value: unset).\r\n");
        for (k, v) in &kept {
            text.push_str(&format!("{k}={v}\r\n"));
        }
        text
    }

    /// Writes the changed values over those in the settings file.
    fn save(&mut self) -> bool {
        let Some(path) = std::env::var_os("LEONIDA_MENU_FILE") else {
            self.note = "NO SETTINGS FILE: START THE GAME WITH PLAY.PS1".to_owned();
            return false;
        };
        let text = self.saved_text(&std::fs::read_to_string(&path).unwrap_or_default());
        match std::fs::write(&path, text) {
            Ok(()) => {
                tracing::info!(path = %std::path::Path::new(&path).display(), "settings menu: saved");
                self.started = self.values.clone();
                self.note = "SAVED. APPLIES AT THE NEXT START".to_owned();
                true
            }
            Err(e) => {
                tracing::warn!(error = %e, "settings menu: not saved");
                self.note = "COULD NOT SAVE THE SETTINGS FILE".to_owned();
                false
            }
        }
    }

    /// Starts play.ps1 again in a new console, a few seconds on, and ends this run.
    fn restart(&mut self) {
        use std::os::windows::process::CommandExt;
        let Some(play) = std::env::var_os("LEONIDA_MENU_PLAY") else {
            self.note = "SAVED. RESTART PLAY.PS1 YOURSELF".to_owned();
            return;
        };
        let play = play.to_string_lossy().replace('\'', "''");
        let args = get("LEONIDA_MENU_ARGS");
        let command = format!("Start-Sleep 3; & '{play}' {args}");
        const CREATE_NEW_CONSOLE: u32 = 0x10;
        match std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &command])
            .creation_flags(CREATE_NEW_CONSOLE)
            .spawn()
        {
            Ok(_) => {
                tracing::info!(command, "settings menu: restarting");
                // Ended at once: std::process::exit runs the DLLs' unloading, and with Streamline
                // loaded that never came back (11/26: a windowless leftover with one thread
                // and 27 GB, which also kept the new build from being put in place).
                // SAFETY: this process, with nothing of its own left to save.
                unsafe {
                    use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
                    TerminateProcess(GetCurrentProcess(), 0);
                }
                std::process::exit(0);
            }
            Err(e) => {
                tracing::warn!(error = %e, "settings menu: restart failed");
                self.note = "SAVED, BUT THE RESTART FAILED".to_owned();
            }
        }
    }

    /// Empties the settings file: play.ps1's own settings at the next start.
    fn reset(&mut self) {
        if let Some(path) = std::env::var_os("LEONIDA_MENU_FILE") {
            let _ = std::fs::remove_file(path);
        }
        self.note = "RESET. PLAY DEFAULTS AT THE NEXT START".to_owned();
    }

    fn close(&mut self) {
        crate::SETTINGS_MENU_OPEN.store(false, Ordering::Relaxed);
        self.note.clear();
        self.last_cursor = None;
        self.changed = true;
    }

    /// Runs action `action` (an index into [`ACTIONS`]).
    fn action(&mut self, action: usize) {
        match action {
            0 => {
                if self.save() {
                    self.restart();
                }
            }
            1 => {
                self.save();
            }
            2 => self.reset(),
            _ => self.close(),
        }
    }

    /// What is at swap-chain point `pos`: a tab, or a row shown there.
    fn hit_test(&self, pos: (u32, u32)) -> Option<Hit> {
        let layout = Layout::new(ui_scale(self.backbuffer.1));
        let (bx, by, w, h) = layout.placed(self.backbuffer);
        let (x, y) = (pos.0.checked_sub(bx)?, pos.1.checked_sub(by)?);
        if x >= w || y >= h {
            return None;
        }
        match layout.hit((x, y))? {
            Spot::Tab(page) => Some(Hit::Tab(page)),
            Spot::Slot { slot, x } => self.window().get(slot).map(|&row| Hit::Row { row, x }),
        }
    }

    /// Picks the row under the mouse, if the mouse moved: one that stays still leaves the pick to
    /// the keys.
    fn hover(&mut self, cursor: Option<(u32, u32)>) -> Option<Hit> {
        let pos = cursor?;
        let hit = self.hit_test(pos);
        if self.last_cursor != Some(pos) {
            self.last_cursor = Some(pos);
            if let Some(Hit::Row { row, .. }) = hit
                && row != self.at
            {
                self.at = row;
                self.changed = true;
            }
        }
        hit
    }

    fn click(&mut self, hit: Option<Hit>) {
        let layout = Layout::new(ui_scale(self.backbuffer.1));
        match hit {
            Some(Hit::Tab(page)) => self.turn_to(page),
            Some(Hit::Row { row, x }) if row < ITEMS.len() => {
                self.at = row;
                self.change(row, if x < layout.step_x { -1 } else { 1 });
            }
            Some(Hit::Row { row, .. }) => {
                self.at = row;
                self.action(row - ITEMS.len());
            }
            None => {}
        }
    }

    /// A frame was presented: the keys, clicks and mouse moves since the last one.
    pub(super) fn frame(&mut self) {
        let pressed = std::mem::take(&mut *MENU_KEYS.lock().unwrap_or_else(|e| e.into_inner()));
        let was_open = Self::open();
        if !was_open && pressed.is_empty() {
            return;
        }
        let cursor = if was_open { cursor_on(self.backbuffer) } else { None };
        let mut hit = if was_open { self.hover(cursor) } else { None };
        for vk in pressed {
            let open = Self::open();
            if vk == VK_F1 || (open && vk == VK_ESCAPE) {
                if open {
                    self.close();
                } else {
                    crate::SETTINGS_MENU_OPEN.store(true, Ordering::Relaxed);
                    self.refresh_live();
                    self.note.clear();
                    self.last_cursor = cursor_on(self.backbuffer);
                    self.changed = true;
                }
                hit = None;
                continue;
            }
            if !open {
                continue;
            }
            match vk {
                VK_LBUTTON => self.click(hit),
                VK_RBUTTON => self.close(),
                VK_UP => self.at = self.step(-1),
                VK_DOWN => self.at = self.step(1),
                VK_PRIOR => self.turn_to(self.page() + PAGES.len() - 1),
                VK_NEXT => self.turn_to(self.page() + 1),
                VK_LEFT if self.at < ITEMS.len() => self.change(self.at, -1),
                VK_RIGHT if self.at < ITEMS.len() => self.change(self.at, 1),
                VK_RETURN if self.at < ITEMS.len() => self.change(self.at, 1),
                VK_RETURN => self.action(self.at - ITEMS.len()),
                _ => {}
            }
            self.changed = true;
            hit = cursor.and_then(|pos| self.hit_test(pos));
        }
    }

    /// Records the copy of the box onto `back` (in the copy-destination state).
    pub(super) fn draw(&mut self, host: &Host, list: &HostList, back: &ID3D12Resource, (width, height): (u32, u32), format: DXGI_FORMAT) {
        let pct = ui_scale(height);
        // The mouse is mapped by the picture's size (`Menu::hit_test`).
        self.backbuffer = (width, height);
        // A failed making of the buffers gives up on this picture only: a resize (or a format
        // change) tries again.
        if self.failed_at == Some((format, pct)) {
            return;
        }
        // Closed: the frame-rate line in the top left corner, if it is wanted and there is a rate.
        let open = Self::open();
        let line = if open { None } else { fps_line() };
        if !open && line.is_none() {
            return;
        }
        // Our own copies are not part of a recorded frame (the recorder is in diagnostics builds).
        #[cfg(feature = "diagnostics")]
        let _ours = crate::replay::record::unrecorded();
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.pct) != (format, pct)) {
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, format, pct);
            self.failed_at = self.buffers.is_none().then_some((format, pct));
            self.changed = true;
        }
        if self.painted != line {
            self.painted = line.clone();
            self.changed = true;
        }
        let layout = Layout::new(pct);
        let picture = if std::mem::take(&mut self.changed) {
            match &line {
                Some(line) => render_pill(line, &layout),
                None => render(&self.view(), &layout).map(|canvas| (canvas, (layout.width, layout.height))),
            }
        } else {
            None
        };
        let Some(buffers) = &mut self.buffers else { return };
        if let Some((canvas, drawn)) = picture {
            buffers.write(&canvas, drawn);
        }
        let Some(drawn) = buffers.drawn else { return };
        // The whole box in the middle, or the frame-rate line's in the corner.
        let (x, y, w, h) = if line.is_some() {
            let margin = s(10, layout_scale(pct));
            let (w, h) = (drawn.0.min(width.saturating_sub(margin)), drawn.1.min(height.saturating_sub(margin)));
            let x = if hud_right() { width.saturating_sub(w + margin) } else { margin.min(width - w) };
            (x, margin.min(height - h), w, h)
        } else {
            layout.placed((width, height))
        };
        let list = &list.list;
        // SAFETY: an open list and live resources; the box lies within both.
        unsafe {
            if std::mem::take(&mut buffers.fresh) {
                if std::mem::replace(&mut buffers.used, true) {
                    list.ResourceBarrier(&[transition(&buffers.card, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_COPY_DEST)]);
                }
                list.CopyResource(&buffers.card, &buffers.uploads[buffers.turn].0);
                list.ResourceBarrier(&[transition(&buffers.card, D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_COPY_SOURCE)]);
            }
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&buffers.card),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: 0,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT { Format: format, Width: buffers.width, Height: buffers.height, Depth: 1, RowPitch: buffers.pitch },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(back),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: 0 },
            };
            let part = D3D12_BOX { left: 0, top: 0, front: 0, right: w, bottom: h, back: 1 };
            list.CopyTextureRegion(&to, x, y, 0, &from, Some(&part));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> Menu {
        let values = ITEMS.iter().map(|i| if i.var == PAGE { PAGES[0].0.to_owned() } else { i.values[0].0.to_owned() }).collect();
        let mut menu = Menu::with_values(values);
        menu.backbuffer = (1920, 1080);
        menu
    }

    fn row_of(var: &str) -> usize {
        ITEMS.iter().position(|i| i.var == var).unwrap()
    }

    #[test]
    fn values_cycle_both_ways() {
        let mut menu = blank();
        let i = row_of(RT);
        let n = ITEMS[i].values.len();
        for _ in 0..n {
            menu.change(i, 1);
        }
        assert_eq!(menu.values[i], ITEMS[i].values[0].0);
        menu.change(i, -1);
        assert_eq!(menu.values[i], ITEMS[i].values[n - 1].0);
        // A value set by hand goes to the list's first or last.
        menu.values[i] = "odd".into();
        menu.change(i, 1);
        assert_eq!(menu.values[i], "off");
    }

    /// Every row says what it does, in lines that fit the box, and is on a page that exists.
    #[test]
    fn every_row_says_what_it_does_on_a_page() {
        for item in ITEMS {
            assert!(!item.about[0].is_empty(), "{}", item.var);
            for line in item.about.iter().chain(ABOUT_ACTIONS.iter().flatten()) {
                assert!(line.len() <= COLUMNS && line.is_ascii(), "{line}");
            }
            assert!(item.page.is_empty() || PAGES.iter().any(|(p, _, _)| *p == item.page), "{}", item.var);
            assert!(!item.values.is_empty(), "{}", item.var);
        }
        for (page, _, _) in PAGES {
            assert!(ITEMS.iter().filter(|i| i.page == page).count() <= ROWS - 1 - ACTIONS.len() || page == "advanced", "{page}");
            assert!(ITEMS.iter().any(|i| i.page == page), "{page}");
        }
        let vars: Vec<&str> = ITEMS.iter().map(|i| i.var).collect();
        assert!(!vars.contains(&"LEONIDA_BVH_BUILDER") && !vars.contains(&"LEONIDA_HW_RT"), "one RAY TRACING row");
    }

    /// Turning the page shows that page's rows, the PAGE row and the actions, and nothing else.
    #[test]
    fn turning_the_page_shows_that_pages_rows() {
        let mut menu = blank();
        for (n, (page, _, _)) in PAGES.iter().enumerate() {
            menu.turn_to(n);
            assert_eq!(menu.page(), n);
            let rows = menu.rows();
            assert!(rows.contains(&row_of(PAGE)));
            assert!(rows.iter().all(|&r| r >= ITEMS.len() || ITEMS[r].page.is_empty() || ITEMS[r].page == *page));
            assert_eq!(rows.iter().filter(|&&r| r >= ITEMS.len()).count(), ACTIONS.len());
        }
        menu.turn_to(PAGES.len());
        assert_eq!(menu.page(), 0, "round the ends");
    }

    /// A click lands on the row drawn under it, and on the tab, at every scale.
    #[test]
    fn a_click_lands_on_what_is_drawn_there() {
        for height in [720, 1080, 1440, 2160] {
            let mut menu = blank();
            menu.backbuffer = (height * 16 / 9, height);
            menu.turn_to(2);
            let l = Layout::new(ui_scale(height));
            let (bx, by, _, _) = l.placed(menu.backbuffer);
            for (slot, &row) in menu.window().iter().enumerate() {
                let (top, bottom) = l.band(slot);
                let at = (bx + l.label_x + 4, by + (top + bottom) / 2);
                assert_eq!(menu.hit_test(at), Some(Hit::Row { row, x: l.label_x + 4 }), "{height} {slot}");
            }
            for page in 0..PAGES.len() {
                let (x0, x1) = l.tab(page);
                let at = (bx + (x0 + x1) / 2, by + l.tabs_y + l.tabs_h / 2);
                assert_eq!(menu.hit_test(at), Some(Hit::Tab(page)), "{height} tab {page}");
            }
            assert_eq!(menu.hit_test((0, 0)), None);
            // A click on a tab turns the page; left of a value steps back, right of it steps on.
            menu.click(Some(Hit::Tab(4)));
            assert_eq!(menu.page(), 4);
            menu.turn_to(2);
            let rt = row_of(RT);
            menu.click(Some(Hit::Row { row: rt, x: l.step_x + 1 }));
            assert_eq!(menu.values[rt], "software");
            menu.click(Some(Hit::Row { row: rt, x: l.value_x }));
            assert_eq!(menu.values[rt], "off");
        }
    }

    /// Every page draws at every scale, every name fits left of its value and every value its
    /// room, and the box fits a 720-line picture.
    #[test]
    fn every_page_draws_and_fits() {
        for pct in [95, 117, 156, 234, 275] {
            let l = Layout::new(pct);
            let mut menu = blank();
            for n in 0..PAGES.len() {
                menu.turn_to(n);
                let canvas = render(&menu.view(), &l).expect("a picture");
                assert_eq!((canvas.width, canvas.height), (l.width, l.height));
            }
            let mut c = Canvas::new(8, 8).unwrap();
            let face = Face::mono(l.row_px, true);
            for item in ITEMS {
                assert!(c.text_width(item.label, face) < (l.value_x - l.label_x) as i32, "{pct} {}", item.label);
                for (_, shown) in item.values {
                    let room = (l.width - l.pad - l.step_x) as i32 - c.text_width(" > *LIVE", face);
                    assert!(c.text_width(shown, face) <= room, "{pct} {shown}");
                }
            }
        }
        assert!(Layout::new(ui_scale(720)).height <= 720);
        assert!(Layout::new(ui_scale(1080)).height <= 1080);
    }

    /// The RAY TRACING row's save replaces the older menu's two lines; the PAGE row is not saved.
    #[test]
    fn a_ray_tracing_choice_replaces_the_older_lines() {
        let mut menu = blank();
        menu.values[row_of(RT)] = "hardware".into();
        menu.turn_to(3);
        let text = menu.saved_text("LEONIDA_BVH_BUILDER=1\r\nLEONIDA_HW_RT=\r\nLEONIDA_FPS_CAP=30\r\n");
        assert!(text.contains("LEONIDA_MENU_RT=hardware\r\n"), "{text}");
        assert!(text.contains("LEONIDA_FPS_CAP=30\r\n"));
        assert!(!text.contains("LEONIDA_BVH_BUILDER") && !text.contains("LEONIDA_HW_RT") && !text.contains(PAGE), "{text}");
    }

    /// An arrow held down repeats after a delay; one held from before the menu opened does not.
    #[test]
    fn a_held_arrow_repeats_after_a_delay() {
        let t = Instant::now();
        let mut held = None;
        assert!(key_press(&mut held, true, t, true));
        assert!(!key_press(&mut held, true, t + Duration::from_millis(200), true));
        assert!(key_press(&mut held, true, t + Duration::from_millis(310), true));
        assert!(!key_press(&mut held, true, t + Duration::from_millis(330), true));
        assert!(key_press(&mut held, true, t + Duration::from_millis(370), true));
        assert!(!key_press(&mut held, false, t + Duration::from_millis(400), true));
        let mut held = None;
        assert!(key_press(&mut held, true, t, false));
        assert!(!key_press(&mut held, true, t + Duration::from_secs(1), true), "held from the game");
    }
}
