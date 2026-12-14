// SPDX-License-Identifier: GPL-3.0-or-later

//! The backdrop and the liquid-glass panels. The backdrop is a piece of art (assets/hero.png on Home,
//! assets/victoria-hero.png on the other pages), cropped to cover the window and darkened toward the
//! left where the text stands. Without art, a slow aurora stands in. The glass is a
//! frosted copy of the same art, bent a little, with a bright rim (Liquid Glass, after
//! liquid-glass.ybouane.com).

use crate::settings::GlassSettings;
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};
use std::time::Instant;

/// A piece of art: the picture, its frosted copy, and its width over its height.
struct Art {
    back: egui::TextureHandle,
    frost: egui::TextureHandle,
    aspect: f32,
}

pub struct Live {
    art: Vec<Art>,
    /// The aurora, when there is no art.
    aurora: Option<(egui::TextureHandle, egui::TextureHandle)>,
    last: Instant,
    phase: f32,
}

impl Live {
    pub fn new() -> Self {
        Self {
            art: Vec::new(),
            aurora: None,
            last: Instant::now() - std::time::Duration::from_secs(1),
            phase: 0.0,
        }
    }

    /// Adds a piece of art; its index is the one [`Live::paint`] takes.
    pub fn add_art(&mut self, ctx: &egui::Context, mut image: egui::ColorImage, smooth: bool) -> usize {
        let aspect = image.resolution()[0] as f32 / image.resolution()[1].max(1) as f32;
        if smooth { smooth_sky(&mut image); }
        let frost = frosted(&image);
        let n = self.art.len();
        self.art.push(Art {
            back: ctx.load_texture(format!("art{n}"), image, egui::TextureOptions::LINEAR),
            frost: ctx.load_texture(format!("frost{n}"), frost, egui::TextureOptions::LINEAR),
            aspect,
        });
        n
    }

    /// Replace an existing image without retaining its textures on every selection.
    pub fn replace_art(&mut self, ctx: &egui::Context, which: usize, image: egui::ColorImage) {
        let aspect = image.resolution()[0] as f32 / image.resolution()[1].max(1) as f32;
        let frost = frosted(&image);
        self.art[which] = Art {
            back: ctx.load_texture(format!("art{which}"), image, egui::TextureOptions::LINEAR),
            frost: ctx.load_texture(format!("frost{which}"), frost, egui::TextureOptions::LINEAR),
            aspect,
        };
    }

    pub fn texture(&self, which: usize) -> Option<egui::TextureId> {
        self.art.get(which).map(|art| art.back.id())
    }

    /// Without art: re-renders the aurora at most thirty times a second. With art there is nothing to do.
    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.art.is_empty() {
            return;
        }
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32();
        if self.aurora.is_some() && dt < 0.033 {
            return;
        }
        self.last = now;
        self.phase += dt.clamp(0.0, 0.1);
        let back = aurora([320, 200], self.phase, 1);
        let frost = aurora([96, 60], self.phase, 4);
        let options = egui::TextureOptions::LINEAR;
        match &mut self.aurora {
            Some((b, f)) => {
                b.set(back, options);
                f.set(frost, options);
            }
            None => {
                self.aurora = Some((ctx.load_texture("aurora", back, options), ctx.load_texture("aurora-frost", frost, options)))
            }
        }
    }

    /// Paint the artwork and glass beneath the controls. Each panel is clipped to its layout region.
    pub fn paint(&self, ctx: &egui::Context, screen: Rect, radius: f32, which: usize, band: Rect, cards: &[(Rect, f32, Rect)], tuning: GlassSettings) {
        let painter = ctx.layer_painter(egui::LayerId::background());
        let (back, frost, map) = match self.art.get(which).or(self.art.first()) {
            Some(art) => (art.back.id(), art.frost.id(), Mapping::Banner(art.aspect)),
            None => match &self.aurora {
                Some((b, f)) => (b.id(), f.id(), Mapping::Stretch),
                None => return,
            },
        };
        let uv = |p: Pos2| map.uv(screen, p);
        painter.add(rounded_mesh(back, screen, radius, &uv, &|_| Color32::WHITE, 1.0));
        // The shade: darkest on the left, where the page's text stands, and along the bottom.
        let shade = |p: Pos2| {
            let fx = ((p.x - screen.left()) / screen.width()).clamp(0.0, 1.0);
            let fy = ((p.y - screen.top()) / screen.height()).clamp(0.0, 1.0);
            let a = 182.0 - 105.0 * fx + 80.0 * (fy - 0.35).max(0.0);
            Color32::from_rgba_unmultiplied(15, 13, 22, a.clamp(0.0, 235.0) as u8)
        };
        painter.add(rounded_mesh(egui::TextureId::default(), screen, radius, &|_| egui::epaint::WHITE_UV, &shade, 1.0));
        header_fade(&painter, frost, &uv, band, radius, tuning);
        for (rect, r, clip) in cards {
            if rect.width() < 2.0 || rect.height() < 2.0 || !clip.intersects(*rect) {
                continue;
            }
            glass(&painter.with_clip_rect(*clip), (back, frost), &uv, *rect, *r, tuning);
        }
    }
}

/// Fade the same frosted artwork into the main backdrop without a rim or bottom seam.
fn header_fade(painter: &egui::Painter, frost: egui::TextureId, uv: &dyn Fn(Pos2) -> Pos2,
    band: Rect, radius: f32, tuning: GlassSettings,
) {
    let depth = band.height() * 1.85;
    let mut mesh = egui::Mesh::with_texture(frost);
    for row in 0..=24 {
        let y = depth * row as f32 / 24.0;
        let corner = (radius - y).max(0.0);
        let inset = radius - (radius * radius - corner * corner).sqrt();
        let progress = y / depth;
        let alpha = (1.0 - progress * progress * (3.0 - 2.0 * progress)) * tuning.frost;
        let tone = (255.0 * (0.79 - 0.34 * tuning.tint)) as u8;
        let color = Color32::from_rgba_unmultiplied(tone, tone, tone, (alpha * 255.0) as u8);
        for x in [band.left() + inset, band.right() - inset] {
            let pos = Pos2::new(x, band.top() + y);
            mesh.vertices.push(egui::epaint::Vertex { pos, uv: uv(pos), color });
        }
        if row > 0 {
            let i = 2 * (row - 1);
            mesh.indices.extend([i, i + 1, i + 2, i + 1, i + 3, i + 2]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// How a window point finds its place in the backdrop's texture.
#[derive(Clone, Copy)]
enum Mapping {
    /// Artwork cropped around its center to fill the window without stretching.
    Banner(f32),
    /// The whole texture over the whole window (the aurora).
    Stretch,
}

impl Mapping {
    fn uv(self, screen: Rect, p: Pos2) -> Pos2 {
        let fx = (p.x - screen.left()) / screen.width().max(1.0);
        match self {
            Mapping::Banner(aspect) => {
                // Cover the window while preserving the artwork's proportions.
                let viewport_aspect = screen.width() / screen.height().max(1.0);
                if aspect > viewport_aspect {
                    let visible = viewport_aspect / aspect;
                    Pos2::new((1.0 - visible) * 0.5 + fx * visible, (p.y - screen.top()) / screen.height().max(1.0))
                } else {
                    let visible = aspect / viewport_aspect.max(0.1);
                    Pos2::new(fx, (1.0 - visible) * 0.5 + ((p.y - screen.top()) / screen.height().max(1.0)) * visible)
                }
            }
            Mapping::Stretch => Pos2::new(fx, (p.y - screen.top()) / screen.height().max(1.0)),
        }
    }
}

/// The banner's top sixth blended into one smooth row of sky (its columns averaged, then blurred across),
/// so that the top row, carried up over the window, is a sky and not the streaks of what reaches into it
/// (palm leaves, towers).
fn smooth_sky(image: &mut egui::ColorImage) {
    let [w, h] = image.resolution();
    let k = (h / 6).max(1);
    if w < 2 || h < 2 {
        return;
    }
    let mut sky = vec![[0.0f32; 3]; w];
    for (x, s) in sky.iter_mut().enumerate() {
        for y in 0..k {
            let c = image.pixels()[y * w + x];
            s[0] += f32::from(c.r());
            s[1] += f32::from(c.g());
            s[2] += f32::from(c.b());
        }
        *s = s.map(|v| v / k as f32);
    }
    // Blurred across: a running mean a twelfth of the width wide, three times.
    let reach = (w / 24).max(1);
    for _ in 0..3 {
        let mut out = sky.clone();
        for x in 0..w {
            let (a, b) = (x.saturating_sub(reach), (x + reach).min(w - 1));
            let mut sum = [0.0f32; 3];
            for s in &sky[a..=b] {
                for c in 0..3 {
                    sum[c] += s[c];
                }
            }
            out[x] = sum.map(|v| v / (b - a + 1) as f32);
        }
        sky = out;
    }
    let pixels = image.pixels_mut();
    for y in 0..k {
        // The sky row at the top, the picture again by the end of the sixth (smoothstep).
        let t = y as f32 / k as f32;
        let t = t * t * (3.0 - 2.0 * t);
        for x in 0..w {
            let c = pixels[y * w + x];
            let lerp = |s: f32, o: u8| (s + (f32::from(o) - s) * t).round().clamp(0.0, 255.0) as u8;
            pixels[y * w + x] = Color32::from_rgb(lerp(sky[x][0], c.r()), lerp(sky[x][1], c.g()), lerp(sky[x][2], c.b()));
        }
    }
}

/// The art made small and blurred for the glass: averaged down to 128 pixels across, blurred four times,
/// a little darker.
fn frosted(image: &egui::ColorImage) -> egui::ColorImage {
    let (sw, sh) = (image.resolution()[0].max(1), image.resolution()[1].max(1));
    let w = 128usize.min(sw);
    let h = ((w * sh) / sw).max(1);
    let mut rgb = vec![[0.0f32; 3]; w * h];
    for y in 0..h {
        for x in 0..w {
            let (x0, x1) = (x * sw / w, ((x + 1) * sw / w).max(x * sw / w + 1));
            let (y0, y1) = (y * sh / h, ((y + 1) * sh / h).max(y * sh / h + 1));
            let mut sum = [0.0f32; 3];
            let mut n = 0.0f32;
            for yy in y0..y1.min(sh) {
                for xx in x0..x1.min(sw) {
                    let c = image.pixels()[yy * sw + xx];
                    sum[0] += f32::from(c.r());
                    sum[1] += f32::from(c.g());
                    sum[2] += f32::from(c.b());
                    n += 1.0;
                }
            }
            rgb[y * w + x] = sum.map(|s| s / n.max(1.0) / 255.0);
        }
    }
    for _ in 0..4 {
        box_blur(&mut rgb, w, h);
    }
    let pixels = rgb
        .into_iter()
        .map(|[r, g, b]| Color32::from_rgb((r * 0.8 * 255.0) as u8, (g * 0.8 * 255.0) as u8, (b * 0.8 * 255.0) as u8))
        .collect();
    egui::ColorImage::new([w, h], pixels)
}

/// The aurora as a `ColorImage`: a deep violet sky, four slowly drifting lights and a soft band.
fn aurora(size: [usize; 2], time: f32, blur: usize) -> egui::ColorImage {
    let (w, h) = (size[0], size[1]);
    let aspect = w as f32 / h as f32;
    let mut rgb = vec![[0.0f32; 3]; w * h];

    let orbs: [(f32, f32, f32, [f32; 3], f32); 4] = [
        (0.18 + 0.09 * (time * 0.11).sin(), 0.28 + 0.07 * (time * 0.09).cos(), 0.52, [0.42, 0.20, 1.0], 0.55),
        (0.83 + 0.06 * (time * 0.13).cos(), 0.30 + 0.09 * (time * 0.10).sin(), 0.46, [1.0, 0.28, 0.72], 0.36),
        (0.56 + 0.11 * (time * 0.07).sin(), 0.92 + 0.05 * (time * 0.12).cos(), 0.60, [0.16, 0.40, 1.0], 0.30),
        (0.08 + 0.05 * (time * 0.15).cos(), 0.82 + 0.05 * (time * 0.08).sin(), 0.38, [0.20, 0.85, 0.82], 0.12),
    ];

    for y in 0..h {
        let ny = y as f32 / h as f32;
        for x in 0..w {
            let nx = x as f32 / w as f32;
            let mut r = 0.030 + 0.020 * (1.0 - ny);
            let mut g = 0.011 + 0.008 * (1.0 - ny);
            let mut b = 0.068 + 0.030 * (1.0 - ny);
            for (ox, oy, radius, colour, strength) in orbs {
                let dx = (nx - ox) * aspect;
                let dy = ny - oy;
                let glow = (-(dx * dx + dy * dy) / (radius * radius) * 2.8).exp() * strength;
                r += colour[0] * glow;
                g += colour[1] * glow;
                b += colour[2] * glow;
            }
            let vx = nx - 0.5;
            let vy = ny - 0.5;
            let vignette = 1.0 - 0.78 * (vx * vx + vy * vy);
            rgb[y * w + x] = [r * vignette, g * vignette, b * vignette];
        }
    }
    for _ in 0..blur {
        box_blur(&mut rgb, w, h);
    }
    let pixels = rgb
        .into_iter()
        .map(|[r, g, b]| Color32::from_rgb((r.clamp(0.0, 1.0) * 255.0) as u8, (g.clamp(0.0, 1.0) * 255.0) as u8, (b.clamp(0.0, 1.0) * 255.0) as u8))
        .collect();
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

/// One glass slab: a soft shadow, the frosted backdrop bent a little, a lit rim. Dark purple glass, as the
/// MISTY cards are dark over their art.
/// A native interpretation of the Liquid Glass demo: bend the backdrop at the bevel,
/// blend in frost, then light the rim. Text and icons are painted separately.
fn glass(painter: &egui::Painter, textures: (egui::TextureId, egui::TextureId), uv: &dyn Fn(Pos2) -> Pos2, rect: Rect, radius: f32, tuning: GlassSettings) {
    let radius = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    let bend = 1.0 + tuning.refraction;
    if tuning.frost < 1.0 {
        painter.add(rounded_mesh(textures.0, rect, radius, uv, &|_| Color32::WHITE, bend));
    }
    if tuning.frost > 0.0 {
        let frost = Color32::from_white_alpha((tuning.frost * 255.0) as u8);
        painter.add(rounded_mesh(textures.1, rect, radius, uv, &|_| frost, bend));
    }
    let shade = |p: Pos2| {
        let y = ((p.y - rect.top()) / rect.height().max(1.0)).clamp(0.0, 1.0);
        Color32::from_rgba_unmultiplied(25, 21, 33, (255.0 * tuning.tint * (0.85 + 0.35 * y)) as u8)
    };
    painter.add(rounded_mesh(egui::TextureId::default(), rect, radius, &|_| egui::epaint::WHITE_UV, &shade, 1.0));
    let h = tuning.highlight;
    if h > 0.0 {
        for (inset, strength) in [(0.5, 95.0), (2.0, 35.0), (3.0, 16.0)] {
            if rect.width().min(rect.height()) <= inset * 2.0 { break; }
            painter.rect_stroke(rect.shrink(inset), (radius - inset).max(0.0),
                Stroke::new(1.0, Color32::from_white_alpha((h * strength) as u8)), egui::StrokeKind::Inside);
        }
        if rect.width() > radius * 2.0 {
            painter.line_segment(
                [Pos2::new(rect.left() + radius, rect.top() + 1.0), Pos2::new(rect.right() - radius, rect.top() + 1.0)],
                Stroke::new(1.0, Color32::from_white_alpha((h * 135.0) as u8)));
        }
    }
}

/// A filled rounded rectangle, its corners real rather than square: each corner point's texture place is
/// `uv` of it (pulled toward the centre by `scale`, the way a thick slab of glass bends what is behind it),
/// its colour `colour` of it.
fn rounded_mesh(
    texture: egui::TextureId,
    rect: Rect,
    radius: f32,
    uv: &dyn Fn(Pos2) -> Pos2,
    colour: &dyn Fn(Pos2) -> Color32,
    scale: f32,
) -> egui::Shape {
    let r = radius.min(rect.width().min(rect.height()) * 0.5);
    let center = rect.center();
    let center_uv = uv(center);
    let refract = scale != 1.0;
    let bevel = (rect.width().min(rect.height()) * 0.24).min(13.0);
    let mut mesh = egui::Mesh::with_texture(texture);
    mesh.vertices.push(egui::epaint::Vertex { pos: center, uv: center_uv, color: colour(center) });
    let corners = [
        (Pos2::new(rect.left() + r, rect.top() + r), std::f32::consts::PI),
        (Pos2::new(rect.right() - r, rect.top() + r), 1.5 * std::f32::consts::PI),
        (Pos2::new(rect.right() - r, rect.bottom() - r), 0.0),
        (Pos2::new(rect.left() + r, rect.bottom() - r), 0.5 * std::f32::consts::PI),
    ];
    let mut n = 0u32;
    for (corner, start) in corners {
        for step in 0..=6 {
            let angle = start + (step as f32 / 6.0) * std::f32::consts::FRAC_PI_2;
            let point = Pos2::new(corner.x + r * angle.cos(), corner.y + r * angle.sin());
            let delta = point - center;
            let dir = Vec2::new(delta.x / rect.width(), delta.y / rect.height()).normalized();
            let sample = point - dir * (bevel * (scale - 1.0));
            mesh.vertices.push(egui::epaint::Vertex { pos: point, uv: uv(sample), color: colour(point) });
            if refract {
                let inner = center + Vec2::new(delta.x * (1.0 - 2.0 * bevel / rect.width()), delta.y * (1.0 - 2.0 * bevel / rect.height()));
                mesh.vertices.push(egui::epaint::Vertex { pos: inner, uv: uv(inner), color: colour(inner) });
            }
            n += 1;
        }
    }
    for i in 0..n {
        let next = (i + 1) % n;
        if refract {
            let (outer, following) = (1 + 2 * i, 1 + 2 * next);
            mesh.indices.extend([0, outer + 1, following + 1, outer, following, following + 1, outer, following + 1, outer + 1]);
        } else {
            mesh.indices.extend([0, 1 + i, 1 + next]);
        }
    }
    egui::Shape::mesh(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The full viewport is covered by an undistorted, centered crop.
    #[test]
    fn art_covers_the_viewport_without_stretching() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 800.0));
        let wide = Mapping::Banner(4.0);
        let left = wide.uv(screen, screen.left_top());
        let right = wide.uv(screen, screen.right_bottom());
        assert!((left.x - 0.3125).abs() < 0.0001);
        assert!((right.x - 0.6875).abs() < 0.0001);
        assert_eq!((left.y, right.y), (0.0, 1.0));
        let tall = Mapping::Banner(1.0);
        let top = tall.uv(screen, screen.left_top());
        let bottom = tall.uv(screen, screen.right_bottom());
        assert_eq!((top.x, bottom.x), (0.0, 1.0));
        assert!((top.y - 1.0 / 6.0).abs() < 0.0001);
        assert!((bottom.y - 5.0 / 6.0).abs() < 0.0001);
    }

    #[test]
    fn the_frosted_copy_is_small_and_keeps_the_shape() {
        let image = egui::ColorImage::new([1920, 480], vec![Color32::from_rgb(200, 100, 50); 1920 * 480]);
        let f = frosted(&image);
        assert_eq!(f.resolution(), [128, 32]);
        assert_eq!(f.pixels()[0], Color32::from_rgb(160, 80, 40));
    }

    #[test]
    fn replacing_home_art_keeps_other_pages_and_updates_aspect() {
        let ctx = egui::Context::default();
        let mut live = Live::new();
        let home = live.add_art(&ctx, egui::ColorImage::new([4, 2], vec![Color32::WHITE; 8]), false);
        let pages = live.add_art(&ctx, egui::ColorImage::new([2, 2], vec![Color32::BLACK; 4]), false);
        let page_id = live.texture(pages);
        live.replace_art(&ctx, home, egui::ColorImage::new([2, 4], vec![Color32::WHITE; 8]));
        assert_eq!(live.art.len(), 2);
        assert_eq!(live.art[home].aspect, 0.5);
        assert_eq!(live.texture(pages), page_id);
    }
}
