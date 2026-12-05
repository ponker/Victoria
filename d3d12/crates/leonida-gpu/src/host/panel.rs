//! Diagnostics: the run's numbers on the picture (`LEONIDA_PANEL=1`, or F1's STATS page; F3 shows
//! and hides it while our window has the focus), redrawn 12/04 after Darner's stats panel
//! (GPL-3.0): the F1 menu's look (`super::font`: anti-aliased text in the launcher's colours,
//! scaled by the picture's height), a name and its number on each row, the parts the STATS page
//! turns on and off (`LEONIDA_PANEL_FPS`, `_GPU`, `_SUBMIT`, `_MEMORY`, `_CPU`, `_STALLS`,
//! `_GRAPHS`, `_COST`, read at each new text, so a change shows at once), graphs of the last
//! minute, in the top left corner or the top right (`LEONIDA_HUD_SIDE=right`).
//!
//! Made again twice a second from the counters of the frame-rate line, memory and textures; a
//! frame itself only copies the box out of a buffer in the card's memory. Copied onto the swap
//! chain's buffer, behind the title's picture: saved frames and the frame recorder see the
//! title's own. Its own cost on the submitting thread is one of its rows.

use std::collections::VecDeque;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F3};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

use super::font::{Canvas, Face, Rgb, border, bpp, layout_scale, s, shadow, text_px, theme, ui_scale};
use super::{Host, HostList, transition};

/// How often the numbers change.
const EVERY: Duration = Duration::from_millis(500);
/// The texts are put into one of these in turn: the card reads the others, at most half a
/// second old.
const UPLOADS: usize = 4;
/// The box's width at 100%.
const WIDTH: u32 = 300;
/// The graphs: what each shows (0 to 1 of its scale), its colour, and how many samples it keeps
/// (two a second: a minute).
const GRAPHS: usize = 4;
const GRAPH_NAMES: [&str; GRAPHS] = ["FPS/60", "CPU", "RAM/PC", "VRAM"];
const GRAPH_COLOURS: [Rgb; GRAPHS] = [theme::VIOLET, theme::PINK, theme::AMBER, theme::MINT];
const HISTORY: usize = 120;
/// The most rows the box ever has (every part shown), for the size of its buffers.
const MOST_ROWS: u32 = 40;
/// The ground of a graph.
const GRAPH_BG: Rgb = (28, 15, 48);

fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("LEONIDA_PANEL"))
}

/// Whether it is shown now.
pub(super) fn shown() -> &'static AtomicBool {
    static SHOWN: OnceLock<AtomicBool> = OnceLock::new();
    SHOWN.get_or_init(|| AtomicBool::new(asked()))
}

/// The height of the box last drawn, margin included (0 before the first).
static TAKEN: AtomicU32 = AtomicU32::new(0);

/// Leonida: how many lines of the picture the box takes while it is shown (0 while hidden), for
/// what stands below it (the trainer menu, `super::trainer`).
pub(super) fn lines_taken(_height: u32) -> u32 {
    if shown().load(Ordering::Relaxed) { TAKEN.load(Ordering::Relaxed) } else { 0 }
}

/// F3 was pressed since the last call, with one of our windows in front.
fn pressed() -> bool {
    static DOWN: AtomicBool = AtomicBool::new(false);
    // SAFETY: a plain query.
    let down = unsafe { GetAsyncKeyState(i32::from(VK_F3)) } < 0;
    if DOWN.swap(down, Ordering::Relaxed) || !down {
        return false;
    }
    let mut process = 0;
    // SAFETY: plain queries; room for the answer.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut process) };
    process == std::process::id()
}

/// The parts shown, as F1's STATS page set them: each is shown unless its switch is `0`, but
/// what the panel costs, which is shown only with `1`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Parts {
    fps: bool,
    gpu: bool,
    submit: bool,
    memory: bool,
    cpu: bool,
    stalls: bool,
    graphs: bool,
    cost: bool,
}

impl Parts {
    fn now() -> Parts {
        let shown = |var: &str| std::env::var(var).map_or(true, |v| v.trim() != "0");
        Parts {
            fps: shown("LEONIDA_PANEL_FPS"),
            gpu: shown("LEONIDA_PANEL_GPU"),
            submit: shown("LEONIDA_PANEL_SUBMIT"),
            memory: shown("LEONIDA_PANEL_MEMORY"),
            cpu: shown("LEONIDA_PANEL_CPU"),
            stalls: shown("LEONIDA_PANEL_STALLS"),
            graphs: shown("LEONIDA_PANEL_GRAPHS"),
            cost: std::env::var("LEONIDA_PANEL_COST").is_ok_and(|v| v.trim() == "1"),
        }
    }
}

/// The counters read for it. They grow, and go back to 0 with the frame-rate line (right
/// behind a look of ours).
#[derive(Clone, Copy, Default)]
struct Counters([u64; COUNTERS]);

const COUNTERS: usize = 12;

impl Counters {
    fn now() -> Counters {
        use super::{CARD_CLOCK_US, COPY_BACK, PREPARING};
        use crate::copystat::{C, peek};
        let get = |a: &std::sync::atomic::AtomicU64| a.load(Ordering::Relaxed);
        Counters([
            super::worked(),
            get(&CARD_CLOCK_US[0]),
            get(&CARD_CLOCK_US[1]),
            get(&CARD_CLOCK_US[2]),
            get(&PREPARING[3]),
            get(&COPY_BACK[0]),
            get(&COPY_BACK[1]),
            get(&crate::shadow::CARD_STATS[0]),
            // (Those not meant: what is left out on purpose is no fault.)
            crate::drops::totals().1,
            peek(C::RecordNs),
            crate::draw::drawn(),
            peek(C::PipelineWaitUs),
        ])
    }

    /// What came since `before`, per frame.
    fn since(self, before: Counters, frames: f64) -> [f64; COUNTERS] {
        let mut out = [0.0; COUNTERS];
        for (i, out) in out.iter_mut().enumerate() {
            let (was, is) = (before.0[i], self.0[i]);
            *out = if is >= was { is - was } else { is } as f64 / frames;
        }
        out
    }
}

/// The PC's memory in bytes: physical free and in all (Darner's `pc_memory`).
fn pc_memory() -> (u64, u64) {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: plain data the call fills in.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = size_of::<MEMORYSTATUSEX>() as u32;
    // SAFETY: a sized structure.
    unsafe { GlobalMemoryStatusEx(&mut m) };
    (m.ullAvailPhys, m.ullTotalPhys)
}

/// CPU time in 100 ns units: this process's (kernel and user), and the whole PC's idle and
/// busy-or-idle (kernel, which holds idle, and user) (Darner's `cpu_times`).
fn cpu_times() -> (u64, u64, u64) {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};
    let t = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    let z = || FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut created, mut exited, mut kernel, mut user) = (z(), z(), z(), z());
    // SAFETY: our own process; room for the answers.
    unsafe { GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) };
    let (mut idle, mut sys_kernel, mut sys_user) = (z(), z(), z());
    // SAFETY: room for the answers.
    unsafe { GetSystemTimes(&mut idle, &mut sys_kernel, &mut sys_user) };
    (t(kernel) + t(user), t(idle), t(sys_kernel) + t(sys_user))
}

/// The game's and the PC's CPU use in percent between two [`cpu_times`] `seconds` apart on
/// `cores` logical processors.
fn cpu_percent(before: (u64, u64, u64), now: (u64, u64, u64), seconds: f64, cores: f64) -> (f64, f64) {
    let ours = now.0.saturating_sub(before.0) as f64 / 1e7;
    let game = 100.0 * ours / (seconds * cores).max(1e-9);
    let (idle, all) = (now.1.saturating_sub(before.1) as f64, now.2.saturating_sub(before.2) as f64);
    let pc = if all > 0.0 { 100.0 * (all - idle) / all } else { 0.0 };
    (game.clamp(0.0, 100.0), pc.clamp(0.0, 100.0))
}

/// A row of the box.
#[derive(Clone, Debug, PartialEq)]
enum StatRow {
    /// A name on the left and its number on the right, in `color`; `small`: in the smaller text
    /// of what matters less.
    Metric { label: &'static str, value: String, color: Rgb, bold: bool, small: bool },
    /// A line between two parts.
    Divider,
}

fn metric(label: &'static str, value: String, color: Rgb) -> StatRow {
    StatRow::Metric { label, value, color, bold: false, small: false }
}

fn small(label: &'static str, value: String) -> StatRow {
    StatRow::Metric { label, value, color: theme::MUTED, bold: false, small: true }
}

/// What a text is made from: [`Counters`] per frame (`c`), a frame's time and the longest one's
/// in ms, what the panel takes of a frame in microseconds, and the memory and CPU of the run.
#[derive(Clone, Copy, Default)]
struct Numbers {
    ms: f64,
    worst: f64,
    cost: f64,
    c: [f64; COUNTERS],
    /// Frames shown for each one rendered (frame generation).
    shown_per: u32,
    cpu_game: f64,
    cpu_pc: f64,
    free: u64,
    total: u64,
    private: u64,
    working: u64,
    budget: u64,
    used: u64,
    shared: u64,
    shaders: u64,
    stalls: Option<super::frametime::Stalls>,
}

/// The rows: the parts shown, top to bottom, a line between two of them.
fn rows(n: &Numbers, parts: Parts) -> Vec<StatRow> {
    let gb = |bytes: u64| bytes as f64 / (1u64 << 30) as f64;
    let (ms, c) = (n.ms, &n.c);
    let fps = 1e3 / ms.max(0.001);
    let idle = (c[1] / 1e3).min(ms);
    let mut groups: Vec<Vec<StatRow>> = vec![vec![StatRow::Metric {
        label: "VICTORIA STATS",
        value: "F3 HIDES".to_owned(),
        color: theme::MUTED,
        bold: false,
        small: true,
    }]];
    if parts.fps {
        let mut group = vec![StatRow::Metric { label: "FPS", value: format!("{fps:.1}"), color: theme::VIOLET, bold: true, small: false }];
        if n.shown_per > 1 {
            group.push(StatRow::Metric {
                label: "SHOWN (FRAME GEN)",
                value: format!("{:.1}  {}X", fps * f64::from(n.shown_per), n.shown_per),
                color: theme::MINT,
                bold: true,
                small: false,
            });
        }
        group.push(metric("FRAME", format!("{ms:.1} MS"), theme::TEXT));
        group.push(metric("LONGEST", format!("{:.0} MS", n.worst), theme::MUTED));
        groups.push(group);
    }
    if parts.gpu {
        // Draws dropped show in the warning colour.
        let dropped = if c[8] >= 1.0 { theme::CORAL } else { theme::MINT };
        groups.push(vec![
            metric("GPU BUSY", format!("{:.1} MS", ms - idle), theme::TEXT),
            metric("WAITS FOR GPU", format!("{:.1} MS", c[3] / 1e3), theme::TEXT),
            metric("GPU IDLE BEHIND US", format!("{:.1} MS", c[2] / 1e3), theme::TEXT),
            metric("DRAWS", format!("{:.0}", c[10]), theme::TEXT),
            metric("DROPPED", format!("{:.0}", c[8]), dropped),
        ]);
    }
    if parts.submit {
        groups.push(vec![
            metric("SUBMIT BUSY", format!("{:.1} MS", c[0] / 1e3), theme::TEXT),
            metric("RECORDING", format!("{:.0} MS", c[9] / 1e6), theme::TEXT),
            metric("COPY BACK", format!("{:.1} MS", c[5] / 1e3), theme::TEXT),
            metric("SHADER WAITS", format!("{:.1} MS", c[11] / 1e3), if c[11] >= 1e3 { theme::AMBER } else { theme::TEXT }),
            small("MB UP / TEXTURES / BACK", format!("{:.0} / {:.0} / {:.0}", c[7] / 1e6, c[4] / 1e6, c[6] / 1e6)),
        ]);
    }
    if parts.memory {
        // Video memory near its budget shows in the warning colour.
        let vram = if n.budget > 0 && n.used as f64 > n.budget as f64 * 0.85 { theme::CORAL } else { theme::TEXT };
        groups.push(vec![
            metric("GAME RAM", format!("{:.1} GB", gb(n.private)), theme::TEXT),
            small("IN MEMORY", format!("{:.1} GB", gb(n.working))),
            metric("VRAM", format!("{:.1} / {:.1} GB", gb(n.used), gb(n.budget)), vram),
            small("SHARED WITH THE CARD", format!("{:.1} GB", gb(n.shared))),
        ]);
    }
    if parts.cpu {
        // Little free memory shows in the note's colour.
        let free = if n.free < (3u64 << 30) { theme::AMBER } else { theme::TEXT };
        groups.push(vec![
            metric("CPU GAME", format!("{:.0}%", n.cpu_game), theme::TEXT),
            metric("CPU PC", format!("{:.0}%", n.cpu_pc), theme::TEXT),
            metric("FREE RAM", format!("{:.1} / {:.0} GB", gb(n.free), gb(n.total)), free),
            // Shaders the processor is still making: while there are any, stutter and missing
            // objects are the compiling, not the settings.
            if n.shaders > 0 {
                metric("SHADERS", format!("{} COMPILING", n.shaders), theme::AMBER)
            } else {
                metric("SHADERS", "READY".to_owned(), theme::MUTED)
            },
        ]);
    }
    if parts.stalls
        && let Some(s) = n.stalls
    {
        use super::frametime::short;
        let t = &s.times;
        let over = if t.over_1s > 0 { theme::CORAL } else if t.over_100 > 0 { theme::AMBER } else { theme::TEXT };
        groups.push(vec![
            metric("P50 / P95 / P99", format!("{} / {} / {} MS", short(t.p50), short(t.p95), short(t.p99)), theme::TEXT),
            metric("OVER 100 MS / 1 S", format!("{} / {}", t.over_100, t.over_1s), over),
            small("PIPELINES QUEUED, MADE/S", format!("{}, {:.1}", s.queued, s.made_per_s)),
            small("RESIDENT WAITS", format!("{:.1} MS", s.resident_ms)),
            small("RAM + PAGE FILE LEFT", format!("{:.1} GB", s.commit_left_gb)),
        ]);
    }
    if parts.cost {
        groups.push(vec![small("THIS PANEL", format!("{:.0} US A FRAME", n.cost))]);
    }
    let mut out = Vec::new();
    for group in groups {
        if !out.is_empty() {
            out.push(StatRow::Divider);
        }
        out.extend(group);
    }
    out
}

/// The box's measures at `pct` percent.
struct Measures {
    width: u32,
    bar: u32,
    pad: u32,
    top: u32,
    bottom: u32,
    face: u32,
    step: u32,
    small_face: u32,
    small_step: u32,
    divider: u32,
    divider_at: u32,
    graph: u32,
    graph_gap: u32,
    /// The box's distance from the picture's edges.
    margin: u32,
}

fn measures(pct: u32) -> Measures {
    let lp = layout_scale(pct);
    let bar = s(3, lp).max(2);
    Measures {
        width: s(WIDTH, lp),
        bar,
        pad: s(10, lp),
        top: bar + s(7, lp),
        bottom: s(7, lp),
        face: text_px(12, pct),
        step: s(15, lp),
        small_face: text_px(10, pct),
        small_step: s(13, lp),
        divider: s(7, lp),
        divider_at: s(3, lp),
        graph: s(16, lp),
        graph_gap: s(4, lp),
        margin: s(10, lp),
    }
}

/// The highest the box can be at `pct` percent: every row as a full one, every line, the graphs.
fn most_height(pct: u32) -> u32 {
    let m = measures(pct);
    m.top + MOST_ROWS * m.step + 10 * m.divider + GRAPHS as u32 * (m.graph + m.graph_gap) + m.bottom
}

/// The top of each row and of each graph, and the height of the box that holds them.
fn places(rows: &[StatRow], graphs: bool, pct: u32) -> (Vec<u32>, Vec<u32>, u32) {
    let m = measures(pct);
    let mut y = m.top;
    let mut tops = Vec::with_capacity(rows.len());
    for row in rows {
        tops.push(y);
        y += match row {
            StatRow::Metric { small: false, .. } => m.step,
            StatRow::Metric { small: true, .. } => m.small_step,
            StatRow::Divider => m.divider,
        };
    }
    let mut graph_tops = Vec::new();
    if graphs {
        y += m.divider;
        for _ in 0..GRAPHS {
            graph_tops.push(y);
            y += m.graph + m.graph_gap;
        }
        y -= m.graph_gap;
    }
    (tops, graph_tops, (y + m.bottom).min(most_height(pct)))
}

/// The box's picture and how much of its height is drawn. `graphs`: the samples of each graph,
/// 0 to 1 of its scale, or none for a box without graphs.
fn render(rows: &[StatRow], graphs: Option<&[VecDeque<f32>; GRAPHS]>, pct: u32) -> Option<(Canvas, u32)> {
    let m = measures(pct);
    let (tops, graph_tops, height) = places(rows, graphs.is_some(), pct);
    let mut c = Canvas::new(m.width, height)?;
    let (line, shade) = (border(pct), shadow(pct));
    let (left, right) = (m.pad as i32, (m.width - m.pad) as i32);
    c.clear(theme::BG);
    c.stroke_border(line, height, theme::BORDER);
    c.top_gradient_bar(m.width, m.bar, theme::PINK, theme::VIOLET);
    for (row, &y) in rows.iter().zip(&tops) {
        match row {
            StatRow::Metric { label, value, color, bold, small } => {
                let px = if *small { m.small_face } else { m.face };
                let name = if *small { theme::MUTED } else { theme::LABEL };
                c.text(left, y as i32, label, Face::mono(px, false), name, shade);
                // A number too long for its row is cut, not drawn over the name.
                let room = right - left - c.text_width(label, Face::mono(px, false)) - c.text_width("  ", Face::mono(px, false));
                let value = c.fitted(value, Face::mono(px, *bold), room);
                c.text_right(right, y as i32, value, Face::mono(px, *bold), *color, shade);
            }
            StatRow::Divider => c.fill_rect(m.pad, y + m.divider_at, m.width - m.pad, y + m.divider_at + line, theme::DIVIDER),
        }
    }
    if let Some(history) = graphs {
        if let Some(&first) = graph_tops.first() {
            let at = first - m.divider + m.divider_at;
            c.fill_rect(m.pad, at, m.width - m.pad, at + line, theme::DIVIDER);
        }
        let (x0, x1) = (m.pad, m.width - m.pad);
        let across = x1 - x0;
        let face = Face::mono(text_px(9, pct), true);
        for (i, &top) in graph_tops.iter().enumerate() {
            c.fill_rect(x0, top, x1, top + m.graph, GRAPH_BG);
            let samples = &history[i];
            for dx in 0..across {
                // The newest on the right; the whole history across the graph, whatever its width.
                let back = ((across - 1 - dx) as usize * HISTORY) / across as usize;
                let Some(&value) = samples.len().checked_sub(1 + back).and_then(|k| samples.get(k)) else { continue };
                let high = (value.clamp(0.0, 1.0) * m.graph as f32).round() as u32;
                c.fill_rect(x0 + dx, top + m.graph - high, x0 + dx + 1, top + m.graph, GRAPH_COLOURS[i]);
            }
            // Its name in its corner, on a patch of the graph's ground: the bars under it are bright.
            let patch = c.text_width(GRAPH_NAMES[i], face).max(0) as u32 + 2 * line + 2;
            c.fill_rect(x0, top, (x0 + patch).min(x1), top + (face.px + 2 * line).min(m.graph), GRAPH_BG);
            c.text(x0 as i32 + 2, top as i32, GRAPH_NAMES[i], face, theme::TEXT, 0);
        }
    }
    Some((c, height))
}

/// The buffers of a box at a scale and format.
struct Buffers {
    format: DXGI_FORMAT,
    pct: u32,
    width: u32,
    height: u32,
    pitch: u32,
    uploads: Vec<(ID3D12Resource, *mut u8)>,
    card: ID3D12Resource,
    /// The upload written last.
    turn: usize,
    /// It is not in the card's buffer yet.
    fresh: bool,
    /// The height of the picture written last.
    drawn: u32,
}

// SAFETY: free-threaded resources, and memory only written under the presenter's lock.
unsafe impl Send for Buffers {}

impl Buffers {
    fn new(host: &Host, format: DXGI_FORMAT, pct: u32) -> Option<Buffers> {
        let (width, height) = (measures(pct).width, most_height(pct));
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
        Some(Buffers { format, pct, width, height, pitch, uploads, card: card?, turn: 0, fresh: false, drawn: 0 })
    }

    /// Writes the picture `canvas`, as wide as the buffers and no higher.
    fn write(&mut self, canvas: &Canvas) {
        if canvas.width != self.width || canvas.height > self.height {
            return;
        }
        let Some(picture) = canvas.pack(self.format, self.pitch as usize) else { return };
        self.drawn = canvas.height;
        self.turn = (self.turn + 1) % UPLOADS;
        // SAFETY: a mapped upload buffer of the picture's size or more, which the card read a second or more ago.
        unsafe { std::ptr::copy_nonoverlapping(picture.as_ptr(), self.uploads[self.turn].1, picture.len()) };
        self.fresh = true;
    }
}

/// The panel of a presenter.
pub(super) struct Panel {
    since: Instant,
    frames: u32,
    last: Instant,
    worst: f64,
    /// What this took since the last text.
    cost: Duration,
    before: Counters,
    /// The CPU times at the last text, and when.
    cpu_before: (Instant, (u64, u64, u64)),
    rows: Vec<StatRow>,
    graphs: Option<[VecDeque<f32>; GRAPHS]>,
    history: [VecDeque<f32>; GRAPHS],
    changed: bool,
    buffers: Option<Buffers>,
    /// The picture the buffers could not be made for: a change of it tries again.
    failed_at: Option<(DXGI_FORMAT, u32)>,
}

impl Panel {
    pub(super) fn new() -> Panel {
        let now = Instant::now();
        Panel {
            since: now,
            frames: 0,
            last: now,
            worst: 0.0,
            cost: Duration::ZERO,
            before: Counters::default(),
            cpu_before: (now, cpu_times()),
            rows: Vec::new(),
            graphs: None,
            history: Default::default(),
            changed: false,
            buffers: None,
            failed_at: None,
        }
    }

    /// A frame was presented; `line`: the counters go back to 0 right behind this call. (Not
    /// shown, it asks for the key's state and no more.)
    pub(super) fn frame(&mut self, line: bool) {
        if pressed() {
            shown().fetch_xor(true, Ordering::Relaxed);
        }
        if !shown().load(Ordering::Relaxed) {
            self.frames = 0;
            return;
        }
        let now = Instant::now();
        if self.frames == 0 && now - self.last > 2 * EVERY {
            // (Shown from here on.)
            (self.since, self.last, self.worst, self.before) = (now, now, 0.0, Counters::now());
            self.cpu_before = (now, cpu_times());
        }
        self.frames += 1;
        self.worst = self.worst.max((now - self.last).as_secs_f64() * 1e3);
        self.last = now;
        let elapsed = now - self.since;
        if elapsed < EVERY && !(line && elapsed * 2 >= EVERY) {
            return;
        }
        let Some(host) = super::host() else { return };
        let frames = f64::from(self.frames);
        let counters = Counters::now();
        let c = counters.since(self.before, frames);
        self.before = counters;
        let cpu = cpu_times();
        let cores = std::thread::available_parallelism().map_or(1.0, |n| n.get() as f64);
        let (cpu_game, cpu_pc) = cpu_percent(self.cpu_before.1, cpu, (now - self.cpu_before.0).as_secs_f64(), cores);
        self.cpu_before = (now, cpu);
        let (working, private) = crate::copystat::process_memory();
        let [budget, used, _, shared] = host.video_memory().unwrap_or_default();
        let (free, total) = pc_memory();
        let n = Numbers {
            ms: elapsed.as_secs_f64() * 1e3 / frames,
            worst: self.worst,
            cost: self.cost.as_secs_f64() * 1e6 / frames,
            c,
            shown_per: crate::fg::shown_per_frame(),
            cpu_game,
            cpu_pc,
            free,
            total,
            private,
            working,
            budget,
            used,
            shared,
            shaders: crate::pipeline::making() as u64,
            stalls: super::frametime::LAST.lock().ok().and_then(|last| *last),
        };
        let parts = Parts::now();
        self.rows = rows(&n, parts);
        let ratio = |a: f64, b: f64| if b > 0.0 { (a / b) as f32 } else { 0.0 };
        let samples = [
            ratio(1e3 / n.ms.max(0.001), 60.0),
            (cpu_game / 100.0) as f32,
            ratio(private as f64, total as f64),
            ratio(used as f64, budget as f64),
        ];
        for (history, sample) in self.history.iter_mut().zip(samples) {
            if history.len() == HISTORY {
                history.pop_front();
            }
            history.push_back(sample);
        }
        self.graphs = parts.graphs.then(|| self.history.clone());
        self.changed = true;
        (self.since, self.frames, self.worst) = (now, 0, 0.0);
        self.cost = now.elapsed();
    }

    /// Records the copy of the box onto `back`, a buffer of the swap chain of that size and
    /// format in the state to be copied into.
    pub(super) fn draw(&mut self, host: &Host, list: &HostList, back: &ID3D12Resource, (width, height): (u32, u32), format: DXGI_FORMAT) {
        if !shown().load(Ordering::Relaxed) || self.rows.is_empty() {
            return;
        }
        let pct = ui_scale(height);
        if self.failed_at == Some((format, pct)) {
            return;
        }
        let began = Instant::now();
        // Not the title's: the frame recorder leaves it out.
        let _ours = crate::replay::record::unrecorded();
        if self.buffers.as_ref().is_none_or(|b| (b.format, b.pct) != (format, pct)) {
            // (What the card may still read stays: a picture's size changes once or twice in a run.)
            std::mem::forget(self.buffers.take());
            self.buffers = Buffers::new(host, format, pct);
            self.failed_at = self.buffers.is_none().then_some((format, pct));
            self.changed = true;
        }
        let Some(buffers) = &mut self.buffers else { return };
        if std::mem::take(&mut self.changed)
            && let Some((canvas, _)) = render(&self.rows, self.graphs.as_ref(), pct)
        {
            buffers.write(&canvas);
        }
        if buffers.drawn == 0 {
            return;
        }
        let margin = measures(pct).margin;
        let (w, h) = (buffers.width.min(width.saturating_sub(margin)), buffers.drawn.min(height.saturating_sub(margin)));
        let x = if super::menu::hud_right() { width.saturating_sub(w + margin) } else { margin.min(width - w) };
        let y = margin.min(height - h);
        TAKEN.store(y + h, Ordering::Relaxed);
        let list = &list.list;
        // SAFETY: an open list and live resources; the box lies within both.
        unsafe {
            if std::mem::take(&mut buffers.fresh) {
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
        self.cost += began.elapsed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbers() -> Numbers {
        let mut c = [0.0; COUNTERS];
        (c[0], c[1], c[3], c[8], c[10]) = (40_000.0, 5_000.0, 20_000.0, 2.0, 6_000.0);
        Numbers { ms: 66.0, worst: 140.0, shown_per: 2, total: 32 << 30, free: 2 << 30, budget: 10 << 30, used: 9 << 30, c, ..Numbers::default() }
    }

    fn all() -> Parts {
        Parts { fps: true, gpu: true, submit: true, memory: true, cpu: true, stalls: true, graphs: true, cost: true }
    }

    #[test]
    fn counters_that_went_back_to_nothing_count_from_there() {
        let (mut a, mut b) = (Counters::default(), Counters::default());
        (a.0[0], b.0[0]) = (10, 30);
        (a.0[1], b.0[1]) = (50, 20);
        let c = b.since(a, 10.0);
        assert_eq!((c[0], c[1]), (2.0, 2.0));
    }

    /// A part turned off leaves its rows out; warnings show in their colours.
    #[test]
    fn the_parts_shown_are_those_asked_for() {
        let n = numbers();
        let labels = |rows: &[StatRow]| rows.iter().filter_map(|r| match r { StatRow::Metric { label, .. } => Some(*label), _ => None }).collect::<Vec<_>>();
        let every = rows(&n, all());
        for label in ["FPS", "SHOWN (FRAME GEN)", "GPU BUSY", "SUBMIT BUSY", "VRAM", "CPU GAME", "THIS PANEL"] {
            assert!(labels(&every).contains(&label), "{label}");
        }
        let none = rows(&n, Parts { fps: false, gpu: false, submit: false, memory: false, cpu: false, stalls: false, graphs: false, cost: false });
        assert_eq!(labels(&none), ["VICTORIA STATS"]);
        let colour = |label: &str| every.iter().find_map(|r| match r { StatRow::Metric { label: l, color, .. } if *l == label => Some(*color), _ => None });
        assert_eq!(colour("DROPPED"), Some(theme::CORAL));
        assert_eq!(colour("VRAM"), Some(theme::CORAL), "9 of 10 GB is past 85%");
        assert_eq!(colour("FREE RAM"), Some(theme::AMBER), "2 GB free");
        assert!(every.iter().filter(|r| **r == StatRow::Divider).count() >= 5, "a line between two parts");
        assert!(every.len() as u32 <= MOST_ROWS);
    }

    /// Every part's box draws and fits its buffers at every scale, graphs and all.
    #[test]
    fn the_box_draws_and_fits() {
        let mut history: [VecDeque<f32>; GRAPHS] = Default::default();
        for h in &mut history {
            h.extend((0..HISTORY).map(|i| i as f32 / HISTORY as f32));
        }
        for pct in [95, 117, 156, 234, 275] {
            let (canvas, height) = render(&rows(&numbers(), all()), Some(&history), pct).expect("a picture");
            assert_eq!((canvas.width, canvas.height), (measures(pct).width, height));
            assert!(height <= most_height(pct));
            let mut c = Canvas::new(8, 8).unwrap();
            let m = measures(pct);
            for row in rows(&numbers(), all()) {
                if let StatRow::Metric { label, small, .. } = row {
                    let px = if small { m.small_face } else { m.face };
                    assert!(c.text_width(label, Face::mono(px, false)) < (m.width - 2 * m.pad) as i32 * 3 / 4, "{pct} {label}");
                }
            }
        }
    }

    #[test]
    fn cpu_use_is_shared_over_the_cores() {
        // A second of the game on 2 of 8 cores, the PC a quarter idle.
        let (game, pc) = cpu_percent((0, 0, 0), (2 * 10_000_000, 2_000_000, 8_000_000), 1.0, 8.0);
        assert!((game - 25.0).abs() < 1e-9 && (pc - 75.0).abs() < 1e-9);
    }
}
