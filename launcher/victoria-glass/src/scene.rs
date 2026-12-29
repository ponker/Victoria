// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's native live backdrop: a golden-hour beach, drawn straight on the GPU every frame.
//!
//! The sky, the low sun, drifting clouds, the sea, the wet sand and the palms framing the view are
//! plain antialiased shapes and soft glows over the window's own resolution, so they stay crisp at
//! any DPI. Only what should move is rebuilt each frame: the sun's glitter path on the water and on
//! the wet sand, the ripple streaks, the waves rolling to the shore and the slow sway of the palm
//! fronds. The palm geometry is built once and shared, so a frame costs a few thousand instanced
//! quads and no textures besides the shared glow.

use std::sync::OnceLock;

use rust_glass::Painter;
use rust_glass::prelude::*;

use crate::fx;

/// How many frames a second the live scene asks for. It is all GPU shapes, so this is a
/// smoothness budget rather than a CPU cost.
pub const FPS: f32 = 30.0;

/// Where the sky meets the sea, as a fraction of the window's height.
pub const HORIZON: f32 = 0.615;
/// Where the water leaves the wet sand.
pub const SHORE: f32 = 0.772;
/// The middle of the low sun, just above the horizon.
pub const SUN_X: f32 = 0.55;
pub const SUN_Y: f32 = 0.552;
/// The window's width for every one of its heights in the reference: the palms are built in this
/// world so their fronds keep their shape at any window size.
const ASPECT: f32 = 1.59;
/// Extra backdrop drawn past the window edges so glass at the border has something to bend.
const PAD: f32 = 24.0;

const TAU: f32 = std::f32::consts::TAU;

const SKY0: Color = Color::rgb(0.24, 0.28, 0.50);
const SKY1: Color = Color::rgb(0.42, 0.40, 0.60);
const SKY2: Color = Color::rgb(0.58, 0.41, 0.56);
const SKY3: Color = Color::rgb(0.76, 0.46, 0.50);
const SKY4: Color = Color::rgb(0.86, 0.55, 0.42);
const SKY5: Color = Color::rgb(0.92, 0.66, 0.43);

const SEA_TOP: Color = Color::rgb(0.54, 0.35, 0.45);
const SEA_MID: Color = Color::rgb(0.57, 0.42, 0.48);
const SEA_LOW: Color = Color::rgb(0.27, 0.31, 0.39);

const SAND0: Color = Color::rgb(0.44, 0.30, 0.29);
const SAND1: Color = Color::rgb(0.31, 0.21, 0.22);
const SAND2: Color = Color::rgb(0.14, 0.11, 0.13);
const SAND3: Color = Color::rgb(0.035, 0.032, 0.050);

const PALM: Color = Color::rgb(0.040, 0.038, 0.070);

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Paints the whole backdrop into the background layer. `glow` is the shared radial glow texture.
pub fn paint(p: &mut Painter, screen: Rect, time: f32, glow: ImageId) {
    let w = screen.width();
    let h = screen.height();
    let (left, top, right, bottom) = (screen.left(), screen.top(), screen.right(), screen.bottom());
    let world = screen.expand(PAD);
    let horizon = top + HORIZON * h;
    let shore = top + SHORE * h;
    let sun = vec2(left + SUN_X * w, top + SUN_Y * h);

    // ----- Sky ---------------------------------------------------------------------------
    p.fill(world, 0.0, SKY0);
    let sky_h = HORIZON * h;
    for (a, b, from, to) in [
        (0.0, 0.20, SKY0, SKY1),
        (0.20, 0.42, SKY1, SKY2),
        (0.42, 0.62, SKY2, SKY3),
        (0.62, 0.82, SKY3, SKY4),
        (0.82, 1.0, SKY4, SKY5),
    ] {
        let band = Rect::from_min_size(
            vec2(world.left(), top + a * sky_h),
            vec2(world.width(), (b - a) * sky_h + 1.0),
        );
        p.gradient(band, 0.0, from, to, vec2(0.0, 1.0));
    }

    // The afterglow, brightest where the sun went down and fading up into the violet.
    let breathe = 0.94 + 0.06 * (time * 0.35).sin();
    fx::glow(p, glow, vec2(sun.x + 0.02 * w, horizon), vec2(w * 1.22, h * 0.68), Color::rgba(1.0, 0.56, 0.34, 0.34 * breathe));
    fx::glow(p, glow, vec2(sun.x, horizon - 0.030 * h), vec2(w * 0.50, h * 0.36), Color::rgba(1.0, 0.76, 0.48, 0.56 * breathe));
    fx::glow(p, glow, vec2(left + 0.50 * w, horizon - 0.008 * h), vec2(w * 1.25, h * 0.095), Color::rgba(1.0, 0.66, 0.46, 0.24));
    // Wings of rose light spreading left and right along the horizon.
    fx::glow(p, glow, vec2(left + 0.22 * w, horizon - 0.02 * h), vec2(w * 0.42, h * 0.20), Color::rgba(0.95, 0.50, 0.52, 0.22));
    fx::glow(p, glow, vec2(left + 0.84 * w, horizon - 0.02 * h), vec2(w * 0.40, h * 0.22), Color::rgba(1.0, 0.58, 0.46, 0.26));

    // ----- Clouds ------------------------------------------------------------------------
    draw_clouds(p, glow, screen, time);

    // ----- Sun ---------------------------------------------------------------------------
    let r = 0.0275 * w;
    fx::glow(p, glow, sun, vec2(w * 0.20, h * 0.19), Color::rgba(1.0, 0.88, 0.62, 0.80 * breathe));
    p.fill(Rect::from_center_size(sun, Vec2::splat(r * 2.14)), Corner::Radius(r * 1.07), Color::rgba(1.0, 0.86, 0.60, 0.40));
    p.fill(Rect::from_center_size(sun, Vec2::splat(r * 2.0)), Corner::Radius(r), Color::rgba(1.0, 0.90, 0.68, 0.95));
    p.fill(
        Rect::from_center_size(sun - vec2(0.0, r * 0.06), Vec2::splat(r * 1.25)),
        Corner::Radius(r * 0.625),
        Color::rgba(1.0, 0.97, 0.86, 0.85),
    );
    // Thin wisps of cloud across the lower sun, soft enough not to cut it.
    fx::glow(p, glow, vec2(sun.x - 0.012 * w, sun.y + 0.020 * h), vec2(w * 0.21, h * 0.030), Color::rgba(0.72, 0.42, 0.46, 0.30));
    fx::glow(p, glow, vec2(sun.x + 0.038 * w, sun.y + 0.036 * h), vec2(w * 0.26, h * 0.034), Color::rgba(0.86, 0.50, 0.42, 0.30));

    // ----- Distant islet on the horizon, left of the sun -----------------------------------
    let ix = left + 0.468 * w;
    p.fill(
        Rect::from_min_size(vec2(ix - 0.036 * w, horizon - 0.0052 * h), vec2(0.072 * w, 0.0080 * h)),
        Corner::Radius(0.0040 * h),
        Color::rgba(0.20, 0.13, 0.20, 0.60),
    );
    p.fill(
        Rect::from_min_size(vec2(ix - 0.012 * w, horizon - 0.0105 * h), vec2(0.028 * w, 0.0120 * h)),
        Corner::Radius(0.0060 * h),
        Color::rgba(0.18, 0.12, 0.19, 0.64),
    );

    // ----- Sea ---------------------------------------------------------------------------
    let sea_h = shore + 0.03 * h - horizon;
    let mid = horizon + sea_h * 0.45;
    p.gradient(
        Rect::from_min_size(vec2(world.left(), horizon), vec2(world.width(), mid - horizon + 1.0)),
        0.0,
        SEA_TOP,
        SEA_MID,
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(world.left(), mid), vec2(world.width(), sea_h - (mid - horizon) + 1.0)),
        0.0,
        SEA_MID,
        SEA_LOW,
        vec2(0.0, 1.0),
    );
    // The horizon seam: a thin bright line where sky and water meet.
    p.gradient(
        Rect::from_min_size(vec2(world.left(), horizon - 0.003 * h), vec2(world.width(), 0.007 * h)),
        0.0,
        Color::rgba(1.0, 0.72, 0.50, 0.0),
        Color::rgba(1.0, 0.80, 0.58, 0.34),
        vec2(0.0, 1.0),
    );
    // Teal shallows gathering along the shoreline.
    fx::glow(p, glow, vec2(left + 0.50 * w, shore - 0.004 * h), vec2(w * 1.35, h * 0.060), Color::rgba(0.15, 0.43, 0.48, 0.46));
    // The sun's warm path across the water.
    fx::glow(p, glow, vec2(sun.x, horizon + sea_h * 0.42), vec2(w * 0.40, h * 0.29), Color::rgba(1.0, 0.58, 0.38, 0.34));
    fx::glow(p, glow, vec2(sun.x, horizon + sea_h * 0.36), vec2(w * 0.15, h * 0.31), Color::rgba(1.0, 0.74, 0.50, 0.40));

    draw_ripples(p, glow, screen, time);
    draw_glitter(p, glow, screen, time);

    // ----- Wet sand ----------------------------------------------------------------------
    p.gradient(
        Rect::from_min_size(vec2(world.left(), shore), vec2(world.width(), 0.055 * h + 1.0)),
        0.0,
        SAND0,
        SAND1,
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(world.left(), shore + 0.055 * h), vec2(world.width(), 0.10 * h + 1.0)),
        0.0,
        SAND1,
        SAND2,
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(world.left(), shore + 0.155 * h), vec2(world.width(), (bottom + PAD - shore - 0.155 * h).max(1.0))),
        0.0,
        SAND2,
        SAND3,
        vec2(0.0, 1.0),
    );
    // Sky glow and the sun's mirror image on the wet sand: the glossy reflection.
    fx::glow(p, glow, vec2(left + 0.40 * w, shore + 0.070 * h), vec2(w * 0.92, h * 0.18), Color::rgba(0.96, 0.52, 0.58, 0.28));
    fx::glow(p, glow, vec2(sun.x, shore + 0.058 * h), vec2(w * 0.92, h * 0.16), Color::rgba(1.0, 0.56, 0.40, 0.38));
    fx::glow(p, glow, vec2(sun.x, shore + 0.12 * h), vec2(w * 0.30, h * 0.34), Color::rgba(1.0, 0.62, 0.42, 0.46));
    fx::glow(p, glow, vec2(sun.x, shore + 0.075 * h), vec2(w * 0.095, h * 0.32), Color::rgba(1.0, 0.82, 0.58, 0.44));
    draw_sand_glints(p, glow, screen, time);

    // ----- Waves breaking on the shore ---------------------------------------------------
    draw_waves(p, glow, screen, time);

    // ----- Palms framing the view --------------------------------------------------------
    let breeze = time * 0.55;
    for s in palm_strokes() {
        let dx = s.sway * (breeze + s.phase).sin();
        let a = vec2(left + (s.a[0] + dx) * w, top + s.a[1] * h);
        let b = vec2(left + (s.b[0] + dx) * w, top + s.b[1] * h);
        p.line(a, b, (s.width * h).max(0.9), PALM.alpha(s.alpha));
    }

    // ----- Vignette ----------------------------------------------------------------------
    // The left side falls into palm shadow so the hero column reads cleanly over it.
    p.gradient(
        Rect::from_min_size(vec2(world.left(), top), vec2(w * 0.46 + PAD, h)),
        0.0,
        Color::black(0.56),
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        vec2(1.0, 0.0),
    );
    // The foreground beach falls away into dusk.
    p.gradient(
        Rect::from_min_size(vec2(world.left(), bottom - 0.20 * h), vec2(world.width(), 0.20 * h + PAD)),
        0.0,
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        Color::black(0.64),
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(world.left(), top), vec2(world.width(), 0.09 * h)),
        0.0,
        Color::black(0.22),
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(right - 0.05 * w, top), vec2(0.05 * w + PAD, h)),
        0.0,
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        Color::black(0.16),
        vec2(1.0, 0.0),
    );
}

/// Soft drifting cloud banks: violet overhead, rose and orange near the sunset, each lit along its
/// underside as the low sun catches it.
fn draw_clouds(p: &mut Painter, glow: ImageId, screen: Rect, time: f32) {
    let w = screen.width();
    let h = screen.height();
    let (left, top) = (screen.left(), screen.top());
    // (base x, height in the sky 0..1, width, height, drift speed, puffs)
    let banks: [(f32, f32, f32, f32, f32, u32); 13] = [
        (0.16, 0.10, 0.34, 0.085, 0.0020, 6),
        (0.50, 0.07, 0.26, 0.070, 0.0026, 5),
        (0.72, 0.12, 0.26, 0.080, 0.0030, 6),
        (0.92, 0.06, 0.22, 0.070, 0.0022, 5),
        (0.42, 0.22, 0.32, 0.085, 0.0036, 6),
        (0.66, 0.30, 0.28, 0.080, 0.0042, 6),
        (0.32, 0.42, 0.34, 0.080, 0.0050, 6),
        (0.76, 0.46, 0.30, 0.075, 0.0044, 6),
        (0.10, 0.50, 0.26, 0.072, 0.0038, 5),
        (0.57, 0.55, 0.22, 0.045, 0.0030, 4),
        (0.04, 0.27, 0.22, 0.075, 0.0040, 5),
        (0.95, 0.35, 0.22, 0.072, 0.0048, 5),
        (0.86, 0.55, 0.26, 0.050, 0.0034, 4),
    ];
    for (b, (bx, by, bw, bh, speed, puffs)) in banks.into_iter().enumerate() {
        let b = b as u32;
        let span = 1.0 + bw * 2.0;
        let x = (bx + time * speed).rem_euclid(span) - bw;
        let cx = left + x * w;
        let cy = top + by * HORIZON * h;
        let k = by.clamp(0.0, 1.0);
        // Higher clouds are violet; the ones near the horizon catch the sunset.
        let body = fx::mix(Color::rgb(0.26, 0.22, 0.45), Color::rgb(0.50, 0.27, 0.42), k);
        let rim = fx::mix(Color::rgb(0.92, 0.48, 0.56), Color::rgb(1.0, 0.68, 0.42), k);
        for puff in 0..puffs {
            let t = (puff as f32 + 0.5) / puffs as f32;
            let h1 = fx::hash(b * 7 + puff, 13);
            let h2 = fx::hash(b * 5 + puff, 17);
            let h3 = fx::hash(b * 3 + puff, 19);
            let arch = 1.0 - 0.55 * (t * 2.0 - 1.0).abs();
            let px = cx + (t - 0.5) * bw * w * 1.18;
            let py = cy + (h1 - 0.5) * bh * h * 0.55 - arch * bh * h * 0.25;
            let pw = bw * w * (0.34 + 0.16 * h2);
            let ph = bh * h * (0.95 + 0.55 * h3) * 1.75;
            fx::glow(p, glow, vec2(px, py), vec2(pw, ph), body.alpha((0.23 + 0.15 * h2) * (0.80 + 0.30 * k) * (0.75 + 0.25 * arch)));
            fx::glow(
                p,
                glow,
                vec2(px + pw * 0.03, py + ph * 0.34),
                vec2(pw * 0.92, ph * 0.44),
                rim.alpha((0.13 + 0.17 * k) * (0.62 + 0.38 * h3) * (0.6 + 0.4 * arch)),
            );
        }
    }
}

/// Slow ripple streaks drifting across the open water, warm near the sun and cool away from it.
fn draw_ripples(p: &mut Painter, glow: ImageId, screen: Rect, time: f32) {
    let w = screen.width();
    let h = screen.height();
    let (left, top) = (screen.left(), screen.top());
    let horizon = top + HORIZON * h;
    let band = (SHORE - HORIZON) * h;
    let sx = left + SUN_X * w;
    for i in 0..20u32 {
        let fy = 0.05 + 0.86 * fx::hash(i, 31);
        let y = horizon + fy * band;
        let speed = 0.006 + 0.011 * fx::hash(i, 41);
        let x = left + w * ((fx::hash(i, 37) + time * speed).rem_euclid(1.3) - 0.15);
        let len = w * (0.09 + 0.22 * fx::hash(i, 43));
        let thick = h * (0.005 + 0.009 * fx::hash(i, 47));
        let tw = 0.55 + 0.45 * (time * (0.6 + 0.8 * fx::hash(i, 59)) + fx::hash(i, 61) * TAU).sin();
        let alpha = (0.05 + 0.10 * fx::hash(i, 53)) * tw * (0.5 + 0.5 * fx::hash(i, 67));
        let t = ((x + len * 0.5 - sx) / (0.46 * w)).abs().clamp(0.0, 1.0);
        let color = fx::mix(Color::rgb(1.0, 0.72, 0.55), Color::rgb(0.52, 0.66, 0.86), t);
        fx::glow(p, glow, vec2(x + len * 0.5, y), vec2(len, thick), color.alpha(alpha.max(0.0)));
    }
}

/// The sun's glitter path on the water: flat flecks and pinpoints that widen and dim with distance
/// from the horizon, each twinkling on its own clock.
fn draw_glitter(p: &mut Painter, glow: ImageId, screen: Rect, time: f32) {
    let w = screen.width();
    let h = screen.height();
    let (left, top) = (screen.left(), screen.top());
    let sx = left + SUN_X * w;
    let horizon = top + HORIZON * h;
    let band = (SHORE - HORIZON) * h;
    for i in 0..54u32 {
        let d = ((i as f32 + 0.5) / 54.0).powf(1.3);
        let y = horizon + d * band * 0.94;
        let spread = (0.014 + 0.120 * d) * w;
        let off = (fx::hash(i, 7) * 2.0 - 1.0) * spread;
        let wob = 0.006 * w * (time * 0.45 + fx::hash(i, 29) * TAU).sin();
        let width = w * (0.012 + 0.030 * d) * (0.55 + 0.65 * fx::hash(i, 11));
        let height = h * (0.0038 + 0.0050 * d) * (0.7 + 0.5 * fx::hash(i, 12));
        let tw = 0.55 + 0.45 * (time * (1.1 + 2.4 * fx::hash(i, 13)) + fx::hash(i, 17) * TAU).sin();
        let alpha = (0.30 + 0.45 * fx::hash(i, 19)) * tw * (1.0 - 0.40 * d);
        let color = fx::mix(Color::rgb(1.0, 0.76, 0.48), Color::rgb(1.0, 0.93, 0.76), fx::hash(i, 23));
        fx::glow(p, glow, vec2(sx + off + wob, y), vec2(width, height), color.alpha(alpha.max(0.0)));
    }
    for i in 0..9u32 {
        let d = fx::hash(i, 31).powf(2.0) * 0.30;
        let off = (fx::hash(i, 37) * 2.0 - 1.0) * (0.018 + 0.05 * d) * w;
        let flick =
            (0.30 + 0.70 * (time * (2.0 + 3.0 * fx::hash(i, 41)) + fx::hash(i, 43) * TAU).sin().max(0.0)).powi(2);
        fx::glow(
            p,
            glow,
            vec2(sx + off, horizon + d * band),
            Vec2::splat(w * 0.010 * (0.6 + 0.6 * fx::hash(i, 47))),
            Color::rgba(1.0, 0.95, 0.82, 0.55 * flick),
        );
    }
}

/// The mirror of the sunset on the wet sand: glossy glints and slow sheen bands below the shore.
fn draw_sand_glints(p: &mut Painter, glow: ImageId, screen: Rect, time: f32) {
    let w = screen.width();
    let h = screen.height();
    let (left, top) = (screen.left(), screen.top());
    let sx = left + SUN_X * w;
    let shore = top + SHORE * h;
    for i in 0..22u32 {
        let d = (i as f32 + 0.5) / 22.0;
        let y = shore + (0.006 + 0.150 * d.powf(1.25)) * h;
        let spread = (0.014 + 0.085 * d) * w;
        let off = (fx::hash(i, 73) * 2.0 - 1.0) * spread;
        let wob = 0.008 * w * (time * 0.35 + fx::hash(i, 79) * TAU).sin();
        let width = w * (0.014 + 0.030 * d) * (0.6 + 0.6 * fx::hash(i, 83));
        let height = h * (0.0045 + 0.0070 * d);
        let tw = 0.55 + 0.45 * (time * (0.7 + 1.3 * fx::hash(i, 89)) + fx::hash(i, 97) * TAU).sin();
        let alpha = (0.16 + 0.22 * fx::hash(i, 101)) * tw * (1.0 - 0.55 * d);
        let color = fx::mix(Color::rgb(1.0, 0.62, 0.42), Color::rgb(1.0, 0.86, 0.62), fx::hash(i, 103));
        fx::glow(
            p,
            glow,
            vec2(sx + off + wob, y),
            vec2(width.max(6.0), height.max(2.0)),
            color.alpha(alpha.max(0.0)),
        );
    }
    for i in 0..5u32 {
        let d = 0.035 + 0.115 * fx::hash(i, 107);
        let y = shore + d * h;
        let x = left + w * ((fx::hash(i, 109) + time * (0.002 + 0.003 * fx::hash(i, 113))).rem_euclid(1.4) - 0.2);
        let len = w * (0.25 + 0.30 * fx::hash(i, 127));
        fx::glow(
            p,
            glow,
            vec2(x + len * 0.5, y),
            vec2(len, h * 0.022),
            Color::rgba(1.0, 0.62, 0.55, 0.07 + 0.05 * fx::hash(i, 131)),
        );
    }
}

/// The shoreline's slow wobble, in fractions of the window height.
fn shore_wave(nx: f32, time: f32, seed: f32) -> f32 {
    SHORE + 0.004 * (nx * 9.0 + seed + time * 0.25).sin() + 0.0025 * (nx * 21.0 - seed * 1.7 - time * 0.18).sin()
}

/// Waves rolling in from the deeper water to break on the shore, with the lacy foam they leave.
fn draw_waves(p: &mut Painter, glow: ImageId, screen: Rect, time: f32) {
    let w = screen.width();
    let h = screen.height();
    let (left, top) = (screen.left(), screen.top());
    let band = (SHORE - HORIZON) * h;
    // Two breakers roll in, one behind the other; the nearer one is stronger.
    for k in 0..2u32 {
        let phase = (time * (0.075 + 0.012 * k as f32) + k as f32 * 0.43).rem_euclid(1.0);
        let life = smooth(0.05, 0.22, phase) * (1.0 - smooth(0.82, 1.0, phase));
        if life <= 0.01 {
            continue;
        }
        let start = 0.50 + k as f32 * 0.16;
        let base = top + HORIZON * h + band * (start + (1.0 - start) * phase);
        let amp = band * (0.020 + 0.028 * phase);
        let y_at = |nx: f32| -> f32 {
            base + amp * (nx * 7.5 + time * 0.38 + k as f32 * 2.3).sin()
                + amp * 0.42 * (nx * 19.0 - time * 0.30 + k as f32 * 4.1).sin()
        };
        let width = (h * (0.0030 + 0.0026 * phase)).max(1.2);
        // The wave's body: teal water riding up behind the crest, with a soft foam glow on it.
        let mut nx = 0.0;
        while nx < 1.02 {
            let seg = nx + 0.04;
            let y = y_at(seg);
            let l = 0.55 + 0.45 * (nx * 13.0 + time * 0.3 + k as f32 * 1.7).sin();
            fx::glow(
                p,
                glow,
                vec2(left + seg * w, y + 0.008 * h),
                vec2(w * 0.20, h * (0.040 + 0.020 * phase)),
                Color::rgba(0.12, 0.44, 0.47, 0.40 * life * l),
            );
            fx::glow(
                p,
                glow,
                vec2(left + seg * w, y),
                vec2(w * 0.17, h * 0.026),
                Color::rgba(0.95, 0.80, 0.82, 0.22 * life * l),
            );
            nx += 0.04;
        }
        // The foam line: short pieces with varying weight so it breaks and thins naturally.
        let mut nx = -0.02;
        while nx < 1.02 {
            let l = 0.35 + 0.65 * (0.5 + 0.5 * (nx * 17.0 + k as f32 * 3.0 + time * 0.55).sin());
            let a = vec2(left + nx * w, y_at(nx));
            let b = vec2(left + (nx + 0.024) * w, y_at(nx + 0.024));
            p.line(a, b, width * (0.6 + 0.5 * l), Color::rgba(1.0, 0.90, 0.86, 0.50 * life * l));
            nx += 0.026;
        }
    }
    // The lacy foam left at the shoreline, breathing slowly, with a thinner backwash line below it.
    let step = 0.022;
    let mut nx = -0.01;
    let mut n = 0u32;
    while nx < 1.01 {
        let y0 = shore_wave(nx, time, 1.3);
        let y1 = shore_wave(nx + step, time, 1.3);
        let shimmer = 0.35 + 0.65 * (0.5 + 0.5 * (time * 0.8 + nx * 19.0).sin());
        let a = vec2(left + nx * w, top + y0 * h);
        let b = vec2(left + (nx + step) * w, top + y1 * h);
        p.line(a, b, (h * 0.0036).max(1.3), Color::rgba(1.0, 0.90, 0.88, 0.36 * shimmer));
        let yb0 = y0 + 0.015 + 0.004 * (time * 0.6 + nx * 17.0).sin();
        let yb1 = y1 + 0.015 + 0.004 * (time * 0.6 + (nx + step) * 17.0).sin();
        p.line(
            vec2(a.x, top + yb0 * h),
            vec2(b.x, top + yb1 * h),
            (h * 0.0024).max(1.0),
            Color::rgba(0.98, 0.84, 0.84, 0.18 * (1.0 - 0.5 * shimmer)),
        );
        if n % 4 == 0 {
            fx::glow(
                p,
                glow,
                vec2(left + nx * w, top + y0 * h),
                vec2(w * 0.11, h * 0.020),
                Color::rgba(1.0, 0.88, 0.86, 0.12 * shimmer),
            );
        }
        nx += step;
        n += 1;
    }
}

/// One stroke of a palm silhouette: two points in window fractions and a width in window heights.
struct Stroke {
    a: [f32; 2],
    b: [f32; 2],
    width: f32,
    alpha: f32,
    /// How far this stroke moves sideways at the fullest sway, as a fraction of the window width.
    sway: f32,
    phase: f32,
}

/// The palm silhouettes, built once: the big crown leaning in from the top-left corner, a smaller
/// one below it, the crown and trunk on the right, and the tiny palms on the distant islet.
fn palm_strokes() -> &'static [Stroke] {
    static STROKES: OnceLock<Vec<Stroke>> = OnceLock::new();
    STROKES.get_or_init(build_palms)
}

fn build_palms() -> Vec<Stroke> {
    let mut out = Vec::new();
    // Fronds are given in aspect-corrected units of window height: (tip x, tip y, droop, leaflet
    // length). The crown sits at the first point and each tip reaches out from it.

    // Left palm: a broad crown leaning in from the top-left corner.
    let lc = [0.115, 0.030];
    for (i, (tip, droop, leaf)) in [
        ([0.80, 0.10], 0.20, 0.066),
        ([0.86, 0.27], 0.25, 0.070),
        ([0.68, 0.46], 0.18, 0.068),
        ([0.42, 0.60], 0.12, 0.062),
        ([0.16, 0.63], 0.06, 0.056),
        ([0.00, 0.50], 0.05, 0.052),
        ([-0.14, 0.30], 0.06, 0.056),
        ([-0.10, 0.12], 0.08, 0.058),
        ([0.30, 0.00], 0.15, 0.064),
        ([0.52, 0.03], 0.17, 0.066),
        ([0.22, -0.11], 0.10, 0.060),
        ([-0.03, -0.07], 0.08, 0.056),
    ]
    .into_iter()
    .enumerate()
    {
        push_frond(&mut out, lc, tip, droop, leaf, fx::hash(i as u32 + 1, 3) * TAU, 0.95, 10 + i as u32 * 3);
    }
    push_trunk(&mut out, [-0.02, 0.80], lc, 0.10, 0.030, 0.017, 0.95);

    // A smaller palm below it on the left edge.
    let sc = [0.01, 0.355];
    for (i, (tip, droop, leaf)) in [
        ([0.36, 0.42], 0.08, 0.050),
        ([0.30, 0.56], 0.06, 0.048),
        ([0.12, 0.64], 0.04, 0.042),
        ([-0.06, 0.56], 0.03, 0.040),
        ([0.20, 0.33], 0.06, 0.046),
        ([0.02, 0.32], 0.04, 0.038),
    ]
    .into_iter()
    .enumerate()
    {
        push_frond(&mut out, sc, tip, droop, leaf, fx::hash(i as u32 + 21, 5) * TAU, 0.92, 60 + i as u32 * 3);
    }

    // Right palm: the crown sits just off the top-right corner, so its fronds reach in across the
    // sky while the trunk drops down the right side behind the boxes.
    let rc = [1.66, 0.030];
    for (i, (tip, droop, leaf)) in [
        ([1.12, 0.10], 0.16, 0.066),
        ([1.06, 0.27], 0.21, 0.070),
        ([1.18, 0.46], 0.16, 0.066),
        ([1.36, 0.60], 0.10, 0.060),
        ([1.58, 0.62], 0.06, 0.054),
        ([1.30, 0.00], 0.12, 0.062),
        ([1.44, 0.13], 0.15, 0.066),
        ([1.00, 0.21], 0.16, 0.066),
        ([1.22, 0.30], 0.18, 0.068),
        ([1.47, 0.33], 0.13, 0.066),
    ]
    .into_iter()
    .enumerate()
    {
        push_frond(&mut out, rc, tip, droop, leaf, fx::hash(i as u32 + 41, 7) * TAU, 0.95, 110 + i as u32 * 3);
    }
    push_trunk(&mut out, rc, [1.555, 0.82], -0.06, 0.030, 0.016, 0.95);

    // The tiny palms on the islet, left of the sun: a thin trunk under a small drooping crown.
    // Their heights are window fractions too, so they stand on the horizon line.
    let islet_y = HORIZON;
    for (tx, height, leaf) in [(0.727, 0.014, 0.014), (0.744, 0.021, 0.016), (0.760, 0.013, 0.013)] {
        let base = [tx, islet_y];
        let crown = [tx, islet_y - height];
        for (dx, dy) in [(-1.7f32, 0.5f32), (-0.8, -0.9), (0.9, -0.8), (1.6, 0.6)] {
            let tip = [crown[0] + leaf * dx, crown[1] + leaf * dy];
            push_simple(&mut out, crown, tip, 0.0026, 0.75, 0.0, 0.0);
        }
        push_simple(&mut out, crown, base, 0.0024, 0.75, 0.0, 0.0);
    }
    out
}

/// Appends one palm frond: a tapered rib along a drooping curve, fringed on both sides with
/// leaflets that sweep forward and hang, densest and longest around the middle of the frond.
#[allow(clippy::too_many_arguments)]
fn push_frond(
    out: &mut Vec<Stroke>,
    crown: [f32; 2],
    tip: [f32; 2],
    droop: f32,
    leaf: f32,
    phase: f32,
    alpha: f32,
    seed: u32,
) {
    const N: usize = 18;
    let ctrl = [(crown[0] + tip[0]) * 0.5, (crown[1] + tip[1]) * 0.5 + droop];
    let at = |t: f32| -> [f32; 2] {
        let m = 1.0 - t;
        [
            m * m * crown[0] + 2.0 * m * t * ctrl[0] + t * t * tip[0],
            m * m * crown[1] + 2.0 * m * t * ctrl[1] + t * t * tip[1],
        ]
    };
    let push = |out: &mut Vec<Stroke>, a: [f32; 2], b: [f32; 2], width: f32, weight: f32| {
        out.push(Stroke {
            a: [a[0] / ASPECT, a[1]],
            b: [b[0] / ASPECT, b[1]],
            width,
            alpha,
            sway: 0.0075 * weight,
            phase,
        });
    };
    // The rib: tapered pieces from the crown to the tip.
    for i in 0..N {
        let t0 = i as f32 / N as f32;
        let t1 = (i + 1) as f32 / N as f32;
        let tm = (t0 + t1) * 0.5;
        push(out, at(t0), at(t1), 0.0062 * (1.0 - 0.72 * tm), tm * tm);
    }
    // The leaflets: two per node on each side, swept toward the tip and sagging with their weight.
    for i in 1..N {
        let t = i as f32 / N as f32;
        let p = at(t);
        let q = at((t + 0.04).min(1.0));
        let mut dir = [q[0] - p[0], q[1] - p[1]];
        let dl = (dir[0] * dir[0] + dir[1] * dir[1]).sqrt().max(1e-6);
        dir = [dir[0] / dl, dir[1] / dl];
        let normal = [-dir[1], dir[0]];
        let shape = (std::f32::consts::PI * t.powf(0.90)).sin().max(0.0);
        let weight = t * t;
        for side in [-1.0f32, 1.0] {
            for half in 0..2u32 {
                let jitter = fx::hash(seed + i as u32 * 4 + half, 71);
                let len = leaf * shape.powf(0.60) * (0.78 + 0.34 * jitter)
                    + if half == 0 { 0.004 } else { 0.0 };
                // Each leaflet leaves the rib swept forward and hangs down a little more at its end.
                let v = [
                    dir[0] * 0.92 + normal[0] * side * 0.80,
                    dir[1] * 0.92 + normal[1] * side * 0.80 + 0.58,
                ];
                let vl = (v[0] * v[0] + v[1] * v[1]).sqrt().max(1e-6);
                let start = [p[0] + dir[0] * half as f32 * 0.35 * len, p[1] + dir[1] * half as f32 * 0.35 * len];
                let end = [start[0] + v[0] / vl * len, start[1] + v[1] / vl * len];
                push(out, start, end, 0.0038 * (0.78 + 0.22 * (1.0 - t)), weight);
            }
        }
    }
}

/// A curved, tapering trunk from `base` up to `top`, bending sideways by `bend`.
fn push_trunk(out: &mut Vec<Stroke>, base: [f32; 2], top: [f32; 2], bend: f32, w0: f32, w1: f32, alpha: f32) {
    const N: usize = 7;
    let ctrl = [(base[0] + top[0]) * 0.5 + bend, (base[1] + top[1]) * 0.5];
    let at = |t: f32| -> [f32; 2] {
        let m = 1.0 - t;
        [
            m * m * base[0] + 2.0 * m * t * ctrl[0] + t * t * top[0],
            m * m * base[1] + 2.0 * m * t * ctrl[1] + t * t * top[1],
        ]
    };
    for i in 0..N {
        let t0 = i as f32 / N as f32;
        let t1 = (i + 1) as f32 / N as f32;
        let a = at(t0);
        let b = at(t1);
        out.push(Stroke {
            a: [a[0] / ASPECT, a[1]],
            b: [b[0] / ASPECT, b[1]],
            width: w0 + (w1 - w0) * t0,
            alpha,
            sway: 0.0012 * (1.0 - t0),
            phase: 0.7,
        });
    }
}

fn push_simple(out: &mut Vec<Stroke>, a: [f32; 2], b: [f32; 2], width: f32, alpha: f32, sway: f32, phase: f32) {
    out.push(Stroke { a: [a[0] / ASPECT, a[1]], b: [b[0] / ASPECT, b[1]], width, alpha, sway, phase });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palms_are_a_full_framing_stand() {
        let all = palm_strokes();
        assert!(all.len() > 1500, "expected a full set of fronds and leaflets, got {}", all.len());
        assert!(all.iter().all(|s| s.a[0].is_finite() && s.a[1].is_finite() && s.b[0].is_finite() && s.b[1].is_finite()));
        // The left crown reaches in from the left, the right crown from the right.
        assert!(all.iter().any(|s| s.a[0] > 0.30 && s.a[1] < 0.45), "the left palm should reach across the sky");
        assert!(all.iter().any(|s| s.a[0] < 0.76 && s.a[0] > 0.55 && s.a[1] < 0.45), "the right palm should reach across the sky");
        // Nothing of the palms is painted in the middle of the open water under the sun.
        let in_sun_path = all
            .iter()
            .filter(|s| (0.48..0.62).contains(&s.a[0]) && (0.55..0.74).contains(&s.a[1]))
            .count();
        assert_eq!(in_sun_path, 0, "the sun's path on the water stays clear of the palms");
    }

    #[test]
    fn the_sun_sits_low_over_the_water() {
        assert!(SUN_Y < HORIZON, "the sun is above the horizon line");
        assert!(HORIZON - SUN_Y < 0.08, "the sun is low, near the horizon");
        assert!(SUN_X > 0.35 && SUN_X < 0.75, "the sun sits near the middle, a little right");
        assert!(HORIZON < SHORE, "the sea lies between the horizon and the shore");
        assert!(SHORE < 0.85, "the wet sand leaves room for the shore and its reflections");
    }

    #[test]
    fn the_shoreline_stays_inside_its_band() {
        for i in 0..=200 {
            let nx = i as f32 / 200.0;
            for t in [0.0, 1.3, 5.9] {
                let y = shore_wave(nx, t, 1.3);
                assert!(y > SHORE - 0.010 && y < SHORE + 0.012, "shore foam drifted to {y} at x {nx}");
            }
        }
    }
}
