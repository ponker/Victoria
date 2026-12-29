//! F3's second size: the full panel of the Victoria v0.2.0 release's performance HUD (`larp-overlay`,
//! [`super::perf_view`]): the frame rate and its graph, the slowest frames, what holds the rate, the
//! processor and the card, the memories and the pipelines. The numbers gathered are Mandy's own
//! ([`super::pill`], `super::facts`, `crate::pipeline`).
//!
//! Each present notes how long its frame took; twice a second one gathers the
//! numbers ([`frame`]) and hands them to a thread of its own that paints the
//! panel; the overlay lays it over the output (straight alpha), so a present
//! pays for gathering the numbers alone.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

use larp_overlay::perf::{Cpu, Full, PerfView};

use super::perf::{LOWS_SPAN_MS, Size, Times};
use super::perf_view;
use super::{facts, pill};

/// How often the numbers change.
const EVERY: Duration = Duration::from_millis(500);

/// Whether this run's picture preset is the PS5 Pro's
/// ([`super::ps5_pro_preset`]).
pub(super) static PS5_PRO: AtomicBool = AtomicBool::new(false);

/// While the panel shows: when its numbers next change, the frames' times, the
/// processor's use and its painter.
struct Shown {
    next: Instant,
    last: Instant,
    times: Times,
    cpu: facts::Cpu,
    /// One more each time the panel shows: its painter shows only its own
    /// session's pictures.
    session: u64,
    to_paint: Sender<(PerfView, u32)>,
}

static SHOWN: Mutex<Option<Shown>> = Mutex::new(None);

/// Sessions of the panel so far.
static SESSIONS: AtomicU64 = AtomicU64::new(0);

/// One of the title's frames reached the host's present, while the panel
/// shows.
pub(super) fn frame(now: Instant) {
    let mut held = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    // The size is read again under the lock that hiding the panel takes: a
    // present that read it before F3 turned the panel off must not make a
    // painter anew.
    if super::perf::size() != Size::Medium {
        return;
    }
    let Some(shown) = held.as_mut() else {
        // The first frame: no time of its own yet.
        let session = SESSIONS.fetch_add(1, Ordering::Relaxed) + 1;
        *held = Some(Shown {
            next: now,
            last: now,
            times: Times::new(LOWS_SPAN_MS),
            cpu: facts::Cpu::default(),
            session,
            to_paint: painter(session),
        });
        return;
    };
    let took = now.saturating_duration_since(std::mem::replace(&mut shown.last, now));
    shown.times.push(took.as_secs_f32() * 1e3);
    if now < shown.next {
        return;
    }
    shown.next = now + EVERY;
    let Some(fps) = pill::fps_now() else {
        return;
    };
    let output = pill::output();
    let data = gathered(f64::from(fps), shown);
    if let Err(lost) = shown.to_paint.send((data, output.1)) {
        // The painting thread is gone (it could not start, or a paint
        // panicked): a new one, at most once a sample.
        shown.to_paint = painter(shown.session);
        let _ = shown.to_paint.send(lost.0);
    }
}

/// The panel's view now, at `fps` frames rendered a second, in the release HUD's shape.
fn gathered(fps: f64, shown: &mut Shown) -> PerfView {
    let generating = pill::Generating::now();
    let feature = pill::dlss_feature();
    let fg = pill::frame_generation(&generating);
    let times = shown.times.oldest_first();
    let cpu = shown.cpu.sample();
    let vram = super::live_figures().1;
    let full = Full {
        gpu_percent: pill::card_busy().map(|share| (share * 100.0) as f32),
        copied_mb: None,
        cpu: cpu.map(|(pc, own)| Cpu {
            own: (own * 100.0) as f32,
            pc: (pc * 100.0) as f32,
            busiest_thread: None,
        }),
        // The game's private bytes (its committed private memory), as the release's RAM bar shows them; the
        // working set would count shared pages too, and the private working set walks every page on this path.
        ram: crate::host::process_memory().1,
        ram_total: facts::memory().map_or(0, |[total, ..]| total),
        vram: vram.map(|(used, budget)| perf_view::vram(used << 20, budget << 20)),
        shared: None,
        frame_warp: None,
        pipelines: perf_view::pipelines(crate::pipeline::host_counts()),
    };
    PerfView {
        version: perf_view::version().to_owned(),
        fps: Some(fps as f32),
        frame_ms: Some((1000.0 / fps) as f32),
        frame_generation: perf_view::frame_generation(&fg, generating.per, fps as f32),
        render: feature.as_ref().map(|f| (f.render, f.output)),
        lows: perf_view::lows(&times),
        frames_ms: times,
        limiter: perf_view::limiter(pill::limit(), generating.per > 1),
        full: Some(Box::new(full)),
    }
}

/// F3 changed the size to `size`: the painter goes with the panel.
pub(super) fn sized(size: Size) {
    // Under the panel's lock, which the painting thread takes to show a
    // picture: what it paints for the size left is not shown after this.
    let mut held = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
    if size != Size::Medium {
        *held = None;
    }
}

/// Starts the painting thread of the panel's `session`; it ends when the
/// panel (the sender) goes.
fn painter(session: u64) -> Sender<(PerfView, u32)> {
    let (to, from) = std::sync::mpsc::channel();
    let _ = std::thread::Builder::new()
        .name("F3 panel painter".into())
        .spawn(move || paint_loop(from, session));
    to
}

fn paint_loop(from: Receiver<(PerfView, u32)>, session: u64) {
    while let Ok(mut job) = from.recv() {
        // Only the newest.
        while let Ok(newer) = from.try_recv() {
            job = newer;
        }
        let (view, height) = job;
        let Some(strip) = perf_view::paint(&view, height) else {
            continue;
        };
        // Under the panel's lock, which a change of size takes: a picture
        // made as the panel is hidden is not shown after, nor in a later
        // session of it.
        let held = SHOWN.lock().unwrap_or_else(|e| e.into_inner());
        if held.as_ref().is_some_and(|s| s.session == session)
            && super::perf::size() == Size::Medium
        {
            super::show_painted_in_corner(pill::shows(strip, height));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_view_has_the_release_full_panel() {
        let mut shown = Shown {
            next: Instant::now(),
            last: Instant::now(),
            times: Times::new(LOWS_SPAN_MS),
            cpu: facts::Cpu::default(),
            session: 1,
            to_paint: painter(1),
        };
        let view = gathered(60.0, &mut shown);
        assert!(view.full.is_some());
        assert_eq!(view.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(view.fps, Some(60.0));
        assert!(view.lows.is_none(), "fewer than 100 frames yet");
        // The release full panel's width in design units.
        assert_eq!(view.size().width, 316.0);
    }
}
