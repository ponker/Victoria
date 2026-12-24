// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's native live backdrop: a Miami sunset drawn straight on the GPU every frame.
//!
//! It keeps the palette and composition of the old per-pixel renderer in [`crate::sunset`] — indigo
//! sky and peach horizon, dark towers with lit windows, and a raised causeway with traffic — but
//! draws the scene as antialiased vector shapes over the window's own resolution instead of
//! stretching a small CPU-generated bitmap. Edges stay crisp at any DPI, the motion runs smoothly,
//! and the stars are individual twinkling points with halos instead of rasterised blocks.

use std::sync::OnceLock;

use rust_glass::Painter;
use rust_glass::prelude::*;

use crate::fx;

/// How many frames a second the live scene asks for. It is all GPU shapes now, so this is a
/// smoothness budget rather than a CPU rasterisation cost.
pub const FPS: f32 = 30.0;

/// Where the city stands in the frame, and so where the causeway starts.
const HORIZON: f32 = 0.62;
/// How far down the frame the star field survives.
const CLEAR: f32 = 0.40;
/// Extra backdrop drawn past the window edges so glass at the border has something to bend.
const PAD: f32 = 24.0;

const INDIGO: Color = Color::rgb(0.106, 0.129, 0.310);
const VIOLET: Color = Color::rgb(0.322, 0.243, 0.451);
const ROSE: Color = Color::rgb(0.722, 0.478, 0.435);
const PEACH: Color = Color::rgb(0.965, 0.729, 0.514);

/// The same eighteen towers as the old renderer: left edge, width and height as a fraction of the
/// frame, and how many window columns each shows.
const TOWERS: [(f32, f32, f32, u32); 18] = [
    (0.015, 0.062, 0.26, 4), (0.086, 0.044, 0.19, 3), (0.138, 0.070, 0.32, 5),
    (0.214, 0.036, 0.16, 3), (0.256, 0.078, 0.37, 5), (0.342, 0.052, 0.24, 4),
    (0.400, 0.090, 0.44, 6), (0.498, 0.058, 0.28, 4), (0.562, 0.040, 0.17, 3),
    (0.608, 0.084, 0.40, 6), (0.700, 0.048, 0.22, 3), (0.754, 0.072, 0.34, 5),
    (0.832, 0.038, 0.15, 3), (0.876, 0.088, 0.42, 6), (0.096, 0.052, 0.22, 4),
    (0.462, 0.044, 0.18, 3), (0.646, 0.050, 0.21, 4), (0.936, 0.060, 0.30, 4),
];

struct Star {
    nx: f32,
    ny: f32,
    radius: f32,
    brightness: f32,
    speed: f32,
    phase: f32,
    warmth: f32,
    halo: f32,
}

/// The star catalogue, built once from deterministic hashes so every run has the same sky.
fn stars() -> &'static [Star] {
    static STARS: OnceLock<Vec<Star>> = OnceLock::new();
    STARS.get_or_init(|| {
        const GX: u32 = 36;
        const GY: u32 = 18;
        let mut out = Vec::new();
        for gy in 0..GY {
            for gx in 0..GX {
                let cell = fx::hash(gx.wrapping_mul(29) + 11, gy.wrapping_mul(37) + 5);
                if cell < 0.40 {
                    continue;
                }
                let nx = (gx as f32 + 0.10 + 0.80 * fx::hash(gx + 13, gy + 3)) / GX as f32;
                let ny = (gy as f32 + 0.10 + 0.80 * fx::hash(gx + 7, gy + 19)) / GY as f32;
                if ny >= CLEAR {
                    continue;
                }
                let mag = ((cell - 0.40) / 0.60).powf(2.0);
                out.push(Star {
                    nx,
                    ny,
                    radius: 0.55 + mag * 1.85,
                    brightness: (0.38 + 0.57 * mag + 0.05 * fx::hash(gx + 23, gy + 29)).min(1.0),
                    speed: 0.8 + fx::hash(gx + 31, gy + 41) * 3.4,
                    phase: fx::hash(gx + 43, gy + 47) * std::f32::consts::TAU,
                    warmth: fx::hash(gx + 53, gy + 59) * (0.35 + 0.65 * ny / CLEAR),
                    halo: if mag > 0.26 { (mag - 0.26) / 0.74 } else { 0.0 },
                });
            }
        }
        out
    })
}

fn star_alpha(star: &Star, time: f32) -> f32 {
    let twinkle = 0.76 + 0.24 * (time * star.speed + star.phase).sin();
    let flutter = 0.90 + 0.10 * (time * star.speed * 2.3 + star.phase * 1.7).sin();
    let high = 1.0 - (star.ny / CLEAR).powf(1.7);
    (star.brightness * twinkle * flutter * high * 0.96).clamp(0.0, 1.0)
}

fn star_color(star: &Star) -> Color {
    let cool = Color::rgb(0.80, 0.89, 1.0);
    let warm = Color::rgb(1.0, 0.91, 0.78);
    fx::mix(cool, warm, star.warmth * 0.75)
}

struct Shooting {
    head: Vec2,
    tail: Vec2,
    fade: f32,
}

/// A shooting star crossing the sky just now, if one is due.
fn shooting_star(time: f32) -> Option<Shooting> {
    for s in 0..3u32 {
        let period = 26.0 + fx::hash(s, 3) * 34.0;
        let phase = fx::hash(s, 9) * period;
        let local = (time + phase).rem_euclid(period);
        let life = 0.65 + fx::hash(s, 5) * 0.55;
        if local > life {
            continue;
        }
        let t = local / life;
        let x0 = 0.12 + fx::hash(s, 1) * 0.62;
        let y0 = 0.03 + fx::hash(s, 2) * 0.09;
        let dx = 0.22 + fx::hash(s, 4) * 0.16;
        let dy = 0.20 + fx::hash(s, 6) * 0.18;
        let head = vec2(x0 + dx * t, y0 + dy * t);
        let behind = (t - 0.34).max(0.0);
        let tail = vec2(x0 + dx * behind, y0 + dy * behind);
        return Some(Shooting { head, tail, fade: (1.0 - t).powf(0.65) });
    }
    None
}

/// Paints the whole backdrop into the background layer. `glow` is the shared radial glow texture.
pub fn paint(p: &mut Painter, screen: Rect, time: f32, glow: ImageId) {
    let w = screen.width();
    let h = screen.height();
    let left = screen.left();
    let top = screen.top();
    let right = screen.right();
    let bottom = screen.bottom();
    let world = screen.expand(PAD);
    let horizon_y = top + HORIZON * h;
    let scale = (h / 860.0).clamp(0.72, 1.45);

    // ----- Sky ---------------------------------------------------------------------------
    p.fill(world, 0.0, INDIGO);
    let sky_h = HORIZON * h;
    let stops = [
        (0.0, 0.45, INDIGO, VIOLET),
        (0.45, 0.80, VIOLET, ROSE),
        (0.80, 1.0, ROSE, PEACH),
    ];
    for (a, b, from, to) in stops {
        let band = Rect::from_min_size(
            vec2(world.left(), top + a * sky_h),
            vec2(world.width(), (b - a) * sky_h + 1.0),
        );
        p.gradient(band, 0.0, from, to, vec2(0.0, 1.0));
    }

    // Afterglow, centred where the sun went down, breathing very slightly.
    let breathe = 0.94 + 0.06 * (time * 0.35).sin();
    let sun_x = left + 0.68 * w;
    fx::glow(
        p,
        glow,
        vec2(sun_x, horizon_y),
        vec2(w * 1.08, h * 0.68),
        Color::rgba(1.0, 0.70, 0.46, 0.36 * breathe),
    );
    fx::glow(
        p,
        glow,
        vec2(sun_x, horizon_y - 0.01 * h),
        vec2(w * 0.44, h * 0.28),
        Color::rgba(1.0, 0.85, 0.62, 0.46 * breathe),
    );
    // A low warm haze slab sitting right on the horizon line.
    fx::glow(
        p,
        glow,
        vec2(left + 0.58 * w, horizon_y - 0.004 * h),
        vec2(w * 1.15, h * 0.20),
        Color::rgba(1.0, 0.66, 0.50, 0.20),
    );

    // Soft drifting cloud banks, lit from underneath by the sunset.
    for (i, (base_x, base_y, width, height, speed)) in [
        (0.04, 0.15, 0.32, 0.028, 0.0036f32),
        (0.58, 0.10, 0.25, 0.022, 0.0026),
        (0.28, 0.24, 0.40, 0.034, 0.0050),
        (0.80, 0.26, 0.27, 0.027, 0.0042),
        (0.00, 0.34, 0.26, 0.025, 0.0044),
        (0.50, 0.37, 0.36, 0.032, 0.0034),
        (0.15, 0.45, 0.22, 0.020, 0.0060),
        (0.73, 0.47, 0.25, 0.021, 0.0046),
        (0.91, 0.20, 0.20, 0.020, 0.0052),
    ]
    .into_iter()
    .enumerate()
    {
        let i = i as u32;
        let span = 1.0 + width * 2.0;
        let x = (base_x + time * speed).rem_euclid(span) - width;
        let cx = left + x * w;
        let cy = top + base_y * h;
        let lit = (base_y / HORIZON).clamp(0.0, 1.0).powf(1.5);
        let body = fx::mix(Color::rgb(0.17, 0.14, 0.30), Color::rgb(0.58, 0.35, 0.43), lit);
        let warm = fx::mix(Color::rgb(0.52, 0.31, 0.44), Color::rgb(1.0, 0.63, 0.49), lit);
        for puff in 0..5u32 {
            let t = puff as f32 / 4.0;
            let px = cx + (t - 0.5) * width * w;
            let py = cy + (fx::hash(i * 7 + puff, 13) - 0.5) * height * h * 0.9;
            let pw = width * w * (0.48 + 0.21 * fx::hash(i * 5 + puff, 17));
            let ph = height * h * (1.0 + 0.55 * fx::hash(i * 3 + puff, 19));
            fx::glow(
                p,
                glow,
                vec2(px, py),
                vec2(pw * 1.25, ph * 1.15),
                body.alpha((0.13 + 0.07 * fx::hash(i + puff, 23)) * (0.85 + 0.2 * lit)),
            );
            // Underside catch: a thinner, warmer puff just below the body.
            fx::glow(
                p,
                glow,
                vec2(px + pw * 0.04, py + ph * 0.28),
                vec2(pw * 0.95, ph * 0.55),
                warm.alpha((0.045 + 0.05 * lit) * (0.65 + 0.35 * fx::hash(i * 11 + puff, 29))),
            );
        }
    }

    // ----- Stars, halos first so they batch with the sky glows ---------------------------
    let star_scale = (h / 860.0).clamp(0.78, 1.35);
    let shooting = shooting_star(time);
    for star in stars() {
        let a = star_alpha(star, time);
        if a <= 0.04 || star.halo <= 0.0 {
            continue;
        }
        let center = vec2(left + star.nx * w, top + star.ny * h);
        let size = star.radius * star_scale * (5.5 + 7.0 * star.halo);
        let color = star_color(star);
        fx::glow(
            p,
            glow,
            center,
            vec2(size, size),
            color.alpha((a * 0.30 * star.halo).min(0.48)),
        );
    }
    if let Some(ref sh) = shooting {
        let head = vec2(left + sh.head.x * w, top + sh.head.y * h);
        fx::glow(
            p,
            glow,
            head,
            Vec2::splat(22.0 * star_scale),
            Color::rgba(1.0, 0.94, 0.82, 0.50 * sh.fade),
        );
    }

    // Star points: crisp discs, with a short glint on the brightest few.
    for star in stars() {
        let a = star_alpha(star, time);
        if a <= 0.03 {
            continue;
        }
        let center = vec2(left + star.nx * w, top + star.ny * h);
        let color = star_color(star);
        let radius = star.radius * star_scale * (0.86 + 0.18 * a);
        p.fill(
            Rect::from_center_size(center, Vec2::splat(radius * 2.0)),
            Corner::Radius(radius),
            color.alpha(a),
        );
        if star.halo > 0.52 {
            let hot = radius * 0.42;
            p.fill(
                Rect::from_center_size(center, Vec2::splat(hot * 2.0)),
                Corner::Radius(hot),
                Color::white(a * 0.88),
            );
            let arm = radius * (3.6 + 2.4 * star.halo);
            let width = (0.75 * star_scale).max(0.5);
            p.line(
                center - vec2(arm, 0.0),
                center + vec2(arm, 0.0),
                width,
                color.alpha(a * 0.28),
            );
            p.line(
                center - vec2(0.0, arm * 0.72),
                center + vec2(0.0, arm * 0.72),
                width,
                color.alpha(a * 0.20),
            );
        }
    }

    // The shooting star's tapered trail, drawn over the still stars.
    if let Some(ref sh) = shooting {
        let head = vec2(left + sh.head.x * w, top + sh.head.y * h);
        let tail = vec2(left + sh.tail.x * w, top + sh.tail.y * h);
        const SEGMENTS: u32 = 9;
        for i in 0..SEGMENTS {
            let q0 = i as f32 / SEGMENTS as f32;
            let q1 = (i + 1) as f32 / SEGMENTS as f32;
            let from = head.lerp(tail, q0);
            let to = head.lerp(tail, q1);
            let alpha = sh.fade * (1.0 - q0).powf(1.4) * 0.86;
            let width = (0.55 + 2.1 * (1.0 - q0)) * star_scale;
            p.line(from, to, width, Color::rgba(1.0, 0.95, 0.86, alpha));
        }
        p.fill(
            Rect::from_center_size(head, Vec2::splat(4.4 * star_scale)),
            Corner::Radius(2.2 * star_scale),
            Color::rgba(1.0, 0.97, 0.90, sh.fade * 0.95),
        );
    }

    // ----- Ground ------------------------------------------------------------------------
    p.gradient(
        Rect::from_min_size(
            vec2(world.left(), horizon_y),
            vec2(world.width(), (bottom + PAD - horizon_y).max(1.0)),
        ),
        0.0,
        Color::rgb(0.080, 0.085, 0.143),
        Color::rgb(0.020, 0.026, 0.058),
        vec2(0.0, 1.0),
    );

    // Distant skyline: low, hazy blocks behind the eighteen main towers.
    for i in 0..28u32 {
        let xf = 0.006 + fx::hash(i + 3, 101) * 0.95;
        let tw = 0.014 + fx::hash(i + 9, 103) * 0.044;
        let th = 0.035 + fx::hash(i + 17, 107) * 0.135;
        let c_top = fx::mix(Color::rgb(0.115, 0.105, 0.195), Color::rgb(0.22, 0.16, 0.275), fx::hash(i, 109));
        let rect = Rect::from_min_size(
            vec2(left + xf * w, horizon_y - th * h),
            vec2(tw * w, th * h + 2.0),
        );
        p.gradient(rect, 0.0, c_top.alpha(0.92), Color::rgb(0.045, 0.048, 0.095).alpha(0.96), vec2(0.0, 1.0));
    }

    // ----- Near towers -------------------------------------------------------------------
    for (i, tower) in TOWERS.iter().enumerate() {
        let (tx, tw, th, _) = *tower;
        let x = left + tx * w;
        let tower_w = (tw * w).max(3.0);
        let tower_top = horizon_y - th * h;
        let tower_h = (horizon_y - tower_top).max(1.0);
        let body = Rect::from_min_size(vec2(x, tower_top), vec2(tower_w, tower_h + 1.0));

        let top_color = fx::mix(Color::rgb(0.125, 0.132, 0.222), Color::rgb(0.15, 0.14, 0.24), fx::hash(i as u32, 41) * 0.5);
        let bottom_color = Color::rgb(0.050, 0.056, 0.102);
        p.gradient(body, 0.0, top_color, bottom_color, vec2(0.0, 1.0));

        // The shadowed side of the block.
        let side = Rect::from_min_size(vec2(x + tower_w * 0.76, tower_top), vec2(tower_w * 0.24, tower_h));
        p.gradient(side, 0.0, Color::black(0.0), Color::black(0.30), vec2(1.0, 0.0));

        // Sunset catches the left edge, strongest at the top.
        let rim_w = (tower_w * 0.075).clamp(1.3, 3.0);
        let rim = Rect::from_min_size(vec2(x, tower_top), vec2(rim_w, tower_h));
        p.gradient(
            rim,
            0.0,
            Color::rgba(0.88, 0.60, 0.58, 0.32),
            Color::rgba(0.32, 0.27, 0.42, 0.08),
            vec2(0.0, 1.0),
        );

        // A fine roof line catching the sky.
        p.fill(
            Rect::from_min_size(vec2(x, tower_top), vec2(tower_w, 1.3 * scale)),
            0.0,
            Color::rgba(0.90, 0.70, 0.64, 0.24),
        );

        // Rooftop plant and antenna mast on the taller blocks.
        let hsh = fx::hash(i as u32, 89);
        if hsh > 0.42 && tower_h > 90.0 * scale {
            let bw = tower_w * (0.20 + 0.18 * fx::hash(i as u32, 91));
            let bh = h * (0.006 + 0.008 * fx::hash(i as u32, 97));
            let bx = x + tower_w * (0.18 + 0.20 * fx::hash(i as u32, 93));
            p.fill(Rect::from_min_size(vec2(bx, tower_top - bh), vec2(bw, bh)), 0.0, Color::rgb(0.085, 0.090, 0.155));
        }
        if th > 0.22 && fx::hash(i as u32, 71) > 0.30 {
            let ax = x + tower_w * (0.35 + 0.30 * fx::hash(i as u32, 73));
            let ah = h * (0.018 + 0.030 * fx::hash(i as u32, 79));
            let mast = Color::rgba(0.055, 0.060, 0.108, 0.95);
            p.line(vec2(ax, tower_top), vec2(ax, tower_top - ah), 1.15 * scale, mast);
            if fx::hash(i as u32, 83) > 0.45 {
                p.line(vec2(ax - 4.5 * scale, tower_top - ah * 0.68), vec2(ax + 4.5 * scale, tower_top - ah * 0.68), 0.9 * scale, mast);
            }
        }
    }

    // Window blooms and aviation beacons, all in the glow texture's batch.
    for (i, tower) in TOWERS.iter().enumerate() {
        each_window(i, *tower, screen, horizon_y, time, |rect, strength, color| {
            fx::glow(
                p,
                glow,
                rect.center(),
                vec2(rect.width() * 5.5, rect.height() * 6.5),
                color.alpha((strength * 0.20).min(0.30)),
            );
        });
    }
    for (i, tower) in TOWERS.iter().enumerate() {
        if let Some((at, strength)) = beacon(i, *tower, screen, horizon_y, time) {
            fx::glow(p, glow, at, Vec2::splat(22.0 * scale), Color::rgba(1.0, 0.22, 0.19, strength * 0.45));
        }
    }

    // Window cores and beacon points, in the fill batch.
    for (i, tower) in TOWERS.iter().enumerate() {
        each_window(i, *tower, screen, horizon_y, time, |rect, strength, color| {
            let radius = (rect.width().min(rect.height()) * 0.22).clamp(0.0, 1.4);
            p.fill(rect, Corner::Radius(radius), color.alpha((strength * 0.86).clamp(0.0, 1.0)));
        });
    }
    for (i, tower) in TOWERS.iter().enumerate() {
        if let Some((at, strength)) = beacon(i, *tower, screen, horizon_y, time) {
            let r = 1.5 * scale;
            p.fill(
                Rect::from_center_size(at, Vec2::splat(r * 2.0)),
                Corner::Radius(r),
                Color::rgba(1.0, 0.38, 0.30, (0.35 + 0.65 * strength).min(1.0)),
            );
        }
    }

    // ----- Causeway ----------------------------------------------------------------------
    let deck_y = top + (HORIZON + 0.040) * h;
    let half = h * 0.011 + 1.5;
    let deck_top = deck_y - half;
    let deck_bottom = deck_y + half;
    let under_y = top + (HORIZON + 0.115) * h;

    // Dark structure under the deck, fading away toward the ground.
    p.gradient(
        Rect::from_min_size(
            vec2(world.left(), deck_bottom),
            vec2(world.width(), (under_y - deck_bottom).max(1.0)),
        ),
        0.0,
        Color::rgba(0.022, 0.024, 0.045, 0.88),
        Color::rgba(0.040, 0.042, 0.075, 0.14),
        vec2(0.0, 1.0),
    );
    // Piers, evenly spaced, each a little shorter or longer by hash so the rhythm is natural.
    for i in 0..26u32 {
        let nx = (i as f32 + 0.5) / 26.0;
        let px = left + nx * w;
        let pw = (w * 0.0036 * scale).max(2.4);
        let ph = (under_y - deck_bottom) * (0.82 + 0.14 * fx::hash(i, 233));
        let pier = Rect::from_min_size(vec2(px - pw * 0.5, deck_bottom), vec2(pw, ph));
        p.gradient(
            pier,
            0.0,
            Color::rgba(0.058, 0.055, 0.092, 0.92),
            Color::rgba(0.026, 0.028, 0.055, 0.66),
            vec2(0.0, 1.0),
        );
    }

    // The deck slab itself, brightest along its top lip.
    let slab = Rect::from_min_size(vec2(world.left(), deck_top), vec2(world.width(), half * 2.0));
    p.gradient(
        slab,
        0.0,
        Color::rgba(0.265, 0.218, 0.242, 0.98),
        Color::rgba(0.078, 0.075, 0.112, 0.99),
        vec2(0.0, 1.0),
    );
    p.fill(
        Rect::from_min_size(vec2(world.left(), deck_top), vec2(world.width(), 1.7 * scale)),
        0.0,
        Color::rgba(0.70, 0.51, 0.48, 0.55),
    );
    p.fill(
        Rect::from_min_size(vec2(world.left(), deck_bottom - 1.6 * scale), vec2(world.width(), 1.6 * scale)),
        0.0,
        Color::rgba(0.03, 0.03, 0.05, 0.55),
    );

    // Lane markings: two broken lines running the length of the deck.
    let dash_w = 34.0 * scale;
    let stride = 74.0 * scale;
    for row in 0..2 {
        let y = deck_y + if row == 0 { -half * 0.34 } else { half * 0.38 };
        let mut x = world.left() - (row as f32 * stride * 0.5).rem_euclid(stride);
        while x < world.right() {
            p.fill(
                Rect::from_min_size(vec2(x, y), vec2(dash_w, 1.25 * scale)),
                Corner::Radius(0.6),
                Color::rgba(0.82, 0.73, 0.72, if row == 0 { 0.28 } else { 0.22 }),
            );
            x += stride;
        }
    }

    // ----- Traffic -----------------------------------------------------------------------
    struct Car {
        cx: f32,
        cy: f32,
        w: f32,
        h: f32,
        facing: f32,
        edge: f32,
        tail_color: Color,
        head_color: Color,
        trail: f32,
    }
    let mut cars = Vec::with_capacity(10);
    for lane in 0..2u32 {
        // Top row travels right, bottom row travels left. Every car carries both a red tail cluster
        // and a warm-white headlight cluster, so the lamps always match the direction of travel.
        let direction = if lane == 0 { 1.0 } else { -1.0 };
        let y_off = if lane == 0 { -0.0035 } else { 0.0035 } * h;
        let tail_color = Color::rgb(1.0, 0.24, 0.22);
        let head_color = Color::rgb(1.0, 0.94, 0.80);
        for car in 0..5u32 {
            let speed = 0.045 + fx::hash(car, lane + 17) * 0.055;
            let car_w = (w * 0.029 * scale).min(w * 0.10).max(26.0);
            let car_h = (h * 0.0125 * scale).max(6.5);
            // Five equal monster slots per lane, each with some directional variation. Keeping the
            // slot's jitter inside the slot means a car body can never overrun the next slot's body.
            let slot = car as f32 / 5.0;
            let jitter = (fx::hash(car, lane * 53 + 5) - 0.5) * 0.55;
            let loop_x = (slot + jitter * 0.10 + speed * time).rem_euclid(1.0);
            // Margin is half a car body on both ends, so wrap points enter/leave offscreen-faded.
            let wrap_margin = (car_w * 0.58) / w;
            let travel = wrap_margin + loop_x * (1.0 - wrap_margin * 2.0);
            let x0 = if direction > 0.0 { travel } else { 1.0 - travel };
            let cx = left + x0 * w;
            let edge = (x0.min(1.0 - x0) * 7.0).clamp(0.0, 1.0);
            cars.push(Car {
                cx,
                cy: deck_y + y_off,
                w: car_w,
                h: car_h,
                facing: direction,
                edge,
                tail_color,
                head_color,
                trail: car_w * 1.15,
            });
        }
    }

    // Light trails and blooms: short tail glow behind each car (opposite its travel direction) and a
    // softer forward spill from the headlights.
    for car in &cars {
        if car.edge <= 0.001 {
            continue;
        }
        let rear = -car.facing;
        fx::glow(
            p,
            glow,
            vec2(car.cx + rear * car.w * 0.36, car.cy + car.h * 0.10),
            vec2(car.trail * 0.95, car.h * 2.3),
            car.tail_color.alpha(0.28 * car.edge),
        );
        for k in 0..4u32 {
            let t = k as f32 / 3.0;
            let px = car.cx + rear * (car.w * 0.34 + car.trail * t);
            let sz = car.h * (1.6 - 1.0 * t);
            let alpha = (1.0 - t).powf(1.8) * 0.20 * car.edge;
            fx::glow(
                p,
                glow,
                vec2(px, car.cy + car.h * 0.10),
                vec2(car.w * 0.45 * (1.0 - 0.4 * t), sz),
                car.tail_color.alpha(alpha),
            );
        }
        fx::glow(
            p,
            glow,
            vec2(car.cx + rear * car.w * 0.30, car.cy + car.h * 0.05),
            vec2(car.w * 0.50, car.h * 2.2),
            car.tail_color.alpha(0.48 * car.edge),
        );
        fx::glow(
            p,
            glow,
            vec2(car.cx + car.facing * car.w * 0.47, car.cy - car.h * 0.06),
            vec2(car.trail * 0.55, car.h * 1.75),
            car.head_color.alpha(0.26 * car.edge),
        );
        fx::glow(
            p,
            glow,
            vec2(car.cx + car.facing * car.w * 0.43, car.cy - car.h * 0.04),
            vec2(car.w * 0.42, car.h * 1.9),
            car.head_color.alpha(0.46 * car.edge),
        );
    }

    // Car bodies and their hot lamp cores: low side-profile saloons with a sloped cabin, greenhouse
    // glass and two wheels tucked under arches, rather than the old rounded capsules. Everything is
    // drawn in screen space from the lane line upward so each car sits on the causeway.
    for car in &cars {
        if car.edge <= 0.001 {
            continue;
        }
        // Mirroring the car by feeding a negative facing multiplier into `from_min_size` turns every
        // rectangle inside out: rust-glass expands rounded shapes from min and max, so the pieces land
        // on opposite sides of the anchor. Build every part as a normalized center/size pair instead.
        let facing = car.facing;
        let at = |u: f32, v: f32| vec2(car.cx + u * car.w * facing, car.cy - v * car.h);
        let piece = |u0: f32, u1: f32, v0: f32, v1: f32| {
            let (a, b) = (u0 * car.w * facing, u1 * car.w * facing);
            let center_x = car.cx + (a + b) * 0.5;
            let width = (b - a).abs();
            let bottom = car.cy - v0 * car.h;
            let top = car.cy - v1 * car.h;
            Rect::from_min_size(vec2(center_x - width * 0.5, bottom.min(top)), vec2(width, (bottom - top).abs()))
        };
        let body_color = Color::rgba(0.030, 0.032, 0.058, 0.96 * car.edge);
        let shade_color = Color::rgba(0.060, 0.064, 0.105, 0.90 * car.edge);
        let rim_color = Color::rgba(0.20, 0.19, 0.25, 0.62 * car.edge);
        let glass_color = Color::rgba(0.105, 0.115, 0.175, 0.94 * car.edge);
        let glass_glint = Color::rgba(0.50, 0.40, 0.44, 0.36 * car.edge);
        let wheel_color = Color::rgba(0.010, 0.011, 0.025, 0.98 * car.edge);

        // A soft dark shadow under the body grounds it on the slab.
        p.fill(
            Rect::from_center_size(vec2(car.cx, car.cy + car.h * 0.08), vec2(car.w * 1.04, car.h * 0.24)),
            Corner::Radius(car.h * 0.10),
            Color::black(0.34 * car.edge),
        );

        // Rear lower body and the long side panel, tapering slightly at both ends.
        p.fill(piece(-0.48, 0.48, 0.20, 0.42), Corner::Radius(car.h * 0.12), body_color);
        p.fill(piece(-0.40, 0.38, 0.43, 0.67), Corner::Radius(car.h * 0.15), body_color);
        // Wet-look highlight along the shoulder line.
        p.fill(
            piece(-0.34, 0.28, 0.41, 0.485),
            Corner::Radius(0.4),
            rim_color,
        );

        // The hood and trunk slope toward the ends, leaving the cabin in the middle.
        p.fill(piece(-0.47, -0.27, 0.32, 0.45), Corner::Radius(car.h * 0.07), shade_color);
        p.fill(piece(0.28, 0.50, 0.34, 0.46), Corner::Radius(car.h * 0.07), shade_color);
        p.fill(piece(0.47, 0.53, 0.27, 0.33), Corner::Radius(car.h * 0.03), shade_color);

        // Greenhouse: dark side windows set inside a shallow roof, sloping down at both ends.
        p.fill(piece(-0.22, 0.22, 0.68, 0.92), Corner::Radius(car.h * 0.11), body_color);
        p.fill(piece(-0.18, 0.16, 0.63, 0.79), Corner::Radius(car.h * 0.08), glass_color);
        p.fill(piece(-0.15, 0.01, 0.60, 0.665), Corner::Radius(0.35), glass_glint);
        // B-pillar splitting the side glass, and a roof highlight.
        p.fill(
            piece(-0.015, 0.013, 0.64, 0.80),
            0.0,
            body_color,
        );
        p.fill(piece(-0.13, 0.13, 0.71, 0.765), Corner::Radius(0.3), Color::white(0.13 * car.edge));

        // Wheel arches and wheels, sitting on the road line with a small rim highlight.
        let wheel_r = (car.h * 0.42).max(2.2);
        for u in [-0.28, 0.27] {
            let wx = car.cx + u * car.w * facing;
            p.fill(
                Rect::from_center_size(vec2(wx, car.cy - 0.16 * car.h), Vec2::splat(wheel_r * 2.18)),
                Corner::Radius(wheel_r),
                body_color,
            );
            p.fill(
                Rect::from_center_size(vec2(wx, car.cy - 0.15 * car.h), Vec2::splat(wheel_r * 1.78)),
                Corner::Radius(wheel_r),
                wheel_color,
            );
            p.fill(
                Rect::from_center_size(vec2(wx, car.cy - 0.15 * car.h), Vec2::splat(wheel_r * 0.72)),
                Corner::Radius(wheel_r * 0.72),
                Color::rgba(0.25, 0.23, 0.28, 0.50 * car.edge),
            );
        }

        // Both ends carry lamps: warm-white headlights at the leading end and red tail lights at the
        // trailing end, so the white lights always sit in front of the car and the red behind it.
        let r = (car.h * 0.16).max(0.95);
        let head_hot = car.head_color.lerp(Color::WHITE, 0.50);
        p.fill(
            Rect::from_center_size(at(0.43, 0.35), Vec2::splat(r * 2.0)),
            Corner::Radius(r),
            head_hot.alpha(0.96 * car.edge),
        );
        p.fill(
            Rect::from_center_size(at(0.53, 0.30), Vec2::splat(r * 1.55)),
            Corner::Radius(r * 0.78),
            car.head_color.alpha(0.88 * car.edge),
        );
        let tail_hot = car.tail_color.lerp(Color::WHITE, 0.25);
        p.fill(
            Rect::from_center_size(at(-0.43, 0.37), Vec2::splat(r * 1.75)),
            Corner::Radius(r * 0.88),
            tail_hot.alpha(0.92 * car.edge),
        );
        p.fill(
            Rect::from_center_size(at(-0.52, 0.32), Vec2::splat(r * 1.35)),
            Corner::Radius(r * 0.68),
            car.tail_color.alpha(0.84 * car.edge),
        );
    }

    // ----- Floating light motes ----------------------------------------------------------
    // A few warm specks drifting up from the causeway, so the lower sky breathes even when
    // no car is near the middle of the frame.
    for i in 0..16u32 {
        let base_x = fx::hash(i + 101, 201);
        let phase = fx::hash(i + 103, 203);
        let rise = (phase + time * (0.010 + 0.016 * fx::hash(i + 107, 207))).rem_euclid(1.0);
        let y = top + h * (0.97 - rise * 0.54);
        let sway = 0.018 * (time * 0.45 + phase * std::f32::consts::TAU).sin();
        let x = left + w * (base_x + sway);
        let size = (4.5 + 9.0 * fx::hash(i + 109, 211)) * scale;
        let alpha = (0.10 + 0.24 * fx::hash(i + 113, 217)) * (rise * std::f32::consts::PI).sin().max(0.0);
        let color = if fx::hash(i + 127, 219) > 0.5 {
            Color::rgb(1.0, 0.55, 0.40)
        } else {
            Color::rgb(1.0, 0.74, 0.56)
        };
        fx::glow(p, glow, vec2(x, y), vec2(size * 1.6, size * 1.6), color.alpha(alpha));
    }

    // A soft edge vignette to settle the frame behind the glass.
    p.gradient(
        Rect::from_min_size(vec2(world.left(), top), vec2(world.width(), h * 0.15)),
        0.0,
        Color::black(0.24),
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(world.left(), bottom - h * 0.16), vec2(world.width(), h * 0.16 + PAD)),
        0.0,
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        Color::black(0.26),
        vec2(0.0, 1.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(world.left(), top), vec2(w * 0.10, h)),
        0.0,
        Color::black(0.20),
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        vec2(1.0, 0.0),
    );
    p.gradient(
        Rect::from_min_size(vec2(right - w * 0.10, top), vec2(w * 0.10 + PAD, h)),
        0.0,
        Color::rgba(0.0, 0.0, 0.0, 0.0),
        Color::black(0.20),
        vec2(1.0, 0.0),
    );
}

/// Visits every lit window of a tower with its rectangle, brightness and colour.
fn each_window(
    tower_index: usize,
    tower: (f32, f32, f32, u32),
    screen: Rect,
    horizon_y: f32,
    time: f32,
    mut visit: impl FnMut(Rect, f32, Color),
) {
    let (tx, tw, th, cols) = tower;
    let w = screen.width();
    let h = screen.height();
    let x = screen.left() + tx * w;
    let tower_w = (tw * w).max(3.0);
    let tower_top = horizon_y - th * h;
    let tower_h = (horizon_y - tower_top).max(1.0);
    let floor_h = (h * 0.0076).max(4.5);
    let first_y = tower_top + floor_h * 1.35;
    let rows = (((horizon_y - first_y) / floor_h).floor() as i32).max(0);
    let pad_x = tower_w * 0.11;
    let cell_w = (tower_w - pad_x * 2.0) / cols as f32;
    let win_w = (cell_w * 0.44).max(1.4);
    let win_h = (floor_h * 0.40).max(1.5);
    for row in 0..rows {
        let wy = first_y + row as f32 * floor_h;
        let t = ((wy - tower_top) / tower_h).clamp(0.0, 1.0);
        let gy = row as u32 + tower_index as u32 * 17;
        let threshold = 0.956 + 0.018 * t;
        for col in 0..cols {
            let cell = fx::hash(tower_index as u32 * 977 + col, gy);
            if cell < threshold {
                continue;
            }
            let bright = cell > 0.988;
            let strength = (0.36 + 0.42 * (1.0 - t) * (0.6 + 0.4 * cell)) * if bright { 1.0 } else { 0.88 };
            let twinkle = if fx::hash(tower_index as u32 * 13 + col, gy + 99) > 0.86 {
                0.78 + 0.22 * (time * (1.0 + cell * 1.6) + gy as f32 * 0.7).sin()
            } else {
                1.0
            };
            let color = if bright {
                Color::rgb(1.0, 0.93, 0.78)
            } else {
                Color::rgb(0.99, 0.77, 0.46)
            };
            let rect = Rect::from_min_size(
                vec2(
                    x + pad_x + col as f32 * cell_w + (cell_w - win_w) * 0.5,
                    wy,
                ),
                vec2(win_w, win_h),
            );
            visit(rect, (strength * twinkle).clamp(0.0, 1.0), color);
        }
    }
}

/// Where a tower's blinking red aviation beacon sits, with its current brightness.
fn beacon(
    tower_index: usize,
    tower: (f32, f32, f32, u32),
    screen: Rect,
    horizon_y: f32,
    time: f32,
) -> Option<(Vec2, f32)> {
    let (tx, tw, th, _) = tower;
    if th < 0.20 || fx::hash(tower_index as u32, 131) < 0.42 {
        return None;
    }
    let w = screen.width();
    let h = screen.height();
    let x = screen.left() + tx * w;
    let tower_w = tw * w;
    let tower_top = horizon_y - th * h;
    let ax = x + tower_w * (0.30 + 0.40 * fx::hash(tower_index as u32, 137));
    let ah = h * (0.020 + 0.030 * fx::hash(tower_index as u32, 139));
    let period = 1.5 + fx::hash(tower_index as u32, 149) * 1.4;
    let phase = fx::hash(tower_index as u32, 151) * period;
    let local = (time + phase).rem_euclid(period);
    let strength = if local < 0.16 {
        (local / 0.16 * std::f32::consts::PI).sin()
    } else {
        0.06
    };
    Some((vec2(ax, tower_top - ah), strength))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_star_catalogue_is_populated_and_only_overhead() {
        let all = stars();
        assert!(all.len() >= 90, "expected a rich overhead field, got {}", all.len());
        assert!(all.iter().all(|s| s.ny < CLEAR && s.nx >= 0.0 && s.nx <= 1.0));
        assert!(all.iter().any(|s| s.halo > 0.5), "there should be a few bright stars");
        assert!(all.iter().any(|s| s.halo == 0.0), "there should be fine dust stars");
    }

    #[test]
    fn shooting_stars_come_and_go() {
        let busy = |t: f32| shooting_star(t).is_some();
        let (mut seen, mut quiet) = (0, 0);
        for i in 0..900 {
            if busy(i as f32 * 0.05) {
                seen += 1;
            } else {
                quiet += 1;
            }
        }
        assert!(seen > 0, "a shooting star should happen at all");
        assert!(quiet > seen * 8, "they should be rare ({seen} busy of 900)");
    }
}
