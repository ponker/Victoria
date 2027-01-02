//! F3's sizes, at the upper left: small (the compact panel of Victoria v0.2.0's release performance HUD,
//! [`super::pill`], over the title's own bars: the frame rate and its generated share, the frame-time graph
//! and what holds the rate), medium (the full panel, [`super::panel`], under them) and off. The pill shows at
//! a first start; F3 goes to the panel, then off, then the pill again, and the next start begins with the one
//! it was left at ([`kept_by`]). The settings menu, in the middle, shows beside it.
//!
//! Off, a present reads one atomic here (and, at most every 50 ms, F3:
//! [`poll_key`]). Shown, each of the title's frames at the host's present
//! goes to the size's own record ([`frame`]), which gathers its numbers twice
//! a second for a thread of its own that paints them.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};

/// How far back the compact panel's frame-time graph reaches, in ms: the release HUD's graph window
/// (`GRAPH_OVER_MS` of `larp-gpu`'s overlay).
pub(super) const GRAPH_SPAN_MS: f32 = 12_000.0;

/// How far back the full panel's lows and its "Longest, last minute" reach, in ms.
pub(super) const LOWS_SPAN_MS: f32 = 60_000.0;

/// The last frames' times, in ms, oldest first, within `span` ms of them (never under 100 frames, so that the
/// lows have their share even at a very low frame rate).
pub(super) struct Times {
    ms: Vec<f32>,
    /// The oldest one still kept.
    start: usize,
    /// The sum of the kept ones, in ms.
    total: f64,
    span: f64,
}

impl Times {
    pub(super) fn new(span_ms: f32) -> Times {
        Times {
            ms: Vec::new(),
            start: 0,
            total: 0.0,
            span: f64::from(span_ms),
        }
    }

    pub(super) fn push(&mut self, ms: f32) {
        self.ms.push(ms);
        self.total += f64::from(ms);
        while self.start < self.ms.len() && self.total > self.span && self.ms.len() - self.start > 100 {
            self.total -= f64::from(self.ms[self.start]);
            self.start += 1;
        }
        if self.start > 512 && self.start * 2 >= self.ms.len() {
            self.ms.drain(..self.start);
            self.start = 0;
        }
    }

    pub(super) fn oldest_first(&self) -> Vec<f32> {
        self.ms[self.start..].to_vec()
    }
}

/// The size: off, small or medium.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Size {
    Off = 0,
    Small = 1,
    Medium = 2,
}

impl Size {
    pub fn of(n: u32) -> Size {
        match n % 3 {
            1 => Size::Small,
            2 => Size::Medium,
            _ => Size::Off,
        }
    }

    /// Its name in the menu's file and in `VICKI_FPS_PANEL`.
    pub fn text(self) -> &'static str {
        match self {
            Size::Off => "off",
            Size::Small => "small",
            Size::Medium => "full",
        }
    }

    pub fn from_text(text: &str) -> Option<Size> {
        match text.trim().to_ascii_lowercase().as_str() {
            "off" | "0" | "false" | "no" => Some(Size::Off),
            "small" | "1" => Some(Size::Small),
            "full" | "2" => Some(Size::Medium),
            _ => None,
        }
    }
}

/// The size at a first start: the pill.
const START: Size = Size::Small;

/// Presses of F3 so far, from [`START`] (the size is this modulo 3,
/// [`Size::of`]).
static TOGGLES: AtomicU32 = AtomicU32::new(START as u32);

/// Held while the size changes, so that the size's record and the corner
/// change with it together.
static CHANGING: Mutex<()> = Mutex::new(());

/// The size now.
pub fn size() -> Size {
    Size::of(TOGGLES.load(Ordering::Acquire))
}

/// The key: F11 by default, or the player's (`panel_key` in controls.ini); 0 for none.
static KEY: AtomicU8 = AtomicU8::new(0x7A);
/// Whether it is held, as last seen.
static HELD: AtomicBool = AtomicBool::new(false);
/// A key is being chosen in the settings menu: a press is that, whatever key it is ([`choosing`]).
static CHOOSING: AtomicBool = AtomicBool::new(false);

/// The player's key (a function key, 0 for none). The one just chosen is still held: it counts from its next press.
pub fn set_key(vk: u8) {
    if KEY.swap(vk, Ordering::AcqRel) != vk {
        HELD.store(true, Ordering::Release);
    }
}

/// Whether the settings menu waits for a key to be chosen.
pub fn choosing(on: bool) {
    CHOOSING.store(on, Ordering::Release);
}

/// The key seen held or not (by the title's input or by [`poll_key`]): a press shows the next size.
pub fn key(held: bool) {
    if HELD.swap(held, Ordering::AcqRel) != held && held && !CHOOSING.load(Ordering::Acquire) {
        toggle();
    }
}

/// The key (F3) read while the game's window has the focus, at most every [`POLL_EVERY_MS`]: the title does not
/// poll its input at every moment (at the start, while it loads), and a press then was lost. (A
/// press is held for longer than that, and the queries are system calls: not made at each present.)
fn poll_key() {
    let vk = KEY.load(Ordering::Acquire);
    if vk == 0 {
        return;
    }
    static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
    static LAST: AtomicU64 = AtomicU64::new(0);
    let now = START
        .get_or_init(std::time::Instant::now)
        .elapsed()
        .as_millis() as u64
        + 1;
    let last = LAST.load(Ordering::Relaxed);
    if last != 0 && now - last < POLL_EVERY_MS {
        return;
    }
    LAST.store(now, Ordering::Relaxed);
    use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0u32;
    // SAFETY: plain queries of the foreground window and the key's state.
    let ours = unsafe {
        let window = GetForegroundWindow();
        !window.is_invalid()
            && GetWindowThreadProcessId(window, Some(&mut pid)) != 0
            && pid == std::process::id()
    };
    if ours {
        // SAFETY: as above.
        key(unsafe { GetAsyncKeyState(i32::from(vk)) } as u16 & 0x8000 != 0);
    }
}

/// The time between two readings of F3 by [`poll_key`].
const POLL_EVERY_MS: u64 = 50;

/// What is told each size F3 changes to ([`kept_by`]).
static KEPT_BY: std::sync::OnceLock<fn(Size)> = std::sync::OnceLock::new();

/// Has `keep` told each size F3 changes to. It is called at a present: it may not wait.
pub fn kept_by(keep: fn(Size)) {
    let _ = KEPT_BY.set(keep);
}

/// The size a run begins with, in place of a first start's.
pub fn start_at(size: Size) {
    let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
    TOGGLES.store(size as u32, Ordering::Release);
    sized(size);
}

/// The next size: medium after small, off, and small again.
pub fn toggle() {
    let now = {
        let _changing = CHANGING.lock().unwrap_or_else(|e| e.into_inner());
        let now = Size::of(TOGGLES.fetch_add(1, Ordering::AcqRel).wrapping_add(1));
        sized(now);
        now
    };
    if let Some(keep) = KEPT_BY.get() {
        keep(now);
    }
}

/// The size changed to `size`: the record of the size left lets its painter
/// go, and its picture leaves the corner (the next size's comes with its
/// first numbers).
fn sized(size: Size) {
    super::pill::sized(size);
    super::panel::sized(size);
    super::hide_corner();
}

/// Frames shown for each of the title's while frame generation runs (0: off).
pub(super) fn generation() -> u32 {
    if crate::xefg::presents() {
        return crate::xefg::shown_each().map_or(0, |(_, n)| n);
    }
    if crate::dlssfg::left_to_streamline() {
        let n = crate::slfg::shown_per_frame();
        return if n > 1 { n } else { 0 };
    }
    crate::dlssfg::running().map_or(0, |_| crate::dlssfg::generated_each() + 1)
}

/// One of the title's frames reached the host's present (on either path).
/// (The frame line and the logged report that may come right behind it take
/// counters back to 0, which neither size reads.)
pub(crate) fn frame(_line: bool, _report: bool, now: std::time::Instant) {
    poll_key();
    match size() {
        Size::Off => {}
        Size::Small => super::pill::frame(),
        Size::Medium => super::panel::frame(now),
    }
}

#[cfg(test)]
mod tests {
    use super::Size;

    #[test]
    fn the_frame_times_are_kept_oldest_first_within_their_span() {
        let mut t = super::Times::new(super::GRAPH_SPAN_MS);
        assert!(t.oldest_first().is_empty());
        for i in 0..3 {
            t.push(i as f32);
        }
        assert_eq!(t.oldest_first(), [0.0, 1.0, 2.0]);
        // Twelve seconds of 16 ms frames and one of 17 ms: 749 frames fit (11,985 ms), oldest first.
        let mut graph = super::Times::new(super::GRAPH_SPAN_MS);
        for i in 0..2000 {
            graph.push(16.0 + (i == 1999) as u8 as f32);
        }
        let kept = graph.oldest_first();
        assert_eq!(kept.len(), 749);
        assert!(kept[..748].iter().all(|&v| v == 16.0));
        assert_eq!(kept[748], 17.0, "the newest is last");
        // A minute of 16 ms frames keeps 3750; a 4 s frame takes 250 frames' room from the oldest end.
        let mut lows = super::Times::new(super::LOWS_SPAN_MS);
        for _ in 0..10_000 {
            lows.push(16.0);
        }
        assert_eq!(lows.oldest_first().len(), 3750);
        lows.push(4000.0);
        let kept = lows.oldest_first();
        assert_eq!(kept.len(), 3501, "the 4 s frame takes 250 frames' room");
        assert_eq!(*kept.last().unwrap(), 4000.0);
        // Never under 100 frames, even when they are longer than the span together.
        let mut slow = super::Times::new(1000.0);
        for _ in 0..150 {
            slow.push(100.0);
        }
        assert_eq!(slow.oldest_first().len(), 100);
    }

    #[test]
    fn f3_goes_from_the_pill_to_the_panel_then_off() {
        assert_eq!(super::START, Size::Small, "the pill shows from the start");
        assert_eq!(Size::of(Size::Small as u32 + 1), Size::Medium);
        assert_eq!(Size::of(Size::Small as u32 + 2), Size::Off);
        assert_eq!(Size::of(Size::Small as u32 + 3), Size::Small);
    }

    /// A key chosen in the menu does not show the counter by that very press, nor does the one of before it.
    #[test]
    fn the_key_just_chosen_waits_for_its_next_press() {
        let now = || super::TOGGLES.load(std::sync::atomic::Ordering::Acquire);
        let at = now();
        super::choosing(true);
        super::key(true);
        super::set_key(0x78);
        super::choosing(false);
        super::key(true);
        assert_eq!(now(), at, "still held");
        super::key(false);
        super::key(true);
        assert_eq!(now(), at + 1);
        super::key(true);
        super::key(false);
        super::set_key(0x72);
        super::key(false);
        assert_eq!(now(), at + 1, "a change alone shows nothing");
    }

    #[test]
    fn a_size_is_read_back_by_its_name() {
        for size in [Size::Off, Size::Small, Size::Medium] {
            assert_eq!(Size::from_text(size.text()), Some(size));
            assert_eq!(Size::from_text(&(size as u32).to_string()), Some(size), "and by its number");
        }
        assert_eq!(Size::from_text(" FULL "), Some(Size::Medium));
        assert_eq!(Size::from_text(""), None);
    }
}
