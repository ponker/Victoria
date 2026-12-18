// SPDX-License-Identifier: GPL-3.0-or-later

//! A native Miami sunset, drawn rather than decoded: indigo sky and peach horizon, dark towers
//! with lit windows, and a raised causeway running toward the viewer with traffic on it.
//!
//! It is generated at a small size and stretched, so a frame costs a fraction of a millisecond
//! instead of a multi-megabyte decode, and it is always moving. The palette is taken from the
//! photograph the launcher used to show (Joe deSousa, Miami Sunset, CC0), so it reads as the same
//! scene rather than a different one.
//!
//! This was a bay mirroring the skyline until 2026-12-15; the road replaces it because moving
//! traffic reads as alive where a reflection reads as a still picture.


/// How many frames a second the backdrop is redrawn: slow enough to cost almost nothing, fast
/// enough that the traffic reads as moving.
pub const FPS: f32 = 20.0;

/// Where the city stands in the frame, and so where the causeway starts.
const HORIZON: f32 = 0.62;

const INDIGO: [f32; 3] = [0.106, 0.129, 0.310];
const VIOLET: [f32; 3] = [0.322, 0.243, 0.451];
const ROSE: [f32; 3] = [0.722, 0.478, 0.435];
const PEACH: [f32; 3] = [0.965, 0.729, 0.514];

/// Deterministic noise, so that a tower keeps its windows from frame to frame.
fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x27d4_eb2d) ^ b.wrapping_mul(0x1656_67b1) ^ 0x9e37_79b9;
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65535.0
}

fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// The sky at `ny`, 0 at the top of the frame and 1 at the horizon: indigo overhead, violet
/// through the middle, dusty rose below, warm peach where the sun has just gone down.
fn sky(ny: f32) -> [f32; 3] {
    let ny = ny.clamp(0.0, 1.0);
    if ny < 0.45 {
        mix(INDIGO, VIOLET, ny / 0.45)
    } else if ny < 0.80 {
        mix(VIOLET, ROSE, (ny - 0.45) / 0.35)
    } else {
        mix(ROSE, PEACH, (ny - 0.80) / 0.20)
    }
}

/// The skyline: each tower's left edge, width and height (both as a fraction of the frame), and
/// how many window columns it shows.
const TOWERS: [(f32, f32, f32, u32); 18] = [
    (0.015, 0.062, 0.26, 4), (0.086, 0.044, 0.19, 3), (0.138, 0.070, 0.32, 5),
    (0.214, 0.036, 0.16, 3), (0.256, 0.078, 0.37, 5), (0.342, 0.052, 0.24, 4),
    (0.400, 0.090, 0.44, 6), (0.498, 0.058, 0.28, 4), (0.562, 0.040, 0.17, 3),
    (0.608, 0.084, 0.40, 6), (0.700, 0.048, 0.22, 3), (0.754, 0.072, 0.34, 5),
    (0.832, 0.038, 0.15, 3), (0.876, 0.088, 0.42, 6), (0.096, 0.052, 0.22, 4),
    (0.462, 0.044, 0.18, 3), (0.646, 0.050, 0.21, 4), (0.936, 0.060, 0.30, 4),
];

/// How far down the frame the star field survives. Above it the sky is dark enough to hold stars;
/// below it the afterglow washes them out.
const CLEAR: f32 = 0.40;

/// The still stars: a sparse field held by a hash of the cell, brighter overhead where the sky is
/// darkest, and each one very faintly alive so the field does not read as dust on the screen.
fn star_field(nx: f32, ny: f32, time: f32) -> f32 {
    if ny >= CLEAR { return 0.0; }
    // A jittered grid, so no two stars share a cell and none are evenly spaced.
    let (gx, gy) = ((nx * 92.0) as u32, (ny * 60.0) as u32);
    let cell = hash(gx, gy);
    if cell < 0.9865 { return 0.0; }
    // Where in the cell it sits, and how bright it is.
    let jx = hash(gx.wrapping_mul(7).wrapping_add(1), gy) - 0.5;
    let jy = hash(gx, gy.wrapping_mul(11).wrapping_add(3)) - 0.5;
    let at_x = (gx as f32 + 0.5 + jx * 0.8) / 92.0;
    let at_y = (gy as f32 + 0.5 + jy * 0.8) / 60.0;
    let d = ((nx - at_x).powi(2) + (ny - at_y).powi(2) * 0.42).sqrt();
    // A clipping edge, not a gaussian. A gaussian gives a flat-topped square once it is rasterised at
    // this resolution, which is why the stars read as blocks a few pixels across. A small hard disc
    // with a falloff stops on the last pixel instead, so a star is one crisp point.
    const RADIUS: f32 = 0.0011;
    if d > RADIUS * 2.2 { return 0.0; }
    let core = (1.0 - d / (RADIUS * 2.2)).clamp(0.0, 1.0).powf(1.7);
    if core < 0.01 { return 0.0; }
    let brightness = 0.35 + 0.55 * (cell - 0.9865) / 0.0135;
    let twinkle = 0.85 + 0.15 * (time * (1.1 + cell * 5.0) + cell * 40.0).sin();
    let high = 1.0 - (ny / CLEAR).powf(1.6);
    core * brightness * twinkle * high * 0.95
}

/// A shooting star at `time`, if one is crossing just now. Returns the colour and how strongly it
/// covers this point. Each one repeats on its own long period, so they arrive rarely and never
/// together, and the whole thing costs a few operations on the frames where nothing is falling.
fn shooting_star(nx: f32, ny: f32, time: f32) -> Option<([f32; 3], f32)> {
    // Three of them, out of phase, each gone in under a second.
    for s in 0..3u32 {
        let period = 26.0 + hash(s, 3) * 34.0;
        let phase = hash(s, 9) * period;
        let local = (time + phase).rem_euclid(period);
        let life = 0.55 + hash(s, 5) * 0.55;
        if local > life { continue; }
        let t = local / life;
        // Its path: a short, steep fall left to right, starting high overhead.
        let (x0, y0) = (0.12 + hash(s, 1) * 0.62, 0.02 + hash(s, 2) * 0.10);
        let (x1, y1) = (x0 + 0.22 + hash(s, 4) * 0.16, y0 + 0.20 + hash(s, 6) * 0.20);
        let (head_x, head_y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t);
        // How long the streak is behind the head, as a fraction of its path.
        const LENGTH: f32 = 0.34;
        let fade = (1.0 - t).powf(0.6);
        // A round head on the end of it, so the streak has something leading it.
        let dh = ((nx - head_x).powi(2) + (ny - head_y).powi(2)).sqrt();
        let head = (-(dh * dh) / (2.0 * 0.0013f32.powi(2))).exp() * fade;

        // The streak: where this sample sits along the path, and how far it is from that line. The
        // taper comes from position along the path, NOT from distance to the nearest point of the
        // segment — that distance is zero at the head, so the “trail” is always brightest at the head
        // and a few pixels long, which is why it kept rendering as a lone dot with no streak.
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = dx * dx + dy * dy;
        let along = (((nx - x0) * dx + (ny - y0) * dy) / len2).clamp(0.0, 1.0);
        let behind = t - along;
        let mut streak = 0.0;
        if behind >= 0.0 && behind <= LENGTH {
            // At the head (behind = 0) it is brightest; it thins to nothing at the tail.
            let taper = (1.0 - behind / LENGTH).powf(1.4);
            let (px, py) = (x0 + dx * along, y0 + dy * along);
            let d = ((nx - px).powi(2) + (ny - py).powi(2)).sqrt();
            let width = 0.0012 + 0.0018 * taper;
            if d < width {
                streak = (1.0 - d / width) * taper * fade;
            }
        }
        let strength = streak.max(head * 0.85).clamp(0.0, 1.0);
        if strength <= 0.0 { continue }
        return Some(([1.0, 0.96, 0.88], strength));
    }
    None
}

/// One frame of the scene. `size` is the texture's, not the window's: the caller stretches it.
/// One pixel, so the renderer needs no UI toolkit.
pub type Rgba = [u8; 4];

pub fn render(size: [usize; 2], time: f32) -> Vec<Rgba> {
    let (w, h) = (size[0].max(2), size[1].max(2));
    let (wf, hf) = (w as f32, h as f32);
    let mut rgb = vec![[0.0f32; 3]; w * h];

    // --- Sky ------------------------------------------------------------------------------
    for y in 0..h {
        let ny = y as f32 / hf;
        for x in 0..w {
            let nx = x as f32 / wf;
            let mut c = sky(ny / HORIZON);
            // The afterglow, brightest where the sun went down and fading up into the sky.
            let dx = (nx - 0.68) * 1.9;
            let dy = (ny - HORIZON) * 2.4;
            let glow = (-(dx * dx + dy * dy) * 3.1).exp() * 0.28;
            c = mix(c, [1.0, 0.82, 0.60], glow);
            // Thin clouds, lit from beneath, drifting very slowly.
            if ny < HORIZON {
                let drift = 0.010 * (time * 0.018).sin();
                let band = ((nx + drift) * 5.0 + ny * 7.0).sin() * 0.5 + 0.5;
                let streak = band.powf(9.0) * (1.0 - ny / HORIZON).powf(0.6);
                c = mix(c, [0.34, 0.27, 0.43], streak * 0.40);
            }
            // Stars, only overhead: twilight drowns anything near the sunset, so the field fades out
            // well before the horizon rather than dotting the peach.
            if ny < CLEAR {
                let star = star_field(nx, ny, time);
                if star > 0.0 {
                    // Cool at the zenith, warming slightly toward the afterglow.
                    let tint = mix([0.86, 0.90, 1.0], [1.0, 0.92, 0.82], (ny / CLEAR).clamp(0.0, 1.0));
                    c = mix(c, tint, star);
                }
            }
            // The odd shooting star, drawn over the sky and behind the city.
            if let Some(light) = shooting_star(nx, ny, time) {
                c = mix(c, light.0, light.1);
            }
            rgb[y * w + x] = c;
        }
    }

    // --- The city -------------------------------------------------------------------------
    let horizon_y = (HORIZON * hf) as i64;
    for (i, (tx, tw, th, cols)) in TOWERS.into_iter().enumerate() {
        let x0 = (tx * wf) as i64;
        let x1 = (((tx + tw) * wf) as i64).clamp(x0 + 1, w as i64);
        let top = ((HORIZON - th) * hf) as i64;
        // A tower's body: slate at the top, deeper toward the ground.
        for y in top.max(0)..horizon_y.min(h as i64) {
            let t = (y - top) as f32 / (horizon_y - top).max(1) as f32;
            let body = mix([0.118, 0.125, 0.208], [0.055, 0.062, 0.110], t);
            let gy = ((y - top) / 5) as u32;
            let lit_row = (y - top) % 5 == 2;
            for x in x0..x1 {
                let mut c = body;
                let across = (x - x0) as f32 / (x1 - x0) as f32;
                // The sunset catches the tower's left edge.
                if across < 0.22 {
                    c = mix(c, [0.46, 0.36, 0.44], 0.22 * (1.0 - across / 0.22));
                }
                // Windows: a grid of cells, lit or dark, held steady by a hash of the cell. Most
                // are dark, as in the photograph: an office block at dusk, not a wall of lamps.
                // The threshold is what sets how full the towers look: at 0.80 roughly one cell in
                // five was lit, which at print resolution read as a lit grid filling every tower
                // rather than a few offices still working.
                if lit_row && (x - x0) % 3 < 2 {
                    let gx = (across * cols as f32) as u32;
                    let cell = hash(i as u32 * 977 + gx, gy);
                    if cell > 0.975 {
                        // A few are bright white, the rest warm.
                        let warm = if cell > 0.985 { [1.0, 0.92, 0.76] } else { [0.98, 0.76, 0.44] };
                        // Upper floors are dimmer, and the light is soft rather than a dot.
                        let strength = 0.34 + 0.40 * (1.0 - t) * (0.6 + 0.4 * cell);
                        c = mix(c, warm, strength * 0.80);
                    }
                }
                let px = y as usize * w + x as usize;
                if px < rgb.len() {
                    rgb[px] = c;
                }
            }
        }
    }

    // --- The highway, seen from the side ---------------------------------------------------
    // A raised carriageway across the lower third of the frame, in profile: level, receding into
    // haze at both ends rather than converging on a vanishing point. Two directions of travel, one
    // away (tail lights) and one toward (headlights), and each car is a small horizontal body with a
    // smear of light trailing behind the way it is going.
    let deck = (HORIZON + 0.040) * hf;
    let deck_h = 0.012 * hf + 2.0;
    let under = HORIZON + 0.115;

    for y in horizon_y.clamp(0, h as i64)..h as i64 {
        let ny = y as f32 / hf;
        let depth = ((ny - HORIZON) / (1.0 - HORIZON)).clamp(0.0, 1.0);
        // Light falls away from the road: the ground either side is dark, the city sits on it.
        let ground = mix([0.075, 0.080, 0.135], [0.020, 0.026, 0.058], depth.powf(0.75));
        for x in 0..w as i64 {
            let nx = x as f32 / wf;
            let mut c = ground;
            let py = y as f32;

            // The carriageway deck itself: a slab, brighter along its top edge where the sunset lands.
            if (py - deck).abs() <= deck_h {
                let edge = 1.0 - ((py - deck).abs() / deck_h);
                c = mix([0.105, 0.098, 0.130], [0.285, 0.240, 0.250], edge * 0.85);
            }
            // The structure beneath: piers and shadow, so it reads as raised.
            if py > deck + deck_h && py < under * hf {
                let down = (py - deck) / (under * hf - deck).max(1.0);
                c = mix(c, [0.028, 0.030, 0.055], 0.75 * (1.0 - down) + 0.25);
                // Piers, evenly spaced, fading with the haze at the edges of the frame.
                let sx = (nx * 26.0).fract();
                if sx < 0.06 && down < 0.92 {
                    c = mix(c, [0.042, 0.040, 0.070], 0.6);
                }
            }

            // Two lanes of markings just under the deck's top edge, running the length of it.
            if (py - deck).abs() < deck_h * 0.35 && (nx * 9.0).fract() < 0.55 {
                c = mix(c, [0.36, 0.33, 0.36], 0.35);
            }
            let px = y as usize * w + x as usize;
            if px < rgb.len() {
                rgb[px] = c;
            }
        }
    }

    // --- Traffic -----------------------------------------------------------------------------
    // Each car travels at a constant fraction of the frame per second, so lanes read as lanes. The
    // haze at the left and right edges hides cars entering and leaving.
    for lane in 0..2 {
        // Away in the upper lane, toward in the lower: both sit on the deck.
        let away = lane == 0;
        let y_off = if away { -0.0035 } else { 0.0035 } * hf;
        let colour = if away { [1.0, 0.26, 0.24] } else { [1.0, 0.92, 0.76] };
        for car in 0..4 {
            let phase = hash(car as u32, lane as u32 * 53 + 5);
            let speed = 0.055 + hash(car as u32, lane as u32 + 17) * 0.045;
            let travel = (phase + speed * time).rem_euclid(1.0);
            // Cars face whichever way they are going, so a lane is a direction, not a flicker.
            let x0 = if away { travel } else { 1.0 - travel };
            let cx = (x0 * wf) as f32;
            let car_w = (wf * 0.030).max(5.0);
            let car_h = (hf * 0.0135).max(2.0);
            let gather = if away { -1.0 } else { 1.0 };
            // The haze: cars fade in and out at the edges instead of popping.
            let edge = (x0.min(1.0 - x0) * 6.0).clamp(0.0, 1.0);

            // The smear of light, longest nearest the middle of the frame.
            let smear = car_w * 3.2;
            for step in 0..(smear * 2.0) as i64 {
                let t = step as f32 / (smear * 2.0).max(1.0);
                let alpha = (1.0 - t).powf(2.0) * 0.8 * edge;
                let px_x = (cx + gather * smear * t) as i64;
                let py = (deck + y_off) as i64;
                if px_x < 0 || px_x >= w as i64 || py < 0 || py >= h as i64 {
                    continue;
                }
                let at = py as usize * w + px_x as usize;
                rgb[at] = mix(rgb[at], colour, alpha);
            }
            // The body between the lights: dark, so the lights read as a car and not a dash.
            for dx in -(car_w * 0.55) as i64..=(car_w * 0.55) as i64 {
                for dy in 0..car_h as i64 {
                    let px_x = cx as i64 + dx;
                    let py = (deck + y_off) as i64 - dy + (car_h * 0.5) as i64;
                    if px_x < 0 || px_x >= w as i64 || py < 0 || py >= h as i64 {
                        continue;
                    }
                    let at = py as usize * w + px_x as usize;
                    rgb[at] = mix(rgb[at], [0.030, 0.028, 0.050], 0.85 * edge);
                }
            }
        }
    }

    rgb.into_iter()
        .map(|[r, g, b]| [
            (r.clamp(0.0, 1.0) * 255.0) as u8,
            (g.clamp(0.0, 1.0) * 255.0) as u8,
            (b.clamp(0.0, 1.0) * 255.0) as u8,
            255,
        ])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_the_whole_frame_and_stays_in_range() {
        let image = render([320, 200], 1.5);
        assert_eq!(image.len(), 320 * 200);
        // The sky is brighter than the causeway, and the road is darker than the skyline.
        let at = |x: usize, y: usize| {
            let [r, g, b, _] = image[y * 320 + x];
            (r as i32 + g as i32 + b as i32) / 3
        };
        assert!(at(10, 8) > 20, "sky should not be black");
        assert!(at(10, 195) < at(160, 74), "the road should be darker than the skyline");
    }

    #[test]
    fn there_are_stars_and_they_are_only_overhead() {
        let image = render([320, 200], 2.0);
        // The renderer works in 0..1, and clears the sky to `clear` rather than to black, so a star
        // is judged by how far it stands above that floor.
        let floor = sky(1.0);
        let rgb = |x: usize, y: usize| {
            let [r, g, b, _] = image[y * 320 + x];
            [r as f32, g as f32, b as f32]
        };
        // A star is a cool point: bluer than the sky and the clouds, and brighter than the pixels
        // beside it. The clouds are warm and the afterglow warmer, so coolness is the giveaway.
        let is_star = |x: usize, y: usize| {
            let c = rgb(x, y);
            let lum = c[0] + c[1] + c[2];
            let near = |dx: i32, dy: i32| {
                let n = rgb((x as i32 + dx) as usize, (y as i32 + dy) as usize);
                n[0] + n[1] + n[2]
            };
            // The channels are 0..255. A star's blue runs past 150; nothing the sky or the clouds
            // produce in the band below the star line gets past 70, so the two cannot be confused.
            c[2] > c[0] + 10.0
                && c[2] > floor[2].max(150.0)
                && lum > near(-1, 0) + 30.0
                && lum > near(1, 0) + 30.0
                && lum > near(0, 1) + 30.0
        };
        let mut stars = 0;
        for y in 2..70 {
            for x in 1..319 {
                if is_star(x, y) { stars += 1 }
            }
        }
        assert!(stars >= 3, "the sky should carry some stars, found {stars}");
        // The same detector finds nothing just above the skyline, where the afterglow is.
        let mut near_horizon = 0;
        for y in 90..(((HORIZON * 200.0) as usize) - 4) {
            for x in 1..319 {
                if is_star(x, y) { near_horizon += 1 }
            }
        }
        assert!(near_horizon == 0, "stars should not reach the peach horizon, found {near_horizon}");
    }

    #[test]
    fn shooting_stars_come_and_go() {
        // Over a long stretch of time each one appears, crosses and is gone: a frame well after the
        // event shows nothing, or the sky would be permanently streaked.
        let busy = |t: f32| (0..400).any(|i| shooting_star(0.05 * (i as f32 * 0.02), 0.05, t).is_some());
        let (mut seen, mut quiet) = (0, 0);
        for i in 0..600 {
            let t = i as f32 * 0.1;
            if busy(t) { seen += 1 } else { quiet += 1 }
        }
        assert!(seen > 0, "a shooting star should happen at all");
        assert!(quiet > seen * 4, "they should be rare, not constant ({seen} busy of 600)");
    }
    fn moves_over_time() {
        let a = render([160, 100], 0.0);
        let b = render([160, 100], 2.0);
        assert_ne!(a, b);
    }

    #[test]
    fn the_highway_is_level_and_spans_the_frame() {
        // In profile the deck is level: it must be found at the same height across the whole width,
        // or it reads as a slope rather than a road. The deck is the brightest row in the strip below
        // the skyline, and the towers end above it, so nothing in the sky can be mistaken for it.
        let image = render([320, 200], 1.0);
        let horizon = (HORIZON * 200.0) as usize;
        let deck_row = |x: usize| {
            (horizon + 2..200)
                .max_by_key(|&y| {
                    let [r, g, b, _] = image[y * 320 + x];
                    r as u32 + g as u32 + b as u32
                })
                .unwrap()
        };
        let (left, middle, right) = (deck_row(40), deck_row(160), deck_row(280));
        assert!(
            left.abs_diff(middle) <= 2 && middle.abs_diff(right) <= 2,
            "the deck should be level ({left}, {middle}, {right})"
        );
        assert!(middle > horizon && middle < 200, "the deck should sit below the skyline");
    }
 }



