// SPDX-License-Identifier: GPL-3.0-or-later

//! Small drawing helpers shared by the live backdrop, the intro and the pages: a soft radial
//! glow texture, easing curves and a couple of colour helpers. They are all plain GPU shapes, so
//! they stay sharp at every DPI and cost no per-pixel CPU work.

use rust_glass::Painter;
use rust_glass::prelude::*;

/// The glow texture's side, in texels. 128 is plenty for a smooth radial falloff, and small enough
/// that uploading it at startup is instant.
const GLOW_SIZE: u32 = 128;

/// Uploads a white radial glow, transparent at its edge and smooth to the middle. Tint it with
/// [`glow`] to paint a halo, a cloud puff or a light bloom.
pub fn glow_texture(ctx: &mut Context) -> ImageId {
    let n = GLOW_SIZE;
    let mut rgba = vec![0u8; (n * n * 4) as usize];
    for y in 0..n {
        for x in 0..n {
            let dx = (x as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let dy = (y as f32 + 0.5) / n as f32 * 2.0 - 1.0;
            let r2 = (dx * dx + dy * dy).min(1.0);
            // (1 - r^2)^2 has a soft shoulder and reaches exactly zero at the rim, so no square
            // edge can ever show through the tint.
            let a = (1.0 - r2).powi(2);
            let i = ((y * n + x) * 4) as usize;
            rgba[i] = 255;
            rgba[i + 1] = 255;
            rgba[i + 2] = 255;
            rgba[i + 3] = (a * 255.0).round() as u8;
        }
    }
    ctx.add_image(n, n, rgba)
}

/// Paints a radial glow of `size` points around `center`, coloured (and faded) by `color`.
pub fn glow(p: &mut Painter, texture: ImageId, center: Vec2, size: Vec2, color: Color) {
    if color.a <= 0.001 || size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let rect = Rect::from_center_size(center, size);
    p.image(rect, 0.0, texture, Rect::from_min_size(Vec2::ZERO, vec2(1.0, 1.0)), color);
}

/// Paints a radial glow stretched to fill `rect`.
pub fn glow_rect(p: &mut Painter, texture: ImageId, rect: Rect, color: Color) {
    glow(p, texture, rect.center(), rect.size(), color);
}

pub fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Fast start, gentle settle. `t` outside 0..1 is clamped.
pub fn ease_out_cubic(t: f32) -> f32 {
    let t = clamp01(t);
    1.0 - (1.0 - t).powi(3)
}

/// Symmetric ease for fades and slides.
pub fn ease_in_out(t: f32) -> f32 {
    let t = clamp01(t);
    if t < 0.5 {
        2.0 * t * t
    } else {
        1.0 - (-2.0 * t + 2.0).powi(2) * 0.5
    }
}

/// A 0..1 breathing wave.
pub fn pulse(time: f32, speed: f32, phase: f32) -> f32 {
    0.5 + 0.5 * (time * speed + phase).sin()
}

/// Deterministic 0..1 noise.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x27d4_eb2d) ^ b.wrapping_mul(0x1656_67b1) ^ 0x9e37_79b9;
    h ^= h >> 15;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13;
    (h & 0xffff) as f32 / 65535.0
}

/// A colour from 0..1 red, green and blue, without opacity.
pub fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::rgb(r, g, b)
}

/// Mixes two colours in RGB space.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = clamp01(t);
    Color::rgba(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easing_endpoints_and_monotonicity() {
        assert_eq!(ease_out_cubic(0.0), 0.0);
        assert_eq!(ease_out_cubic(1.0), 1.0);
        assert_eq!(ease_in_out(0.0), 0.0);
        assert_eq!(ease_in_out(0.5), 0.5);
        assert_eq!(ease_in_out(1.0), 1.0);
        let mut last = 0.0;
        for i in 0..=100 {
            let v = ease_out_cubic(i as f32 / 100.0);
            assert!(v + 1e-6 >= last);
            last = v;
        }
    }
}
