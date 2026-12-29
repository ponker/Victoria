//! F3 in the Victoria v0.2.0 release's look: the performance HUD of `larp-overlay` (Victoria's own
//! performance panel, vendored as `crates/larp-overlay`), fed with the numbers Mandy's F3 gathers
//! (`super::pill`, `super::panel`). The compact panel is the old pill's place, the full panel the
//! old panel's.

use std::sync::Arc;

use larp_overlay::perf::{FrameGeneration, Lows, PerfView, Pipelines};
use larp_overlay::{Limiter, Theme, Vram};

use victoria_menu::hud::{Fg, FgRun, Limit};

use super::pill::Strip;

/// How solid the release HUD's panel is, in percent: the release's own default (its `panel_opacity`
/// of 50) kept at the release's 40 % floor or more.
const OPACITY: u32 = 50;

/// The release HUD's colours: Victoria's palette at the panel's opacity.
fn theme() -> Theme {
    Theme::VICTORIA.for_opacity(OPACITY)
}

/// The runtime version shown at the panel's head.
pub(super) fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// The last minute's slowest frames, as the release HUD's lows: the frames' times `times`, oldest
/// first. None under 100 frames.
pub(super) fn lows(times: &[f32]) -> Option<Lows> {
    let count = times.len();
    if count < 100 {
        return None;
    }
    let mut samples: Vec<f32> = times.iter().copied().filter(|v| v.is_finite()).collect();
    if samples.len() < 100 {
        return None;
    }
    let count = samples.len();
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

/// Frame generation as the release HUD's badge reads it (`DLSS 2x`, `FSR 2x`, ...): the generator
/// that runs (`fg`) and the frames shown for each of the title's (`per`, 1: off).
pub(super) fn frame_generation(fg: &Fg, per: u32, fps: f32) -> Option<FrameGeneration> {
    if per <= 1 {
        return None;
    }
    let backend = match &fg.running {
        FgRun::Dlss(..) => "DLSS",
        FgRun::Fsr(..) => "FSR",
        FgRun::Other(name, _) => *name,
        FgRun::Smooth => "Smooth Motion",
        FgRun::Off => "",
    };
    Some(FrameGeneration {
        backend: backend.to_owned(),
        ratio: per as f32,
        fps: (fps * per as f32).min(9999.0),
    })
}

/// What holds the frame rate, in the release HUD's words (the ones its own F10 menu uses: `look.limit.*`).
pub(super) fn limiter(limit: Option<Limit>, frame_generation_on: bool) -> Option<Limiter> {
    let (headline, tip) = match limit? {
        Limit::Card => (
            "look.limit.card",
            if frame_generation_on { "look.limit.card.advice_fg" } else { "look.limit.card.advice" },
        ),
        Limit::Processor => (
            "look.limit.processor",
            if frame_generation_on { "look.limit.processor.advice_fg" } else { "look.limit.processor.advice" },
        ),
        Limit::Cap => ("look.limit.cap", "look.limit.cap.advice"),
    };
    let say = victoria_core::i18n::text;
    Some(Limiter {
        headline: say(headline).to_owned(),
        figure: None,
        tip: Some(say(tip).to_owned()),
        urgent: false,
    })
}

/// The pipelines of the full panel from Mandy's host counts (`crate::pipeline::host_counts`):
/// made and loaded are ready, the rest being made or queued.
pub(super) fn pipelines([made, loaded, making, waiting]: [u64; 4]) -> Pipelines {
    Pipelines {
        ready: made + loaded,
        making,
        queued: waiting.saturating_sub(making),
    }
}

/// The memory bar of the full panel from Mandy's figures: the card's memory in use and the budget
/// the system gives the game, in bytes; the pools are not counted apart here.
pub(super) fn vram(used: u64, budget: u64) -> Vram {
    Vram {
        used,
        target: None,
        budget,
        pools: Vec::new(),
    }
}

/// Paints `view` for an output `height` tall as the release does: the picture's premultiplied
/// pixels as straight alpha, at the release HUD's scale for the height.
pub(super) fn paint(view: &PerfView, height: u32) -> Option<Strip> {
    let scale = victoria_menu::hud::scale(height);
    let theme = theme();
    let picture = view.draw_with_opacity(&theme, scale, OPACITY);
    if picture.width == 0 || picture.height == 0 {
        return None;
    }
    let pixels: Vec<[u8; 4]> = picture
        .pixels
        .iter()
        .zip(&picture.alpha)
        .map(|(&[r, g, b], &a)| {
            if a == 0 {
                [0, 0, 0, 0]
            } else {
                let un = |c: u8| ((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).min(255) as u8;
                [un(r), un(g), un(b), a]
            }
        })
        .collect();
    Some(Arc::new((picture.width, picture.height, pixels)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use victoria_menu::hud::{FgOff, Tech};

    fn tech(family: &'static str) -> Tech {
        Tech {
            family,
            version: Some([310, 9, 16, 0]),
        }
    }

    #[test]
    fn frame_generation_is_named_by_the_generator_that_runs() {
        let dlss = Fg {
            running: FgRun::Dlss(2, tech("DLSS")),
            off: None,
        };
        let badge = frame_generation(&dlss, 2, 60.0).unwrap();
        assert_eq!(badge.backend, "DLSS");
        assert_eq!(badge.ratio, 2.0);
        assert_eq!(badge.fps, 120.0);
        let off = Fg {
            running: FgRun::Off,
            off: Some(FgOff::NotStarted),
        };
        assert_eq!(frame_generation(&off, 1, 60.0), None);
        assert_eq!(frame_generation(&dlss, 1, 60.0), None, "off is no badge");
    }

    #[test]
    fn lows_need_a_hundred_frames_and_match_the_sorted_tail() {
        assert_eq!(lows(&[16.0; 99]), None);
        let times: Vec<f32> = (0..1000).map(|i| (i % 50 + 5) as f32).collect();
        let got = lows(&times).unwrap();
        let mut sorted = times.clone();
        sorted.sort_by(|a, b| b.total_cmp(a));
        let mean = |k: usize| sorted[..k].iter().sum::<f32>() / k as f32;
        assert_eq!(got.one_percent_ms, mean(10));
        assert_eq!(got.tenth_percent_ms, mean(1));
        assert_eq!(got.longest_ms, sorted[0]);
    }

    #[test]
    fn the_limiter_says_what_the_f1_menu_says() {
        let card = limiter(Some(Limit::Card), false).unwrap();
        assert_eq!(card.headline, victoria_core::i18n::text("look.limit.card"));
        assert_eq!(card.tip.as_deref(), Some(victoria_core::i18n::text("look.limit.card.advice")));
        assert!(!card.urgent);
        let card_fg = limiter(Some(Limit::Card), true).unwrap();
        assert_eq!(card_fg.tip.as_deref(), Some(victoria_core::i18n::text("look.limit.card.advice_fg")));
        assert_eq!(limiter(None, false), None);
        assert_eq!(limiter(Some(Limit::Cap), false).unwrap().headline, victoria_core::i18n::text("look.limit.cap"));
    }

    #[test]
    fn pipelines_count_made_and_loaded_together() {
        assert_eq!(pipelines([4, 10, 2, 42]), Pipelines { ready: 14, making: 2, queued: 40 });
        assert_eq!(pipelines([0, 0, 0, 0]), Pipelines { ready: 0, making: 0, queued: 0 });
    }

    #[test]
    fn a_compact_view_is_the_release_compact_panel() {
        let view = PerfView {
            version: version().to_owned(),
            fps: Some(62.0),
            frame_ms: Some(1000.0 / 62.0),
            frames_ms: vec![16.0; 120],
            frame_generation: None,
            render: Some(([1280, 720], [1920, 1080])),
            lows: None,
            limiter: None,
            full: None,
        };
        assert!(view.full.is_none());
        assert_eq!(view.version, env!("CARGO_PKG_VERSION"));
        let size = view.size();
        assert_eq!(size.width, 280.0, "the release compact panel's width");
        assert!(size.height > 80.0);
        let strip = paint(&view, 1080).expect("a picture");
        assert!(strip.0 > 0 && strip.1 > 0 && strip.2.len() == (strip.0 * strip.1) as usize);
    }
}
