//! F3's first size: the compact panel of the Victoria v0.2.0 release's performance HUD
//! (`larp-overlay`, [`super::perf_view`]): the frames shown a second (the title's own and the
//! generated ones), the frame-time graph, the pipelines the driver is compiling, and what holds
//! the frame rate. The numbers are Mandy's own ([`Holds`], [`Generating`], `crate::dlss`).
//!
//! Twice a second a present gathers the numbers ([`frame`]) and hands them to a thread of its own
//! that paints the panel; the overlay lays it over the output in the corner (straight alpha), so a
//! present pays for gathering the numbers alone.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use victoria_menu::hud::{Fg, FgOff, FgRun, Tech};

use super::facts;
use super::perf::{GRAPH_SPAN_MS, Size, Times};
use super::perf_view;
use crate::dlssfg::Generator;
use larp_overlay::PerfView;

pub use victoria_menu::hud::Limit;

/// How often the numbers change.
const EVERY: Duration = Duration::from_millis(500);

/// The frame rate the frame line last counted (`host`'s meter, over a
/// second), in tenths of a frame a second (0: none yet).
static FPS_TENTHS: AtomicU32 = AtomicU32::new(0);

/// Victoria: the frames a second the frame line counted last, none before its first second.
pub(crate) fn fps_now() -> Option<f32> {
    let tenths = FPS_TENTHS.load(Ordering::Relaxed);
    (tenths > 0).then(|| tenths as f32 / 10.0)
}

/// The frame line counted `fps` frames a second over its last second.
pub(crate) fn rate(fps: f64) {
    FPS_TENTHS.store((fps * 10.0).round() as u32, Ordering::Relaxed);
    let idle = crate::host::CARD_IDLE_TOTAL_US.load(Ordering::Relaxed);
    let mut held = HOLDS.lock().unwrap_or_else(|e| e.into_inner());
    held.second(Instant::now(), idle, fps, crate::frame::paced_fps());
}

/// Victoria: what the last seconds say of the frame rate. The card's idle time is the clock the frame line reads
/// (`crate::host::CARD_IDLE_TOTAL_US`); it stays 0 where the clock does not watch both queues, which is
/// no measure.
struct Holds {
    before: Option<(Instant, u64)>,
    /// The card's busy share, 0 to 1, smoothed over a few seconds.
    busy: Option<f64>,
    now: Option<Limit>,
}

static HOLDS: Mutex<Holds> = Mutex::new(Holds { before: None, busy: None, now: None });

/// The card's busy share from which it is the limit, and under which it is not; between them the last answer stays
/// (`VICKI_REFLEX_CPU_BOUND` begins at the first too).
const BUSY_FROM: f64 = 0.88;
const BUSY_UNDER: f64 = 0.80;
/// Within this share of the cap, the cap is reached.
const AT_CAP: f64 = 0.96;

impl Holds {
    /// A second of the frame line at `now`: the card's idle microseconds so far, the frames a second and the cap.
    fn second(&mut self, now: Instant, idle: u64, fps: f64, cap: f64) {
        let Some((then, idle_then)) = self.before.replace((now, idle)) else { return };
        let passed = now.saturating_duration_since(then).as_secs_f64();
        if idle == 0 || !(0.5..5.0).contains(&passed) {
            // Not measured, or the seconds between were not the game's (it was loading, or minimised).
            (self.busy, self.now) = (None, None);
            return;
        }
        let share = (1.0 - idle.saturating_sub(idle_then) as f64 / 1e6 / passed).clamp(0.0, 1.0);
        let busy = self.busy.map_or(share, |b| (b * 2.0 + share) / 3.0);
        self.busy = Some(busy);
        self.now = if busy >= BUSY_FROM {
            Some(Limit::Card)
        } else if fps >= cap * AT_CAP {
            Some(Limit::Cap)
        } else if busy < BUSY_UNDER {
            Some(Limit::Processor)
        } else {
            self.now.filter(|l| *l != Limit::Cap)
        };
    }
}

/// Victoria: what holds the frame rate now ([`Holds`]).
pub(super) fn limit() -> Option<Limit> {
    HOLDS.lock().unwrap_or_else(|e| e.into_inner()).now
}

/// The card's busy share that says so, 0 to 1; none where it is not measured.
pub(super) fn card_busy() -> Option<f64> {
    HOLDS.lock().unwrap_or_else(|e| e.into_inner()).busy
}

/// The output's size the pill was last asked for, as `width << 32 | height`
/// (0: not yet).
static OUTPUT: AtomicU64 = AtomicU64::new(0);

/// While the compact panel shows: when its numbers next change, the last frame's time, the frames'
/// times and its painter.
struct Shown {
    next: Instant,
    last: Instant,
    times: Times,
    to_paint: Sender<(PerfView, u32)>,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

/// One of the title's frames reached the host's present, while the compact panel shows.
pub(super) fn frame() {
    let mut held = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    // The size is read again under the lock that hiding the panel takes: a
    // present that read it before F3 turned it off must not make a painter anew.
    if super::perf::size() != Size::Small {
        return;
    }
    let now = Instant::now();
    let shown = held.get_or_insert_with(|| Shown {
        next: now,
        last: now,
        times: Times::new(GRAPH_SPAN_MS),
        to_paint: painter(),
    });
    let took = now.saturating_duration_since(std::mem::replace(&mut shown.last, now));
    let took_ms = took.as_secs_f32() * 1e3;
    if took_ms > 0.0 && took_ms.is_finite() {
        shown.times.push(took_ms);
    }
    if now < shown.next {
        return;
    }
    shown.next = now + EVERY;
    let fps = f64::from(FPS_TENTHS.load(Ordering::Relaxed)) / 10.0;
    if fps <= 0.0 {
        return;
    }
    let generating = Generating::now();
    let fg = frame_generation(&generating);
    // The release's compact panel: the frames a second, the graph of the last twelve seconds, the
    // generator's badge, the upscaled size and what holds the rate.
    let view = PerfView {
        version: perf_view::version().to_owned(),
        fps: Some(fps as f32),
        frame_ms: Some((1000.0 / fps) as f32),
        frames_ms: shown.times.oldest_first(),
        frame_generation: perf_view::frame_generation(&fg, generating.per, fps as f32),
        render: dlss_feature().map(|f| (f.render, f.output)),
        lows: None,
        limiter: perf_view::limiter(limit(), generating.per > 1),
        full: None,
    };
    if let Err(lost) = shown.to_paint.send((view, output().1)) {
        // The painting thread is gone (it could not start, or a paint
        // panicked): a new one, at most once a sample.
        shown.to_paint = painter();
        let _ = shown.to_paint.send(lost.0);
    }
}

/// F3 changed the size to `size`: the painter goes with the pill.
pub(super) fn sized(size: Size) {
    // Under the pill's lock, which the painting thread takes to show a
    // picture: what it paints for the size left is not shown after this.
    let mut held = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if size != Size::Small {
        *held = None;
    }
}

/// The feature DLSS made last, while it is the upscaler that answers.
pub(super) fn dlss_feature() -> Option<crate::dlss::Made> {
    (crate::dlss::wanted() && crate::dlss::upscaler() == crate::dlss::DLSS)
        .then(crate::dlss::last_feature)
        .flatten()
}

/// Frame generation as one sample reads it: frames shown for each of the
/// title's (0: off), whether Streamline generates, the layer's generator
/// that runs, and the frames asked for (0: none).
pub(super) struct Generating {
    pub(super) per: u32,
    streamline: bool,
    /// Intel's XeSS frame generation presents (`crate::xefg`).
    xefg: bool,
    generator: Option<Generator>,
    asked: u32,
    /// The layer answers the title's upscaler, whose dispatch every generator
    /// takes its inputs from.
    upscaler: bool,
    /// Streamline shows nothing generated while the window has no focus.
    out_of_focus: bool,
}

impl Generating {
    pub(super) fn now() -> Generating {
        Generating {
            per: super::perf::generation(),
            streamline: crate::dlssfg::left_to_streamline(),
            xefg: crate::xefg::presents(),
            generator: crate::dlssfg::running(),
            asked: crate::dlssfg::asked_count(),
            upscaler: crate::dlss::on(),
            out_of_focus: crate::slfg::out_of_focus(),
        }
    }
}

/// Frame generation as it runs, and why not when it was asked for.
pub(super) fn frame_generation(g: &Generating) -> Fg {
    frame_generation_of(g, facts::dlss_g, facts::fsr_fg)
}

/// [`frame_generation`], the libraries' versions read only for the
/// generator that runs.
fn frame_generation_of(
    g: &Generating,
    dlss_g: impl FnOnce() -> Tech,
    fsr_fg: impl FnOnce() -> Tech,
) -> Fg {
    if g.per > 1 {
        let running = match g.generator {
            _ if g.xefg => FgRun::Other("XeFG", g.per),
            _ if g.streamline => FgRun::Dlss(g.per, dlss_g()),
            Some(Generator::Dlss) => FgRun::Dlss(g.per, dlss_g()),
            Some(Generator::Fsr) => FgRun::Fsr(fsr_fg()),
            Some(other) => FgRun::Other(other.name(), g.per),
            None => FgRun::Off,
        };
        return Fg { running, off: None };
    }
    let off = match g.asked {
        0 => None,
        _ if !g.upscaler => Some(FgOff::NeedsUpscaler),
        _ if g.out_of_focus => Some(FgOff::NoFocus),
        _ if g.streamline || g.xefg || g.generator.is_some() => Some(FgOff::Paused),
        _ => Some(FgOff::NotStarted),
    };
    Fg {
        running: FgRun::Off,
        off,
    }
}

/// The output's size the overlay last asked a picture for.
pub(super) fn output() -> (u32, u32) {
    match OUTPUT.load(Ordering::Relaxed) {
        0 => (1920, 1080),
        v => ((v >> 32) as u32, v as u32),
    }
}

/// A painted picture: its size and straight-alpha pixels.
pub(super) type Strip = Arc<(u32, u32, Vec<[u8; 4]>)>;

/// Starts the painting thread; it ends when the pill (the sender) goes.
fn painter() -> Sender<(PerfView, u32)> {
    let (to, from) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("F3 pill painter".into())
        .spawn(move || paint_loop(from));
    to
}

fn paint_loop(from: Receiver<(PerfView, u32)>) {
    while let Ok(mut job) = from.recv() {
        // Only the newest.
        while let Ok(newer) = from.try_recv() {
            job = newer;
        }
        let (view, height) = job;
        let Some(strip) = perf_view::paint(&view, height) else {
            continue;
        };
        // Under the pill's lock, which a change of size takes: a picture made
        // as the pill is hidden is not shown after.
        let held = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        if held.is_some() && super::perf::size() == Size::Small {
            super::show_painted_in_corner(shows(strip, height));
        }
    }
}

/// Premultiplied RGBA bytes as straight-alpha pixels.
pub(super) fn straight(px: &[u8]) -> Vec<[u8; 4]> {
    px.chunks_exact(4)
        .map(|p| {
            let a = p[3];
            if a == 0 {
                [0, 0, 0, 0]
            } else {
                let un =
                    |c: u8| ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8;
                [un(p[0]), un(p[1]), un(p[2]), a]
            }
        })
        .collect()
}

/// A painter for the overlay giving `strip`, if it was painted for an output
/// that high (the next paint is for the output asked now).
pub(super) fn shows(strip: Strip, painted_for: u32) -> super::Painter {
    Arc::new(move |w, h| {
        OUTPUT.store((u64::from(w) << 32) | u64::from(h), Ordering::Relaxed);
        (h == painted_for && strip.1 > 0).then(|| (strip.0, strip.1, strip.2.clone()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seconds of the frame line, each with the card idle for `idle` of it, at `fps` frames under a cap of 60.
    fn after(seconds: &[(f64, f64)]) -> Option<Limit> {
        let mut h = Holds { before: None, busy: None, now: None };
        let (mut now, mut total) = (Instant::now(), 1);
        h.second(now, total, 40.0, 60.0);
        for &(idle, fps) in seconds {
            now += Duration::from_secs(1);
            total += (idle * 1e6) as u64;
            h.second(now, total, fps, 60.0);
        }
        h.now
    }

    #[test]
    fn what_holds_the_frame_rate_is_told_by_the_cards_idle_time() {
        assert_eq!(after(&[]), None, "one reading is no measure");
        assert_eq!(after(&[(0.03, 42.0); 3]), Some(Limit::Card));
        assert_eq!(after(&[(0.4, 42.0); 3]), Some(Limit::Processor));
        assert_eq!(after(&[(0.4, 59.8); 3]), Some(Limit::Cap), "a card with time to spare at the cap");
        assert_eq!(after(&[(0.02, 59.8); 3]), Some(Limit::Card), "busy, at the cap too");
        // Between the two shares: the last answer stays, and none is made up.
        assert_eq!(after(&[(0.16, 42.0); 3]), None);
        assert_eq!(after(&[(0.05, 42.0), (0.05, 42.0), (0.16, 42.0), (0.16, 42.0), (0.16, 42.0)]), Some(Limit::Card));
        // One slow second among busy ones does not change it.
        assert_eq!(after(&[(0.02, 42.0), (0.02, 42.0), (0.25, 38.0)]), Some(Limit::Card));
    }

    #[test]
    fn a_card_whose_clock_does_not_watch_is_no_measure() {
        let mut h = Holds { before: None, busy: None, now: None };
        let now = Instant::now();
        for s in 0..4 {
            h.second(now + Duration::from_secs(s), 0, 42.0, 60.0);
        }
        assert_eq!(h.now, None, "never idle is not said of a clock that reads nothing");
        // Nor are the seconds of a loading screen.
        h.second(now + Duration::from_secs(60), 5_000_000, 42.0, 60.0);
        assert_eq!(h.now, None);
    }

    fn tech(family: &'static str, v: [u16; 4]) -> Tech {
        Tech {
            family,
            version: Some(v),
        }
    }

    fn fg(per: u32, streamline: bool, generator: Option<Generator>, asked: u32) -> Fg {
        fg_with(per, streamline, false, generator, asked)
    }

    fn fg_with(per: u32, streamline: bool, xefg: bool, generator: Option<Generator>, asked: u32) -> Fg {
        let g = Generating {
            per,
            streamline,
            xefg,
            generator,
            asked,
            upscaler: true,
            out_of_focus: false,
        };
        frame_generation_of(
            &g,
            || tech("DLSS", [310, 4, 0, 0]),
            || tech("FSR", [3, 1, 5, 0]),
        )
    }

    #[test]
    fn frame_generation_names_what_generates() {
        let dlss = FgRun::Dlss(2, tech("DLSS", [310, 4, 0, 0]));
        // Streamline's frames are DLSS's, whatever the layer's own generator.
        assert_eq!(fg(2, true, None, 1).running, dlss);
        assert_eq!(fg(2, false, Some(Generator::Dlss), 1).running, dlss);
        assert_eq!(
            fg(2, false, Some(Generator::Fsr), 1).running,
            FgRun::Fsr(tech("FSR", [3, 1, 5, 0]))
        );
        assert_eq!(
            fg(3, false, Some(Generator::Mvfg), 2).running,
            FgRun::Other("MVFG", 3)
        );
        assert_eq!(
            fg(2, false, Some(Generator::Ditto), 1).running,
            FgRun::Other("DittoSR", 2)
        );
        assert_eq!(fg(2, false, None, 1).off, None);
    }

    /// Intel's XeSS swap chain presents: the badge names it while it
    /// generates, and says it is paused (not "not started") while it does not.
    #[test]
    fn xefg_is_named_while_its_swap_chain_presents() {
        assert_eq!(fg_with(2, false, true, None, 1).running, FgRun::Other("XeFG", 2));
        assert_eq!(fg_with(2, false, true, None, 1).off, None);
        assert_eq!(fg_with(0, false, true, None, 1).running, FgRun::Off);
        assert_eq!(fg_with(0, false, true, None, 1).off, Some(FgOff::Paused));
        // Frame generation off in the menu: nothing to say.
        assert_eq!(fg_with(0, false, true, None, 0).off, None);
    }

    #[test]
    fn frame_generation_asked_and_not_shown_says_why() {
        assert_eq!(
            fg(0, false, None, 0),
            Fg {
                running: FgRun::Off,
                off: None
            }
        );
        assert_eq!(fg(0, false, None, 1).off, Some(FgOff::NotStarted));
        assert_eq!(fg(1, true, None, 1).off, Some(FgOff::Paused));
        assert_eq!(fg(1, false, Some(Generator::Fsr), 1).off, Some(FgOff::Paused));
        assert_eq!(fg(1, false, Some(Generator::Fsr), 1).running, FgRun::Off);
    }

    #[test]
    fn premultiplied_pixels_come_back_straight() {
        assert_eq!(
            straight(&[0, 0, 0, 0, 128, 64, 0, 128, 255, 255, 255, 255]),
            [[0, 0, 0, 0], [255, 128, 0, 128], [255, 255, 255, 255]]
        );
    }

    #[test]
    fn the_pill_is_shown_only_on_the_output_height_it_was_painted_for() {
        let paint = shows(Arc::new((2, 1, vec![[1, 2, 3, 4]; 2])), 1080);
        assert_eq!(paint(1920, 1080), Some((2, 1, vec![[1, 2, 3, 4]; 2])));
        assert_eq!(paint(2560, 1440), None);
        assert_eq!(output(), (2560, 1440));
    }
}
