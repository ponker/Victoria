//! The performance HUD, in a corner of the output: `larp_overlay`'s modern
//! panels (ported from Vodka's launcher overlay and reskinned for Victoria).
//!
//! - [`Size::Compact`]: the FPS counter, the frame time, the 1 % low and a
//!   twelve-second graph of the frame times. While frame generation runs, the
//!   rate it puts out is the large figure and the title's own rate stands
//!   beside it ("displayed / real FPS"), with the generator and ratio as a
//!   badge.
//! - [`Size::Full`]: the stats panel: the same head, the graph with its
//!   axis, the 1 %, 0.1 % lows and the longest frame of the last minute,
//!   how busy the card is and what a frame copies, the process's and the
//!   PC's CPU use, RAM, the card's memory (used, target, Windows' budget,
//!   and the pool breakdown from `crate::hostmem`), the memory shared with
//!   the card and the host pipelines made, being made and queued.
//! - [`Size::Off`]: hidden.
//!
//! F9 (`larp_hle`'s gameinput) cycles Off -> Compact -> Full -> Off; F3
//! switches between the FPS counter (Compact) and the stats (Full), and
//! shows the FPS counter when hidden. Shown from the start with
//! `LARP_PERF_OVERLAY` (`mini`/`small` -> Compact, `1`/`medium`/`full` ->
//! Full, `0`/`off`/blank -> Off).
//!
//! Hidden, a present reads one atomic here. Shown, each of the title's
//! frames at the host's present notes its time ([`frame`]) and every
//! 250 ms a snapshot of the frame times is staged for a sampler thread,
//! which queries the system (card, memory, CPU, pipelines) and hands the
//! view to the overlay worker to draw (`overlay::show_perf_view`). No lock
//! of the submission path is taken.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::time::Instant;

use larp_overlay::perf::{Cpu, Lows, Pipelines};

pub use larp_overlay::Vram;

/// The panel's size: off, the FPS counter (compact), or the stats (full).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Off = 0,
    Compact = 1,
    Full = 2,
}

impl Size {
    pub fn of(n: u32) -> Size {
        match n % 3 {
            1 => Size::Compact,
            2 => Size::Full,
            _ => Size::Off,
        }
    }
}

/// Presses of F9 so far (`Size::of(TOGGLES)` cycles Off -> Compact -> Full ->
/// Off); [`UNREAD`] until the environment was read. The size settings
/// (`LARP_PERF_OVERLAY`, F9, F3, the menu) go through this, all under the
/// sampler's lock.
static TOGGLES: AtomicU32 = AtomicU32::new(UNREAD);
const UNREAD: u32 = u32::MAX;

/// The start size named by a `LARP_PERF_OVERLAY` value.
fn start_size(value: &str) -> Size {
    match value.trim().to_ascii_lowercase().as_str() {
        "" | "0" | "off" => Size::Off,
        "mini" | "small" | "simple" | "compact" => Size::Compact,
        _ => Size::Full,
    }
}

/// [`TOGGLES`], read from the environment the first time.
fn toggles() -> u32 {
    let t = TOGGLES.load(Ordering::Acquire);
    if t != UNREAD {
        return t;
    }
    let start = start_size(&std::env::var("LARP_PERF_OVERLAY").unwrap_or_default());
    let _ = TOGGLES.compare_exchange(UNREAD, start as u32, Ordering::AcqRel, Ordering::Acquire);
    TOGGLES.load(Ordering::Acquire)
}

/// The panel's size now.
pub fn size() -> Size {
    Size::of(toggles())
}

/// Whether a performance panel shows (compact or full).
pub fn panel_open() -> bool {
    size() != Size::Off
}

/// Whether F9 is held, as last seen.
static HELD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether F3 is held, as last seen.
static HELD_F3: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// F9 seen held or not (by the title's input or by [`poll_key`]): a press
/// shows the next size (Off -> Compact -> Full -> Off).
pub fn key(held: bool) {
    if HELD.swap(held, Ordering::AcqRel) != held && held {
        toggle();
    }
}

/// F3 seen held or not (by the title's input or by [`poll_key`]): a press
/// switches between the stats and the FPS counter, and shows the FPS
/// counter when hidden.
pub fn key_f3(held: bool) {
    if HELD_F3.swap(held, Ordering::AcqRel) != held && held {
        stats_key();
    }
}

/// F9 read while the game's window has the focus, at most every
/// [`POLL_EVERY_MS`]: the title does not poll its input at every moment (at
/// the start, while it loads), and a press then was lost. (A press is held
/// for longer than that, and the queries are system calls: not made at each
/// present.)
fn poll_key() {
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64 + 1;
    let last = LAST.load(Ordering::Relaxed);
    if last != 0 && now - last < POLL_EVERY_MS {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    if in_front() {
        // SAFETY: plain queries of the keys' states.
        let (f9, f3) = unsafe { (GetAsyncKeyState(0x78), GetAsyncKeyState(0x72)) };
        key(f9 as u16 & 0x8000 != 0);
        key_f3(f3 as u16 & 0x8000 != 0);
    }
}

/// Whether the foreground window is one of ours.
pub(crate) fn in_front() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0u32;
    // SAFETY: plain queries of the foreground window.
    unsafe {
        let window = GetForegroundWindow();
        !window.is_invalid() && GetWindowThreadProcessId(window, Some(&mut pid)) != 0 && pid == std::process::id()
    }
}

/// The time between two readings of F9 and F3 by [`poll_key`].
const POLL_EVERY_MS: u64 = 50;

/// Sets the size to `size` under the sampler's lock: `toggles` is the new
/// value of [`TOGGLES`], and a panel being made as it changes is not shown
/// after.
fn set_size_locked(size: Size) -> u32 {
    let mut held = sampler::lock();
    toggles();
    TOGGLES.store(size as u32, Ordering::Release);
    let mut next = held.take();
    match size {
        Size::Off => {
            sampler::clear();
            super::hide_corner();
        }
        Size::Compact | Size::Full => {
            // Preserve collected frame history when switching Compact <-> Full
            // and force an immediate redraw on the next frame.
            let now = Instant::now();
            match next.as_mut() {
                Some(s) => s.switch_session(size as u32, now),
                None => next = Some(sampler::Sampler::new(size as u32, now)),
            }
            *held = next;
        }
    }
    size as u32
}

/// The next size: compact, full, off, and compact again (F9).
pub fn toggle() {
    let next = Size::of(toggles().wrapping_add(1));
    set_size_locked(next);
}

/// The size F3 switches to: the other of the two panels, and the FPS
/// counter when hidden.
fn stats_target(now: Size) -> Size {
    match now {
        Size::Off | Size::Full => Size::Compact,
        Size::Compact => Size::Full,
    }
}

/// Switches between the stats and the FPS counter, showing the FPS counter
/// when hidden (F3).
pub fn stats_key() {
    let next = stats_target(size());
    set_size_locked(next);
}

/// Shows the panel at `size` from now on (the settings menu): as F9 would
/// after enough presses.
pub fn set_size(size: Size) {
    let _ = set_size_locked(size);
}

/// Frame generation now: frames shown for each of the title's (0: off), its
/// name, and whether it is AMD's FidelityFX path (one added to each).
pub(super) fn generation() -> (u32, &'static str, bool) {
    if crate::slfg::live() {
        let n = crate::slfg::shown_per_frame();
        return if n > 1 { (n, "DLSS", false) } else { (0, "", false) };
    }
    match crate::dlssfg::running() {
        Some(g) => (
            crate::dlssfg::generated_each() + 1,
            g.name(),
            matches!(g, crate::dlssfg::Generator::Fsr | crate::dlssfg::Generator::Ditto),
        ),
        None => (0, "", false),
    }
}

/// Swap chain presents so far, on either path (the title's frames, and
/// frame generation's own with them).
static PRESENTS: AtomicU64 = AtomicU64::new(0);

/// A swap chain present was made.
pub(crate) fn presented() {
    PRESENTS.fetch_add(1, Ordering::Relaxed);
}

/// Additional swap chain presents made by a frame generator (such as
/// Streamline DLSS-G) on top of the title's own present.
pub(crate) fn presented_more(count: u64) {
    if count > 0 {
        PRESENTS.fetch_add(count, Ordering::Relaxed);
    }
}

/// The presents counted so far.
#[cfg(test)]
pub(crate) fn presents() -> u64 {
    PRESENTS.load(Ordering::Relaxed)
}

/// The frame line's figures of its last second, as f32 bits (NaN before
/// the first): the card's busy share in percent (NaN too while it is not
/// known), and the megabytes of title memory a frame copied.
static BUSY: AtomicU32 = AtomicU32::new(u32::MAX);
static COPIED: AtomicU32 = AtomicU32::new(u32::MAX);

/// The frame line's figures of the second just counted (`host`'s meter).
pub(crate) fn second(busy_percent: Option<f64>, copied_mb: f64) {
    BUSY.store((busy_percent.unwrap_or(f64::NAN) as f32).to_bits(), Ordering::Relaxed);
    COPIED.store((copied_mb as f32).to_bits(), Ordering::Relaxed);
}

/// The card's busy share of the last second, percent; `None` before the
/// first.
fn gpu_busy() -> Option<f32> {
    Some(f32::from_bits(BUSY.load(Ordering::Relaxed))).filter(|b| b.is_finite())
}

/// The megabytes of title memory a frame copied, last second; `None`
/// before the first.
fn copied_mb() -> Option<f32> {
    Some(f32::from_bits(COPIED.load(Ordering::Relaxed))).filter(|c| c.is_finite())
}

pub(crate) use sampler::frame;

/// Frame times (ms) for the 1 % low, 0.1 % low, and longest frame. Uses
/// `select_nth_unstable_by` for the mean duration of the slowest fraction.
fn frame_lows(times: impl ExactSizeIterator<Item = f32>) -> Option<Lows> {
    let count = times.len();
    if count < 100 {
        return None;
    }
    let mut samples: Vec<_> = times.collect();
    let one = count.div_ceil(100);
    let tenth = count.div_ceil(1000);
    let descending = |a: &f32, b: &f32| b.total_cmp(a);
    samples.select_nth_unstable_by(one - 1, descending);
    let tail = &mut samples[..one];
    tail.sort_unstable_by(descending);
    Some(Lows {
        one_percent_ms: tail.iter().sum::<f32>() / one as f32,
        tenth_percent_ms: tail[..tenth].iter().sum::<f32>() / tenth as f32,
        longest_ms: tail[0],
    })
}

/// The card's memory in use, the target the layer aims to stay under
/// (`crate::cardmem`) and the budget, with the pool breakdown under it.
fn vram([budget, used, ..]: [u64; 4]) -> Vram {
    Vram {
        used,
        target: crate::cardmem::figures().map(|f| f.target()),
        budget,
        pools: pools(&crate::hostmem::now(), used),
    }
}

/// Keep up to six entries, including all omitted bytes in one share.
/// DXGI and the allocator are sampled separately, so either total can lead.
fn pools(account: &crate::hostmem::Account, used: u64) -> Vec<larp_overlay::Pool> {
    use crate::hostmem::{Place, Pool};

    const LIMIT: usize = 6;
    const MIN_BYTES: u64 = (1u64 << 30).div_ceil(10);
    let mut other = used.max(account.total(Place::Card));
    let mut entries: Vec<larp_overlay::Pool> = Vec::with_capacity(LIMIT);
    for (pool, bytes) in account.largest(Place::Card) {
        if bytes < MIN_BYTES || entries.len() == LIMIT {
            break;
        }
        let name = match pool {
            Pool::Streamed => "Streamed",
            Pool::Textures => "Textures",
            Pool::Geometry => "Geometry",
            Pool::RayTracing => "Ray tracing",
            Pool::Copies => "Copies",
            Pool::Bind => "Bindings",
            Pool::FrameGen => "Frame generation",
            Pool::Sharpen => "Sharpening",
            Pool::RayReconstruction => "Ray Reconstruction",
            Pool::Upload => "Upload",
            Pool::ReadBack => "Readback",
            Pool::FedHeap | Pool::Diagnostics | Pool::AliasPool => continue,
        };
        entries.push(larp_overlay::Pool { name: name.into(), bytes });
        other = other.saturating_sub(bytes);
    }
    if other > 0 {
        if entries.len() == LIMIT {
            other += entries.pop().map_or(0, |p| p.bytes);
        }
        let at = entries.partition_point(|p| p.bytes >= other);
        entries.insert(at, larp_overlay::Pool { name: "Other".into(), bytes: other });
    }
    entries
}

/// Thread IDs and kernel + user times from a Windows x64 SystemProcessInformation snapshot.
#[cfg(any(test, all(windows, target_arch = "x86_64")))]
fn process_threads(mut buf: &[u8], me: u32) -> Vec<(u32, u64)> {
    const HEADER: usize = 0x100;
    const THREAD: usize = 0x50;
    while buf.len() >= HEADER {
        let next = u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize;
        let end = if next == 0 { buf.len() } else { next };
        if !(HEADER..=buf.len()).contains(&end) {
            break;
        }
        // UniqueProcessId is at +0x50. +0x68 is the process key.
        let pid = u64::from_le_bytes(buf[0x50..0x58].try_into().unwrap());
        if pid == u64::from(me) {
            let count = u32::from_le_bytes(buf[4..8].try_into().unwrap()) as usize;
            let mut out = Vec::with_capacity(count.min((end - HEADER) / THREAD));
            for thread in buf[HEADER..end].chunks_exact(THREAD).take(count) {
                let tid = u64::from_le_bytes(thread[0x30..0x38].try_into().unwrap()) as u32;
                if tid != 0 {
                    let kernel = i64::from_le_bytes(thread[..8].try_into().unwrap()).max(0) as u64;
                    let user = i64::from_le_bytes(thread[8..16].try_into().unwrap()).max(0) as u64;
                    out.push((tid, kernel + user));
                }
            }
            return out;
        }
        buf = &buf[end..];
    }
    Vec::new()
}

/// CPU use over the last second or more: this process's and the whole PC's,
/// in percent of all the PC's logical processors, and the busiest thread of
/// this process, in percent of one processor (near 100% that thread is what
/// holds the frame rate back). `None` until two readings a second apart.
/// The thread percentage needs at least one thread common to both readings.
/// Called on the sampler thread only, once per panel.
fn cpu_percent() -> Option<Cpu> {
    use std::sync::Mutex;

    /// One reading: when, this process's kernel + user time, and the PC's
    /// idle and kernel + user time (all in 100 ns units).
    #[derive(Clone, Copy)]
    struct Reading {
        at: Instant,
        process: u64,
        idle: u64,
        total: u64,
    }
    /// The last reading, the figures of the last full second, and each
    /// thread's kernel + user time at the last reading.
    static LAST: Mutex<(Option<Reading>, Option<Cpu>, Vec<(u32, u64)>)> =
        Mutex::new((None, None, Vec::new()));

    /// Each thread of this process: its id and kernel + user time (100 ns
    /// units). Uses `NtQuerySystemInformation(SystemProcessInformation)`
    /// directly instead of `CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD)` so
    /// it avoids mapping and unmapping a kernel section and ~100 OpenThread
    /// syscalls every second while the panel is open.
    #[cfg(all(windows, target_arch = "x86_64"))]
    fn threads() -> Vec<(u32, u64)> {
        use std::ffi::c_void;
        use windows_sys::Win32::System::Threading::GetCurrentProcessId;

        #[link(name = "ntdll", kind = "raw-dylib")]
        unsafe extern "system" {
            fn NtQuerySystemInformation(
                class: u32,
                info: *mut c_void,
                len: u32,
                ret_len: *mut u32,
            ) -> i32;
        }

        const SYSTEM_PROCESS_INFORMATION: u32 = 5;
        const STATUS_INFO_LENGTH_MISMATCH: i32 = -1073741820; // 0xC0000004
        static BUF: Mutex<Vec<u8>> = Mutex::new(Vec::new());
        let mut buf = BUF.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if buf.len() < 256 * 1024 {
            buf.resize(256 * 1024, 0);
        }
        let mut ret_len = 0u32;
        for _ in 0..4 {
            // SAFETY: querying SystemProcessInformation into a reusable buffer.
            let st = unsafe {
                NtQuerySystemInformation(
                    SYSTEM_PROCESS_INFORMATION,
                    buf.as_mut_ptr().cast(),
                    buf.len() as u32,
                    &mut ret_len,
                )
            };
            if st >= 0 {
                let end = (ret_len as usize).min(buf.len());
                // SAFETY: plain process ID query.
                let me = unsafe { GetCurrentProcessId() };
                return process_threads(&buf[..end], me);
            }
            if st == STATUS_INFO_LENGTH_MISMATCH {
                let next_len = (ret_len as usize).max(buf.len() * 2).min(32 * 1024 * 1024);
                buf.resize(next_len, 0);
            } else {
                break;
            }
        }
        Vec::new()
    }
    #[cfg(not(all(windows, target_arch = "x86_64")))]
    fn threads() -> Vec<(u32, u64)> {
        Vec::new()
    }

    #[cfg(windows)]
    fn read() -> Option<Reading> {
        use windows_sys::Win32::Foundation::FILETIME;
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes, GetSystemTimes};
        let ticks = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let (mut idle, mut sys_kernel, mut sys_user) = (zero, zero, zero);
        // SAFETY: plain queries filling the FILETIMEs given.
        let ok = unsafe {
            GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) != 0
                && GetSystemTimes(&mut idle, &mut sys_kernel, &mut sys_user) != 0
        };
        // The PC's kernel time includes its idle time.
        ok.then(|| Reading {
            at: Instant::now(),
            process: ticks(kernel) + ticks(user),
            idle: ticks(idle),
            total: ticks(sys_kernel) + ticks(sys_user),
        })
    }
    #[cfg(not(windows))]
    fn read() -> Option<Reading> {
        None
    }

    let mut last = LAST.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let now = read()?;
    match last.0 {
        Some(before) if now.at.duration_since(before.at).as_secs_f32() >= 1.0 => {
            let total = now.total.saturating_sub(before.total);
            let wall = now.at.duration_since(before.at).as_secs_f64() * 1e7;
            let threads = threads();
            if total > 0 && wall > 0.0 {
                let busy = total.saturating_sub(now.idle.saturating_sub(before.idle));
                let process = now.process.saturating_sub(before.process);
                let pct = |part: u64| (part as f64 * 100.0 / total as f64).clamp(0.0, 100.0) as f32;
                let busiest = threads
                    .iter()
                    .filter_map(|&(id, t)| last.2.iter().find(|p| p.0 == id).map(|p| t.saturating_sub(p.1)))
                    .max();
                let one_core = busiest.map(|t| (t as f64 * 100.0 / wall).clamp(0.0, 100.0) as f32);
                last.1 = Some(Cpu { own: pct(process), pc: pct(busy), busiest_thread: one_core });
            }
            last.0 = Some(now);
            last.2 = threads;
        }
        Some(_) => {}
        None => {
            last.0 = Some(now);
            last.2 = threads();
        }
    }
    last.1
}

fn physical_ram() -> Option<u64> {
    crate::host::physical_memory().map(|m| m.total_bytes)
}

fn pipelines([made, loaded, making, waiting]: [u64; 4]) -> Pipelines {
    // Waiting includes the pipelines being made.
    Pipelines { ready: made + loaded, making, queued: waiting.saturating_sub(making) }
}

/// What a frame generation backend is called on the badge: the title's own
/// generators as the runtime names them, Streamline's as "DLSS", FidelityFX's
/// as "FSR" (and "DittoSR" stays).
fn backend_name(name: &str, amd: bool) -> &str {
    match (name, amd) {
        ("", _) => "",
        ("DittoSR", _) => name,
        (_, true) => "FSR",
        (_, false) => name,
    }
}

/// The badge's name for a `generation()` result: Streamline's generator is
/// reported back as DLSS, the rest as [`backend_name`] has them.
fn badge_name(name: &str, amd: bool) -> &str {
    if name == "Streamline" { "DLSS" } else { backend_name(name, amd) }
}

mod sampler {
    use std::collections::VecDeque;
    use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
    use std::time::{Duration, Instant};

    use larp_overlay::perf::{FrameGeneration, Full};
    use larp_overlay::PerfView;

    use super::{Ordering, PRESENTS, Size, TOGGLES, badge_name, toggles};

    const GRAPH_OVER_MS: f64 = 12_000.0;
    const GRAPH_MAX: usize = 3072;
    /// How often the panel is made anew.
    const REFRESH: Duration = Duration::from_millis(250);
    /// The frames the rate and the time are of: the last second's.
    const RATE_OVER_MS: f32 = 1000.0;
    /// The frames the lows and the longest frame are of: the last minute's.
    const LOWS_OVER_MS: f64 = 60_000.0;
    /// The samples of the presents' count the presented rate is over (the
    /// last second's, at [`REFRESH`]).
    const PRESENT_SAMPLES: usize = 5;

    /// What the panel is made from, kept while it shows.
    pub(super) struct Sampler {
        /// The [`TOGGLES`] it was started at: shown again, it starts anew.
        toggles: u32,
        last: Instant,
        /// The last twelve seconds of frame times, capped for uncapped menus.
        times: VecDeque<f32>,
        times_ms: f64,
        /// The times of the last [`LOWS_OVER_MS`] of frames, oldest first,
        /// and their sum.
        minute: VecDeque<f32>,
        minute_ms: f64,
        refreshed: Option<Instant>,
        /// The presents' count at the last refreshes, oldest first.
        presents: VecDeque<(Instant, u64)>,
    }

    impl Sampler {
        pub(super) fn new(toggles: u32, now: Instant) -> Self {
            Self {
                toggles,
                last: now,
                times: VecDeque::with_capacity(GRAPH_MAX + 1),
                times_ms: 0.0,
                minute: VecDeque::new(),
                minute_ms: 0.0,
                refreshed: None,
                presents: VecDeque::with_capacity(PRESENT_SAMPLES + 1),
            }
        }

        fn record(&mut self, ms: f32) {
            self.times.push_back(ms);
            self.times_ms += f64::from(ms);
            // Keep the frame straddling the start of each window.
            while self.times.len() > GRAPH_MAX
                || (self.times.len() > 1 && self.times_ms - f64::from(self.times[0]) >= GRAPH_OVER_MS)
            {
                self.times_ms -= f64::from(self.times.pop_front().unwrap_or(0.0));
            }
            self.minute.push_back(ms);
            self.minute_ms += f64::from(ms);
            while self.minute.len() > 1 && self.minute_ms - f64::from(self.minute[0]) >= LOWS_OVER_MS {
                self.minute_ms -= f64::from(self.minute.pop_front().unwrap_or(0.0));
            }
        }

        pub(super) fn switch_session(&mut self, toggles: u32, now: Instant) {
            self.toggles = toggles;
            self.last = now;
            // Force refresh on the very next present without discarding samples.
            self.refreshed = Some(now.checked_sub(REFRESH).unwrap_or(now));
        }

        /// Copies into previously used buffers when the worker has returned them.
        fn copy_from(&mut self, from: &Self) {
            self.toggles = from.toggles;
            self.last = from.last;
            self.times_ms = from.times_ms;
            self.minute_ms = from.minute_ms;
            self.refreshed = from.refreshed;
            self.times.clone_from(&from.times);
            self.minute.clone_from(&from.minute);
            self.presents.clone_from(&from.presents);
        }
    }

    static SAMPLER: Mutex<Option<Sampler>> = Mutex::new(None);

    pub(super) fn lock() -> MutexGuard<'static, Option<Sampler>> {
        SAMPLER.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Coalesce pending snapshots and reuse the previous one's buffers.
    #[derive(Default)]
    struct Work {
        pending: Option<Sampler>,
        spare: Option<Sampler>,
    }

    static WORK: Mutex<Work> = Mutex::new(Work { pending: None, spare: None });
    static WAKE: Condvar = Condvar::new();

    fn start_worker() -> bool {
        static WORKER: OnceLock<bool> = OnceLock::new();
        *WORKER.get_or_init(|| {
            match std::thread::Builder::new().name("larp-perf-overlay".into()).spawn(sample_panels) {
                Ok(_) => true,
                Err(error) => {
                    tracing::warn!(%error, "performance overlay: falling back to sampling on present");
                    false
                }
            }
        })
    }

    pub(super) fn clear() {
        *WORK.lock().unwrap_or_else(|e| e.into_inner()) = Work::default();
    }

    fn stage(sampler: &Sampler) {
        let mut work = WORK.lock().unwrap_or_else(|e| e.into_inner());
        let mut figures = work
            .pending
            .take()
            .or_else(|| work.spare.take())
            .unwrap_or_else(|| Sampler::new(sampler.toggles, sampler.last));
        figures.copy_from(sampler);
        work.pending = Some(figures);
        WAKE.notify_one();
    }

    fn sample_panels() {
        loop {
            let figures = {
                let work = WORK.lock().unwrap_or_else(|e| e.into_inner());
                let mut work = WAKE.wait_while(work, |w| w.pending.is_none()).unwrap_or_else(|e| e.into_inner());
                work.pending.take().expect("waited for a snapshot")
            };
            let result = std::panic::catch_unwind(|| figures.view());
            // Serialize publication with clear() so a slow query cannot
            // reopen the panel after it was hidden or switched sessions.
            let mut work = WORK.lock().unwrap_or_else(|e| e.into_inner());
            if figures.toggles == TOGGLES.load(Ordering::Acquire) {
                match result {
                    Ok(view) => super::super::show_perf(view),
                    Err(_) => tracing::warn!("performance overlay: sampling panicked"),
                }
                work.spare = Some(figures);
            }
        }
    }

    /// One of the title's frames reached the host's present (on either
    /// path). Hidden, this is one atomic read.
    pub(crate) fn frame() {
        super::poll_key();
        if Size::of(toggles()) == Size::Off {
            return;
        }
        let mut held = lock();
        let t = TOGGLES.load(Ordering::Acquire);
        if Size::of(t) == Size::Off {
            return;
        }
        let now = Instant::now();
        if held.as_ref().is_none_or(|s| s.toggles != t) {
            let mut s = held.take().unwrap_or_else(|| Sampler::new(t, now));
            s.switch_session(t, now);
            *held = Some(s);
        }
        let s = held.as_mut().expect("made above");
        if s.refreshed.is_some() {
            let ms = now.duration_since(s.last).as_secs_f32() * 1000.0;
            s.record(ms);
        }
        s.last = now;
        if s.refreshed.is_some_and(|at| now.duration_since(at) < REFRESH) {
            return;
        }
        s.refreshed = Some(now);
        s.presents.push_back((now, PRESENTS.load(Ordering::Relaxed)));
        if s.presents.len() > PRESENT_SAMPLES {
            s.presents.pop_front();
        }
        if start_worker() {
            stage(s);
        } else {
            super::super::show_perf(s.view());
        }
    }

    /// Frame generation as the panel sees it, from the counters the layer
    /// already keeps (no SDK call): frames generated to each of the title's,
    /// and its name on the badge. A generator that generates nothing each
    /// frame shows no badge, whatever its state.
    #[derive(Clone, Copy, Default)]
    struct FrameGen {
        each: u32,
        backend: &'static str,
    }

    impl FrameGen {
        fn now() -> Self {
            // `generation` counts the title's own frame among the frames
            // shown for each of its frames (0: off): one more than the frames
            // generated.
            let (each, name, amd) = super::generation();
            Self { each: each.saturating_sub(1), backend: badge_name(name, amd) }
        }

        fn on(self) -> bool {
            self.each > 0
        }
    }

    /// The estimated ratio under which frame generation counts as paused:
    /// DLSS-G can stand aside frame by frame (no inputs, no camera, a plain
    /// frame, no Reflex frame) while its count and generator stay set, and
    /// then the swap chain shows only the title's own frames. Real ratios
    /// are 2 or more; a window paused for part of the time still shows its
    /// share.
    const FG_PAUSED_BELOW: f64 = 1.1;

    /// Adapted from recompdev/tequila v0.3.0 (49973e7, GPL-3.0).
    fn frame_generation(backend: &str, presented: f64, title: f64) -> Option<FrameGeneration> {
        if !(title.is_finite() && presented.is_finite() && title > 0.0 && presented > 0.0) {
            return None;
        }
        let ratio = presented / title;
        (ratio >= FG_PAUSED_BELOW).then(|| FrameGeneration {
            backend: backend.into(),
            ratio: ratio.min(9.9) as f32,
            fps: presented.min(9999.0) as f32,
        })
    }

    impl Sampler {
        /// The headline's one-second rate is independent of the graph cap.
        fn rate(&self) -> Option<(f64, f32)> {
            let (mut n, mut sum) = (0u32, 0.0f32);
            for &ms in self.minute.iter().rev() {
                if sum >= RATE_OVER_MS {
                    break;
                }
                (n, sum) = (n + 1, sum + ms);
            }
            (sum > 0.0).then(|| (f64::from(n) * 1000.0 / f64::from(sum), sum / n as f32))
        }

        fn generated(&self, fg: FrameGen, title: f64) -> Option<FrameGeneration> {
            let &(t0, c0) = self.presents.front()?;
            let &(t1, c1) = self.presents.back()?;
            if !fg.on() || t1 <= t0 {
                return None;
            }
            let rate = c1.saturating_sub(c0) as f64 / t1.duration_since(t0).as_secs_f64();
            frame_generation(fg.backend, rate, title)
        }

        pub(super) fn view(&self) -> PerfView {
            self.view_with(FrameGen::now())
        }

        fn view_with(&self, fg: FrameGen) -> PerfView {
            let full = Size::of(self.toggles) == Size::Full;
            let rate = self.rate();
            PerfView {
                version: super::super::version().into(),
                fps: rate.map(|(fps, _)| fps as f32),
                frame_ms: rate.map(|(_, ms)| ms),
                frames_ms: self.times.iter().copied().collect(),
                frame_generation: rate.and_then(|(fps, _)| self.generated(fg, fps)),
                render: None,
                lows: super::frame_lows(self.minute.iter().copied()),
                limiter: None,
                full: full.then(|| Box::new(self.full())),
            }
        }

        fn full(&self) -> Full {
            let groups = crate::host::host().and_then(|h| h.video_memory_groups());
            Full {
                gpu_percent: super::gpu_busy(),
                copied_mb: super::copied_mb(),
                cpu: super::cpu_percent(),
                ram: crate::host::private_resident(),
                ram_total: super::physical_ram().unwrap_or(0),
                vram: groups.map(|[local, _]| super::vram(local)),
                shared: groups.and_then(|[_, [budget, used, ..]]| (used >= 1 << 29).then_some((used, budget))),
                frame_warp: None,
                pipelines: super::pipelines(crate::pipeline::host_counts()),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use super::super::{backend_name, badge_name};
        use crate::hostmem::{Account, POOLS, Pool};
        use larp_overlay::perf::Lows;

        #[test]
        fn graph_retains_twelve_seconds_across_rates_and_snapshots() {
            for fps in [60usize, 120] {
                let mut s = Sampler::new(Size::Compact as u32, Instant::now());
                s.record(41.7);
                for _ in 0..14 * fps {
                    s.record(1000.0 / fps as f32);
                }
                assert!(s.times.len().abs_diff(12 * fps) <= 1);
                assert!(s.times_ms >= GRAPH_OVER_MS && s.times_ms - f64::from(s.times[0]) < GRAPH_OVER_MS);
                assert!(!s.times.contains(&41.7));
                assert_eq!(s.minute.front(), Some(&41.7));
                let mut snapshot = Sampler::new(0, s.last);
                snapshot.copy_from(&s);
                assert_eq!(snapshot.times_ms, s.times_ms);
                assert_eq!(s.times, snapshot.view().frames_ms);
            }
        }

        #[test]
        fn graph_caps_fast_frames_and_keeps_a_single_long_stall() {
            let mut s = Sampler::new(Size::Compact as u32, Instant::now());
            s.record(9.0);
            for _ in 0..GRAPH_MAX {
                s.record(1.0);
            }
            assert_eq!(s.times.len(), GRAPH_MAX);
            assert_eq!(s.times_ms, GRAPH_MAX as f64);
            s.record(13_000.0);
            assert_eq!(s.times, [13_000.0]);
            assert_eq!(s.times_ms, 13_000.0);
            assert_eq!(s.minute.len(), GRAPH_MAX + 2);
        }

        #[test]
        fn windows_recover_after_an_overnight_suspend() {
            let mut s = Sampler::new(Size::Compact as u32, Instant::now());
            s.record(16.5);
            s.record(12.0 * 60.0 * 60.0 * 1000.0);
            // At 12 hours, adding 12.5 ms to an f32 total loses 0.5 ms per frame.
            for _ in 0..4_800 {
                s.record(12.5);
            }
            assert_eq!(s.times.len(), 960);
            assert_eq!(s.times_ms, GRAPH_OVER_MS);
            assert_eq!(s.minute.len(), 4_800);
            assert_eq!(s.minute_ms, LOWS_OVER_MS);
        }

        #[test]
        fn headline_uses_a_second_independently_of_the_graph() {
            let mut s = Sampler::new(Size::Compact as u32, Instant::now());
            let view = s.view_with(FrameGen::default());
            assert_eq!((view.fps, view.frame_ms, view.lows), (None, None, None));
            s.minute.extend([20.0, 30.0]);
            let view = s.view_with(FrameGen::default());
            assert_eq!((view.fps, view.frame_ms), (Some(40.0), Some(25.0)));

            // The outlier before this second affects the lows but not the rate.
            s.minute = VecDeque::from([100.0]);
            s.minute.extend([10.0; 40]);
            s.minute.extend([5.0; 120]);
            let view = s.view_with(FrameGen::default());
            assert_eq!((view.fps, view.frame_ms), (Some(160.0), Some(6.25)));
            assert_eq!(view.lows, Some(Lows { one_percent_ms: 55.0, tenth_percent_ms: 100.0, longest_ms: 100.0 }));
            assert!(view.full.is_none());

            s.times.extend((1..=120).map(|n| n as f32));
            let compact = s.view_with(FrameGen::default());
            assert_eq!(compact.frames_ms, (1..=120).map(|n| n as f32).collect::<Vec<_>>());
            s.switch_session(Size::Full as u32, s.last);
            let expanded = s.view_with(FrameGen::default());
            assert!(expanded.full.is_some());
            assert_eq!(expanded.lows, view.lows);
            assert_eq!(expanded.frames_ms, compact.frames_ms);
        }

        #[test]
        fn both_sizes_estimate_generation_from_presents_and_keep_game_lows() {
            let at = Instant::now();
            let off = FrameGen::default();
            // `each`: frames generated per title frame; `backend`: the badge name.
            let dlss = FrameGen { each: 1, backend: "DLSS" };
            let fsr = FrameGen { each: 1, backend: "FSR" };
            let unnamed = FrameGen { each: 1, backend: "" };
            for size in [Size::Compact, Size::Full] {
                let mut s = Sampler::new(size as u32, at);
                s.minute.extend([10.0; 100]);
                s.presents.push_back((at, 1000));
                assert!(s.view_with(dlss).frame_generation.is_none());
                s.presents.push_back((at + Duration::from_secs(1), 1200));
                let plain = s.view_with(off);
                assert!(plain.frame_generation.is_none());
                assert!(s.view_with(FrameGen { each: 0, ..dlss }).frame_generation.is_none());
                for fg in [dlss, fsr, unnamed] {
                    let view = s.view_with(fg);
                    assert_eq!(view.lows, plain.lows);
                    assert_eq!(view.fps, Some(100.0));
                    assert_eq!(view.frame_generation, Some(FrameGeneration {
                        backend: fg.backend.into(),
                        fps: 200.0,
                        ratio: 2.0,
                    }));
                }
                // Two frames generated to each of the title's: 3x.
                s.presents[1].1 = 1300;
                assert_eq!(s.view_with(FrameGen { each: 2, backend: "DLSS" }).frame_generation, Some(FrameGeneration {
                    backend: "DLSS".into(),
                    fps: 300.0,
                    ratio: 3.0,
                }));
                // With 100 presents (one per title frame) generation is paused.
                s.presents[1].1 = 1100;
                let paused = s.view_with(dlss);
                assert_eq!(paused.lows, plain.lows);
                assert!(paused.frame_generation.is_none());
            }
        }

        #[test]
        fn generation_omits_paused_and_invalid_windows_and_bounds_outliers() {
            let estimate = |shown, game| frame_generation("DLSS", shown, game).map(|fg| (fg.ratio, fg.fps));
            for (shown, game) in [(109.0, 100.0), (1.0, 0.0), (0.0, 1.0), (f64::NAN, 1.0), (1.0, f64::INFINITY)] {
                assert_eq!(estimate(shown, game), None);
            }
            assert_eq!(estimate(110.0, 100.0), Some((1.1, 110.0)));
            assert_eq!(estimate(1e9, 1e-3), Some((9.9, 9999.0)));
        }

        #[test]
        fn backend_names_keep_distinct_generators_and_fold_fidelityfx() {
            assert_eq!(backend_name("DLSS", false), "DLSS");
            assert_eq!(backend_name("MVFG", false), "MVFG");
            assert_eq!(backend_name("FSR", true), "FSR");
            assert_eq!(backend_name("DittoSR", true), "DittoSR");
            assert_eq!(backend_name("", false), "");
            // `generation()` reports Streamline's generator as "Streamline".
            assert_eq!(badge_name("Streamline", false), "DLSS");
            assert_eq!(badge_name("FSR", true), "FSR");
            assert_eq!(badge_name("MVFG", false), "MVFG");
            assert_eq!(badge_name("", false), "");
        }

        #[test]
        fn pools_include_heap_slack_unnamed_and_small_allocations_once() {
            let mb = 1 << 20;
            let mut account = Account { pools: [[0; 2]; POOLS.len()], free: [50 * mb, 0], streamed_free: 20 * mb };
            account.pools[Pool::Textures as usize] = [103 * mb, 0];
            account.pools[Pool::Geometry as usize] = [102 * mb, 0];
            account.pools[Pool::Streamed as usize] = [300 * mb, 0];
            account.pools[Pool::Upload as usize] = [0, 900 * mb];
            let parts = |used| {
                super::super::pools(&account, used).into_iter().map(|p| (p.name, p.bytes / mb)).collect::<Vec<_>>()
            };
            assert_eq!(parts(600 * mb), [("Streamed".into(), 300), ("Other".into(), 197), ("Textures".into(), 103)]);
            // DXGI can lag the live accounts.
            assert_eq!(parts(0), [("Streamed".into(), 300), ("Other".into(), 152), ("Textures".into(), 103)]);
        }

        #[test]
        fn overflow_goes_to_other_and_the_combined_share_is_sorted() {
            let mut account = Account { pools: [[0; 2]; POOLS.len()], free: [0; 2], streamed_free: 0 };
            for pool in [Pool::Streamed, Pool::Textures, Pool::Geometry, Pool::RayTracing, Pool::Copies, Pool::Bind] {
                account.pools[pool as usize][0] = 1 << 30;
            }
            let six = super::super::pools(&account, 6 << 30);
            assert_eq!(six.len(), 6);
            assert!(six.iter().any(|p| p.name == "Bindings"));
            account.pools[Pool::FedHeap as usize][0] = 1 << 30;
            let grouped = super::super::pools(&account, 8 << 30);
            assert_eq!(grouped.len(), 6);
            assert_eq!(grouped[0], larp_overlay::Pool { name: "Other".into(), bytes: 3 << 30 });
            assert_eq!(grouped.iter().map(|p| p.bytes).sum::<u64>(), 8 << 30);
        }

        #[test]
        fn pipeline_queue_excludes_work_already_in_progress() {
            assert_eq!(super::super::pipelines([4, 10, 2, 42]), larp_overlay::perf::Pipelines { ready: 14, making: 2, queued: 40 });
            assert_eq!(super::super::pipelines([0, 0, 2, 1]).queued, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_lows_match_the_sorted_tail_across_cutoffs_and_ties() {
        for n in [0usize, 99, 100, 101, 200, 999, 1000, 1001, 3600] {
            let mut times: Vec<_> = (0..n).map(|i| (i * 37 % 53 + 5) as f32).collect();
            let got = frame_lows(times.iter().copied());
            if n < 100 {
                assert_eq!(got, None);
                continue;
            }
            times.sort_by(|a, b| b.total_cmp(a));
            let mean = |k: usize| times[..k].iter().sum::<f32>() / k as f32;
            assert_eq!(got, Some(Lows {
                one_percent_ms: mean(n.div_ceil(100)),
                tenth_percent_ms: mean(n.div_ceil(1000)),
                longest_ms: times[0],
            }));
        }
    }

    #[test]
    fn presented_more_tracks_generated_swapchain_presents() {
        let before = presents();
        presented_more(0);
        assert_eq!(presents(), before);
        presented_more(2);
        assert_eq!(presents(), before + 2);
        presented();
        assert_eq!(presents(), before + 3);
    }

    #[test]
    fn start_size_maps_the_environment_words() {
        for (value, size) in [
            ("", Size::Off),
            ("0", Size::Off),
            ("off", Size::Off),
            ("mini", Size::Compact),
            ("small", Size::Compact),
            ("simple", Size::Compact),
            ("compact", Size::Compact),
            ("1", Size::Full),
            ("medium", Size::Full),
            ("full", Size::Full),
            ("anything", Size::Full),
        ] {
            assert_eq!(start_size(value), size, "{value:?}");
        }
    }

    #[test]
    fn sizes_cycle_off_compact_full_and_f3_switches_between_the_two() {
        assert_eq!(Size::of(0), Size::Off);
        assert_eq!(Size::of(1), Size::Compact);
        assert_eq!(Size::of(2), Size::Full);
        assert_eq!(Size::of(3), Size::Off);
        assert_eq!(stats_target(Size::Off), Size::Compact);
        assert_eq!(stats_target(Size::Compact), Size::Full);
        assert_eq!(stats_target(Size::Full), Size::Compact);
    }

    #[test]
    fn sizes_change_through_the_public_controls() {
        // The saved size is whatever the environment (or another test) set;
        // what matters is the transition each control makes.
        set_size(Size::Off);
        assert_eq!(size(), Size::Off);
        assert!(!panel_open());
        set_size(Size::Compact);
        assert_eq!(size(), Size::Compact);
        assert!(panel_open());
        stats_key();
        assert_eq!(size(), Size::Full);
        stats_key();
        assert_eq!(size(), Size::Compact);
        toggle();
        assert_eq!(size(), Size::Full);
        toggle();
        assert_eq!(size(), Size::Off);
        toggle();
        assert_eq!(size(), Size::Compact);
        stats_key();
        set_size(Size::Off);
        stats_key();
        assert_eq!(size(), Size::Compact);
        key(true);
        assert_eq!(size(), Size::Full);
        key(false);
        key(true);
        assert_eq!(size(), Size::Off);
        key(false);
        key_f3(true);
        assert_eq!(size(), Size::Compact);
        key_f3(false);
        set_size(Size::Off);
    }

    #[test]
    fn thread_sample_matches_the_process_id_and_stays_within_its_record() {
        let mut buf = [0u8; 0x350];
        buf[..4].copy_from_slice(&0x100u32.to_le_bytes());
        buf[0x68..0x70].copy_from_slice(&42u64.to_le_bytes()); // Decoy process key.
        let process = &mut buf[0x100..];
        process[..4].copy_from_slice(&0x150u32.to_le_bytes());
        process[4..8].copy_from_slice(&2u32.to_le_bytes()); // Only one complete thread fits.
        process[0x50..0x58].copy_from_slice(&42u64.to_le_bytes());
        process[0x100..0x108].copy_from_slice(&7i64.to_le_bytes());
        process[0x108..0x110].copy_from_slice(&11i64.to_le_bytes());
        process[0x130..0x138].copy_from_slice(&17u64.to_le_bytes());
        process[0x180..0x188].copy_from_slice(&99u64.to_le_bytes()); // In the next process.
        assert_eq!(process_threads(&buf, 42), [(17, 18)]);
        assert!(process_threads(&buf, 43).is_empty());
    }

    #[test]
    fn cpu_sampler_reports_after_a_second_and_never_before() {
        // The first reading only starts the measurement; an immediate second
        // one is too soon for a percentage.
        assert_eq!(cpu_percent(), None);
        assert_eq!(cpu_percent(), None);
    }
}
