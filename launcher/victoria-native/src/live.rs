// SPDX-License-Identifier: GPL-3.0-or-later

//! The living backdrop and the liquid-glass panels: a slow aurora drawn at low resolution, a frosted copy of it
//! for the cards, and the rounded, lit glass shapes themselves. The look follows Apple's Liquid Glass idea: a
//! refractive slab with a bright rim and a soft sheen, over a background that keeps moving.

use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use std::time::Instant;

pub struct Live {
    back: Option<egui::TextureHandle>,
    frost: Option<egui::TextureHandle>,
    last: Instant,
    phase: f32,
}

impl Live {
    pub fn new() -> Self {
        Self {
            back: None,
            frost: None,
            last: Instant::now() - std::time::Duration::from_secs(1),
            phase: 0.0,
        }
    }

    /// Re-renders the aurora at most thirty times a second and keeps the two textures current.
    pub fn update(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        if self.back.is_some() && dt < 0.033 {
            return;
        }
        self.last = now;
        self.phase += dt.clamp(0.0, 0.1);

        let back = aurora([320, 200], self.phase, 1);
        let frost = aurora([96, 60], self.phase, 4);
        let options = egui::TextureOptions::LINEAR;
        match &mut self.back {
            Some(texture) => texture.set(back, options),
            None => self.back = Some(ctx.load_texture("aurora", back, options)),
        }
        match &mut self.frost {
            Some(texture) => texture.set(frost, options),
            None => self.frost = Some(ctx.load_texture("frost", frost, options)),
        }
    }

    /// Paints the aurora full-window, then each card's glass, on the background layer. Each card is clipped
    /// to the region it was laid out in, so a scrolled card does not show under the top or bottom bar.
    pub fn paint(&self, ctx: &egui::Context, screen: Rect, cards: &[(Rect, f32, Rect)]) {
        let painter = ctx.layer_painter(egui::LayerId::background());
        if let Some(back) = &self.back {
            painter.image(
                back.id(),
                screen,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        let Some(frost) = &self.frost else {
            return;
        };
        for (rect, radius, clip) in cards {
            if rect.width() < 2.0 || rect.height() < 2.0 || !clip.intersects(*rect) {
                continue;
            }
            glass(&painter.with_clip_rect(*clip), frost.id(), screen, *rect, *radius);
        }
    }
}

/// The aurora as a `ColorImage`: a deep violet sky, four slowly drifting lights and a soft band.
fn aurora(size: [usize; 2], time: f32, blur: usize) -> egui::ColorImage {
    let (w, h) = (size[0], size[1]);
    let aspect = w as f32 / h as f32;
    let mut rgb = vec![[0.0f32; 3]; w * h];

    let orbs: [(f32, f32, f32, [f32; 3], f32); 4] = [
        (
            0.18 + 0.09 * (time * 0.11).sin(),
            0.28 + 0.07 * (time * 0.09).cos(),
            0.52,
            [0.42, 0.20, 1.0],
            0.55,
        ),
        (
            0.83 + 0.06 * (time * 0.13).cos(),
            0.30 + 0.09 * (time * 0.10).sin(),
            0.46,
            [1.0, 0.28, 0.72],
            0.36,
        ),
        (
            0.56 + 0.11 * (time * 0.07).sin(),
            0.92 + 0.05 * (time * 0.12).cos(),
            0.60,
            [0.16, 0.40, 1.0],
            0.30,
        ),
        (
            0.08 + 0.05 * (time * 0.15).cos(),
            0.82 + 0.05 * (time * 0.08).sin(),
            0.38,
            [0.20, 0.85, 0.82],
            0.12,
        ),
    ];

    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            // A violet sky that darkens toward the bottom.
            let mut r = 0.030 + 0.020 * (1.0 - ny);
            let mut g = 0.011 + 0.008 * (1.0 - ny);
            let mut b = 0.068 + 0.030 * (1.0 - ny);

            for (ox, oy, radius, colour, strength) in orbs {
                let dx = (nx - ox) * aspect;
                let dy = ny - oy;
                let d2 = dx * dx + dy * dy;
                let glow = (-d2 / (radius * radius) * 2.8).exp() * strength;
                r += colour[0] * glow;
                g += colour[1] * glow;
                b += colour[2] * glow;
            }

            // A thin aurora band that breathes across the picture.
            let band_y = 0.34 + 0.13 * (nx * 3.1 + time * 0.18).sin();
            let band = (-((ny - band_y) * 6.5).powi(2)).exp() * 0.045;
            r += 0.55 * band;
            g += 0.18 * band;
            b += 0.95 * band;

            // Slow caustic waves keep the glass from sitting on a flat wash.
            let wave = (nx * 7.0 + time * 0.25).sin() * (ny * 5.0 - time * 0.18).cos() * 0.014;
            r += 0.55 * wave;
            g += 0.22 * wave;
            b += 1.0 * wave;

            // Vignette, so the edges fall away behind the chrome.
            let vx = nx - 0.5;
            let vy = ny - 0.5;
            let vignette = 1.0 - 0.78 * (vx * vx + vy * vy);
            rgb[y * w + x] = [r * vignette, g * vignette, b * vignette];
        }
    }

    for _ in 0..blur {
        box_blur(&mut rgb, w, h);
    }

    let mut pixels = Vec::with_capacity(w * h);
    for [r, g, b] in rgb {
        pixels.push(Color32::from_rgb(
            (r.clamp(0.0, 1.0) * 255.0) as u8,
            (g.clamp(0.0, 1.0) * 255.0) as u8,
            (b.clamp(0.0, 1.0) * 255.0) as u8,
        ));
    }
    egui::ColorImage::new([w, h], pixels)
}

/// A separable box blur, one horizontal and one vertical pass.
fn box_blur(rgb: &mut [[f32; 3]], w: usize, h: usize) {
    let mut temp = vec![[0.0f32; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 3];
            let mut count = 0.0;
            for k in x.saturating_sub(1)..=(x + 1).min(w - 1) {
                for c in 0..3 {
                    sum[c] += rgb[y * w + k][c];
                }
                count += 1.0;
            }
            for c in 0..3 {
                temp[y * w + x][c] = sum[c] / count;
            }
        }
    }
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0.0f32; 3];
            let mut count = 0.0;
            for k in y.saturating_sub(1)..=(y + 1).min(h - 1) {
                for c in 0..3 {
                    sum[c] += temp[k * w + x][c];
                }
                count += 1.0;
            }
            for c in 0..3 {
                rgb[y * w + x][c] = sum[c] / count;
            }
        }
    }
}

/// One card: a soft shadow, the frosted backdrop bent a little, a lit rim and a sheen.
fn glass(painter: &egui::Painter, texture: egui::TextureId, screen: Rect, rect: Rect, radius: f32) {
    let radius = radius.max(0.0);

    // The shadow sits under the slab and fades outward.
    for (grow, alpha) in [(14.0, 10), (8.0, 16), (3.0, 22)] {
        painter.rect_filled(
            rect.translate(Vec2::new(0.0, 5.0)).expand(grow),
            radius + grow * 0.7,
            Color32::from_black_alpha(alpha),
        );
    }

    // The backdrop under the card, sampled slightly larger so the edge bends it.
    let uv = Rect::from_min_max(
        Pos2::new(
            (rect.left() - screen.left()) / screen.width(),
            (rect.top() - screen.top()) / screen.height(),
        ),
        Pos2::new(
            (rect.right() - screen.left()) / screen.width(),
            (rect.bottom() - screen.top()) / screen.height(),
        ),
    );
    let top = Color32::from_rgba_unmultiplied(170, 150, 210, 112);
    let bottom = Color32::from_rgba_unmultiplied(80, 60, 120, 104);
    painter.rect_filled(
        rect,
        radius,
        Color32::from_rgba_unmultiplied(205, 195, 235, 30),
    );
    painter.add(rounded_mesh(texture, rect, radius, uv, top, bottom, 1.035));

    // The rim: a white line all round, brighter along the top, and a fainter one inside it.
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 92)),
        egui::StrokeKind::Inside,
    );
    painter.rect_stroke(
        rect.shrink(2.5),
        (radius - 2.5).max(0.0),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 26)),
        egui::StrokeKind::Inside,
    );
    // Only along the straight part of the top edge: past it the rim curves down and the line would float.
    painter.line_segment(
        [
            Pos2::new(rect.left() + radius, rect.top() + 0.6),
            Pos2::new(rect.right() - radius, rect.top() + 0.6),
        ],
        Stroke::new(1.2, Color32::from_rgba_unmultiplied(255, 255, 255, 140)),
    );

    // A dark line where the slab meets its shadow.
    painter.line_segment(
        [
            Pos2::new(rect.left() + radius, rect.bottom() - 0.8),
            Pos2::new(rect.right() - radius, rect.bottom() - 0.8),
        ],
        Stroke::new(1.0, Color32::from_black_alpha(40)),
    );
}

/// A filled rounded rectangle textured with `uv`, its corners real rather than square. `scale` bends the
/// texture a little around the centre, the way a thick slab of glass does.
fn rounded_mesh(
    texture: egui::TextureId,
    rect: Rect,
    radius: f32,
    uv: Rect,
    top: Color32,
    bottom: Color32,
    scale: f32,
) -> egui::Shape {
    let r = radius.min(rect.width().min(rect.height()) * 0.5);
    let center = rect.center();
    let center_uv = uv.center();
    let mut mesh = egui::Mesh::default();
    mesh.texture_id = texture;
    mesh.vertices.push(egui::epaint::Vertex {
        pos: center,
        uv: center_uv,
        color: mix(top, bottom, 0.5),
    });

    let corners = [
        (Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI),
        (Pos2::new(rect.right() - r, rect.top() + r), 1.5 * std::f32::consts::PI),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0),
        (Pos2::new(rect.left() + r, rect.bottom() - r), 0.5 * std::f32::consts::PI),
    ];
    let mut perimeter: Vec<Pos2> = Vec::new();
    for (corner, start) in corners {
        for step in 0..=6 {
            let angle = start + (step as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            perimeter.push(Pos2::new(
                corner.x + r * angle.cos(),
                corner.y + r * angle.sin(),
            ));
        }
    }

    let n = perimeter.len();
    for point in perimeter {
        let fx = (point.x - rect.left()) / rect.width();
        let fy = (point.y - rect.top()) / rect.height();
        let mut v = Pos2::new(uv.left() + fx * uv.width(), uv.top() + fy * uv.height());
        v = center_uv + (v - center_uv) * scale;
        mesh.vertices.push(egui::epaint::Vertex {
            pos: point,
            uv: v,
            color: mix(top, bottom, fy.clamp(0.0, 1.0)),
        });
    }
    for i in 0..n {
        let a = 1 + i as u32;
        let b = 1 + ((i + 1) % n) as u32;
        mesh.indices.extend([0, a, b]);
    }
    egui::Shape::mesh(mesh)
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let lerp = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(
        lerp(a.r(), b.r()),
        lerp(a.g(), b.g()),
        lerp(a.b(), b.b()),
        lerp(a.a(), b.a()),
    )
}
