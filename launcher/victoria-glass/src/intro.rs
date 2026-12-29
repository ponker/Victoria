// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's opening title card: a short, skippable, flixer-style intro built around
//! Victoria's own glowing logo. It plays once per launcher run and hands the screen back to the
//! launcher, which has already been drawn underneath while the overlay fades out.

use std::rc::Rc;

use rust_glass::Painter;
use rust_glass::prelude::*;
use rust_glass::text::{TextLayout, TextStyle};

use crate::fx;

/// Natural hold ends here and the title card starts fading out.
pub const HOLD_END: f32 = 2.65;
/// Natural fade-out duration.
pub const FADE_OUT: f32 = 0.55;
/// A deliberate skip fades out faster than the natural end.
pub const SKIP_FADE: f32 = 0.28;

/// The trimmed `victoria-logo.png`'s aspect ratio (470 by 256 pixels).
const LOGO_ASPECT: f32 = 470.0 / 256.0;

/// The intro's timeline state for one frame.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub alpha: f32,
    pub orb: f32,
    pub logo_opacity: f32,
    pub logo_scale: f32,
    pub logo_squeeze: f32,
    pub logo_dy: f32,
    pub small_opacity: f32,
    pub small_dy: f32,
    pub title_opacity: f32,
    pub title_scale: f32,
    pub title_dy: f32,
    pub build_opacity: f32,
    pub build_dx: f32,
    pub skip_opacity: f32,
    pub out: f32,
    pub progress: f32,
    pub finished: bool,
}

/// Computes the timeline at `t` seconds after the intro began. `skip_at` is the local time a
/// click or key asked to skip, which freezes the entrance and starts the short fade early.
pub fn timeline(t: f32, skip_at: Option<f32>) -> View {
    let skip = skip_at.map(|s| s.clamp(0.0, HOLD_END));
    let tin = skip.map_or(t, |s| t.min(s));

    let orb = fx::ease_out_cubic((tin - 0.08) / 1.00);
    let logo = fx::ease_out_cubic((tin - 0.22) / 0.90);
    let small = fx::ease_out_cubic((tin - 0.55) / 0.55);
    let title = fx::ease_out_cubic((tin - 0.72) / 0.75);
    let build = fx::ease_out_cubic((tin - 0.88) / 0.45);
    let hint = fx::ease_out_cubic((tin - 0.70) / 0.55);

    let (out_start, out_dur) = match skip {
        Some(s) => (s, SKIP_FADE),
        None => (HOLD_END, FADE_OUT),
    };
    let out = fx::ease_in_out((t - out_start) / out_dur);
    let finished = out >= 1.0;

    View {
        alpha: 1.0 - out,
        orb,
        logo_opacity: logo * (1.0 - out),
        logo_scale: (0.60 + 0.40 * logo) * (1.0 - 0.16 * out),
        logo_squeeze: 0.82 + 0.18 * logo,
        logo_dy: 30.0 * (1.0 - logo) - 28.0 * out,
        small_opacity: small * (1.0 - out),
        small_dy: 14.0 * (1.0 - small) - 12.0 * out,
        title_opacity: title * (1.0 - out),
        title_scale: (0.72 + 0.28 * title) * (1.0 - 0.08 * out),
        title_dy: 26.0 * (1.0 - title) - 18.0 * out,
        build_opacity: build * 0.88 * (1.0 - out),
        build_dx: -22.0 * (1.0 - build) - 16.0 * out,
        skip_opacity: hint * 0.55 * (1.0 - out),
        out,
        progress: (t / HOLD_END).clamp(0.0, 1.0),
        finished,
    }
}

/// State of the title card across frames.
pub struct Intro {
    started: Option<f32>,
    skip_at: Option<f32>,
    done: bool,
    disabled: bool,
}

impl Default for Intro {
    fn default() -> Self {
        Self::new()
    }
}

impl Intro {
    pub fn new() -> Self {
        Self {
            started: None,
            skip_at: None,
            done: std::env::var_os("VICTORIA_SKIP_INTRO").is_some(),
            disabled: false,
        }
    }

    /// Advances the intro for this frame and returns whether its overlay should be drawn. It also
    /// notices a click or key press as a skip request. The caller mutes page input while this is
    /// true so a skip can never also press a launcher control underneath.
    pub fn active(&mut self, ctx: &mut Context) -> bool {
        if self.done || self.disabled {
            return false;
        }
        if ctx.theme.reduce_motion {
            self.done = true;
            return false;
        }
        let now = ctx.time as f32;
        let start = *self.started.get_or_insert(now);
        let local = (now - start).max(0.0);
        if self.skip_at.is_none()
            && (ctx.input.pressed
                || ctx.input.secondary_clicked
                || !ctx.input.keys.is_empty()
                || !ctx.input.text.is_empty())
        {
            self.skip_at = Some(local);
        }
        let skip_local = self.skip_at;
        if timeline(local, skip_local).finished {
            self.done = true;
            return false;
        }
        true
    }

    /// The current view, for drawing. Only valid while [`Self::active`] returned true this frame.
    pub fn view(&self, ctx: &Context) -> Option<View> {
        if self.done {
            return None;
        }
        let start = self.started?;
        let local = (ctx.time as f32 - start).max(0.0);
        let skip_local = self.skip_at;
        let view = timeline(local, skip_local);
        (!view.finished).then_some(view)
    }
}

struct Tracked {
    glyphs: Vec<(Rc<TextLayout>, f32)>,
    width: f32,
    height: f32,
}

fn layout_tracked(ctx: &mut Context, text: &str, style: &TextStyle, tracking: f32) -> Tracked {
    let mut glyphs = Vec::new();
    let mut x = 0.0;
    let mut height: f32 = 0.0;
    for ch in text.chars() {
        if ch == ' ' {
            x += style.size * 0.34 + tracking;
            continue;
        }
        let layout = ctx.text.layout(&ch.to_string(), style);
        height = height.max(layout.size.y);
        x += layout.size.x + tracking;
        glyphs.push((layout, x));
    }
    // Each glyph's `.1` is its right edge after adding its width; turn those into left offsets.
    for (layout, right) in &mut glyphs {
        *right -= layout.size.x;
    }
    let width = (x - tracking).max(0.0);
    Tracked { glyphs, width, height }
}

fn paint_tracked_centered(
    p: &mut Painter,
    text: &Tracked,
    center: Vec2,
    color: Color,
    scale: f32,
) {
    for (layout, left) in &text.glyphs {
        let cx = center.x + (*left + layout.size.x * 0.5 - text.width * 0.5) * scale;
        let rect = Rect::from_center_size(vec2(cx, center.y), layout.size);
        p.text_centered(rect, layout, color, scale);
    }
}

fn paint_tracked_left(p: &mut Painter, text: &Tracked, left: f32, top: f32, color: Color) {
    for (layout, x) in &text.glyphs {
        p.text(vec2(left + *x, top), layout, color);
    }
}

/// Draws the title card over the launcher.
pub fn paint(
    ctx: &mut Context,
    screen: Rect,
    time: f32,
    glow: ImageId,
    logo: Option<ImageId>,
    view: &View,
) {
    let w = screen.width();
    let h = screen.height();
    let cx = screen.center().x;
    let tiny = TextStyle::new(11.5).weight(Weight::Semibold);
    let small_style = TextStyle::new(13.0).weight(Weight::Semibold);
    let title_size = (w * 0.031).clamp(23.0, 40.0);
    let title_style = TextStyle::new(title_size).weight(Weight::Bold);
    let build_style = TextStyle::new(11.0).weight(Weight::Semibold);
    let hint_style = TextStyle::new(9.5).weight(Weight::Semibold);
    let fallback_style = TextStyle::new(52.0).weight(Weight::Bold);

    let small = layout_tracked(ctx, "WELCOME TO", &small_style, 4.2);
    let title = layout_tracked(ctx, "VICTORIA STATE", &title_style, 5.0);
    let build = layout_tracked(ctx, &format!("BUILD {}", env!("CARGO_PKG_VERSION")), &build_style, 2.4);
    let hint = ctx.text.layout("CLICK OR PRESS ANY KEY", &hint_style);
    let fallback = layout_tracked(ctx, "VICTORIA", &fallback_style, 8.0);
    let _ = tiny;

    let logo_w = (w * 0.39).clamp(320.0, 620.0).min(h * 0.62 * LOGO_ASPECT);
    let logo_h = logo_w / LOGO_ASPECT;
    let logo_base = vec2(cx, screen.top() + h * 0.42);
    let logo_center = vec2(logo_base.x, logo_base.y + view.logo_dy);
    let logo_bottom = logo_base.y + logo_h * 0.5 + view.logo_dy;

    let hairline_y = logo_bottom + 25.0 + view.small_dy * 0.6;
    let small_center = vec2(cx, hairline_y + 26.0 + small.height * 0.5 + view.small_dy * 0.4);
    let title_center = vec2(cx, small_center.y + small.height * 0.5 + 18.0 + title.height * 0.5 + view.title_dy);

    let layer = ctx.layer(Id::new("intro"), Order::Modal);
    let mut p = ctx.painter(layer, screen);
    let a = view.alpha;

    // Opaque dark stage with a slow diagonal drift from night indigo to warm aubergine.
    p.gradient(
        screen.expand(24.0),
        0.0,
        Color::rgba(0.018, 0.014, 0.040, a),
        Color::rgba(0.095, 0.032, 0.120, a),
        vec2(0.72, 1.0),
    );

    // The same glow texture for every halo, so all of these batch into one image pass.
    let pulse = 0.5 + 0.5 * (time * 1.75).sin();
    let orb_scale = 0.30 + 0.70 * view.orb;
    let orb_center = vec2(cx, screen.top() + h * 0.47);
    fx::glow(
        &mut p,
        glow,
        orb_center,
        vec2(w * 0.72, h * 1.18) * orb_scale,
        Color::rgba(0.62, 0.18, 0.48, 0.62 * view.orb * (0.82 + 0.18 * pulse) * a),
    );
    fx::glow(
        &mut p,
        glow,
        orb_center,
        vec2(w * 0.36, h * 0.62) * orb_scale,
        Color::rgba(0.90, 0.38, 0.54, 0.34 * view.orb * (0.80 + 0.20 * pulse) * a),
    );
    // Two slow orbital auras.
    let orbit_r = h * 0.36;
    let orbit_angle = time * 0.22;
    fx::glow(
        &mut p,
        glow,
        vec2(cx + orbit_angle.cos() * orbit_r * 0.9, orb_center.y + orbit_angle.sin() * orbit_r * 0.45),
        vec2(w * 0.34, h * 0.48),
        Color::rgba(1.0, 0.32, 0.58, 0.12 * view.orb * a),
    );
    fx::glow(
        &mut p,
        glow,
        vec2(cx - orbit_angle.cos() * orbit_r * 0.8, orb_center.y - orbit_angle.sin() * orbit_r * 0.5),
        vec2(w * 0.40, h * 0.50),
        Color::rgba(0.40, 0.30, 0.92, 0.14 * view.orb * a),
    );
    fx::glow(
        &mut p,
        glow,
        vec2(screen.left() + w * 0.10, screen.top() + h * 0.12),
        vec2(w * 0.50, h * 0.50),
        Color::rgba(0.22, 0.16, 0.52, 0.22 * view.orb * a),
    );
    fx::glow(
        &mut p,
        glow,
        vec2(screen.right() - w * 0.08, screen.bottom() - h * 0.10),
        vec2(w * 0.50, h * 0.50),
        Color::rgba(1.0, 0.42, 0.34, 0.14 * view.orb * a),
    );

    // Warm halo around the logo itself.
    let logo_center_now = vec2(logo_center.x, logo_base.y + view.logo_dy);
    let logo_scale = view.logo_scale;
    fx::glow(
        &mut p,
        glow,
        logo_center_now,
        vec2(logo_w * 1.50 * logo_scale, logo_h * 2.35 * logo_scale),
        Color::rgba(1.0, 0.30, 0.62, 0.32 * view.logo_opacity * (0.86 + 0.14 * pulse)),
    );
    fx::glow(
        &mut p,
        glow,
        logo_center_now,
        vec2(logo_w * 0.95 * logo_scale, logo_h * 1.70 * logo_scale),
        Color::rgba(1.0, 0.58, 0.42, 0.22 * view.logo_opacity * (0.86 + 0.14 * pulse)),
    );
    // Soft glow under the big title line.
    fx::glow(
        &mut p,
        glow,
        vec2(cx, title_center.y),
        vec2(title.width * 1.18 * view.title_scale, title.height * 3.3),
        Color::rgba(1.0, 0.36, 0.62, 0.24 * view.title_opacity * (0.8 + 0.2 * pulse)),
    );

    // Floating embers and bokeh around the logo: glows first, then sharp cores.
    let mut cores: Vec<(Vec2, f32, Color)> = Vec::new();
    for i in 0..28u32 {
        let angle = fx::hash(i, 301) * std::f32::consts::TAU;
        let orbit = (0.14 + 0.48 * fx::hash(i, 303)) * w.min(h * 1.4);
        let speed = 0.08 + 0.14 * fx::hash(i, 307);
        let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
        let ang = angle + time * speed * dir;
        let pos = vec2(
            cx + ang.cos() * orbit * 1.25,
            orb_center.y + ang.sin() * orbit * 0.62
                + (time * 0.36 + fx::hash(i, 309) * 6.0).sin() * 18.0,
        );
        let size = (5.0 + 15.0 * fx::hash(i, 311)) * (0.35 + 0.65 * view.orb);
        let twinkle = 0.45 + 0.55 * fx::pulse(time, 0.9 + fx::hash(i, 313) * 1.5, fx::hash(i, 317) * 6.28);
        let warm = fx::hash(i, 319);
        let color = if warm > 0.72 {
            Color::rgb(1.0, 0.66, 0.44)
        } else if warm > 0.42 {
            Color::rgb(1.0, 0.36, 0.68)
        } else {
            Color::rgb(0.66, 0.44, 1.0)
        };
        let alpha = (0.13 + 0.28 * fx::hash(i, 331)) * twinkle * view.orb * a;
        fx::glow(&mut p, glow, pos, vec2(size * 2.1, size * 2.1), color.alpha(alpha));
        if i % 3 == 0 {
            cores.push((pos, size * 0.16 + 0.8, color.alpha((alpha * 2.0).min(0.85))));
        }
    }

    // Logo halo dot for the build badge (still the same glow batch).
    let row_center = screen.bottom() - 38.0;
    let dot = vec2(screen.left() + 38.0 + view.build_dx, row_center);
    fx::glow(
        &mut p,
        glow,
        dot,
        Vec2::splat(28.0),
        Color::rgba(1.0, 0.32, 0.64, 0.55 * view.build_opacity * (0.8 + 0.2 * pulse)),
    );

    // Sharp particle cores.
    for (pos, radius, color) in &cores {
        p.fill(
            Rect::from_center_size(*pos, Vec2::splat(radius * 2.0)),
            Corner::Radius(*radius),
            *color,
        );
    }

    // The logo itself, with its entrance scale and subtle perspective squeeze.
    let drawn_w = logo_w * logo_scale * view.logo_squeeze;
    let drawn_h = logo_h * logo_scale;
    let logo_rect = Rect::from_center_size(logo_center_now, vec2(drawn_w, drawn_h));
    let full_uv = Rect::from_min_size(Vec2::ZERO, vec2(1.0, 1.0));
    if let Some(id) = logo {
        p.image(
            logo_rect,
            0.0,
            id,
            full_uv,
            Color::white(view.logo_opacity * a),
        );
    } else {
        paint_tracked_centered(
            &mut p,
            &fallback,
            logo_center_now,
            Color::white(view.logo_opacity * a),
            logo_scale,
        );
    }

    // Hairline under the logo, opening out from the centre.
    let line_half = 92.0 * (0.55 + 0.45 * view.small_opacity);
    let line_alpha = 0.75 * view.small_opacity;
    if line_alpha > 0.001 {
        let left_rect = Rect::from_min_size(vec2(cx - line_half, hairline_y), vec2(line_half, 1.2));
        p.gradient(
            left_rect,
            0.0,
            Color::rgba(1.0, 0.42, 0.72, 0.0),
            Color::rgba(1.0, 0.42, 0.72, line_alpha),
            vec2(1.0, 0.0),
        );
        let right_rect = Rect::from_min_size(vec2(cx, hairline_y), vec2(line_half, 1.2));
        p.gradient(
            right_rect,
            0.0,
            Color::rgba(1.0, 0.42, 0.72, line_alpha),
            Color::rgba(1.0, 0.42, 0.72, 0.0),
            vec2(1.0, 0.0),
        );
    }

    // "WELCOME TO" and the big pink "VICTORIA STATE" line.
    paint_tracked_centered(
        &mut p,
        &small,
        small_center,
        Color::rgba(1.0, 0.95, 1.0, 0.80 * view.small_opacity),
        1.0,
    );
    paint_tracked_centered(
        &mut p,
        &title,
        title_center,
        Color::rgba(1.0, 0.65, 0.77, view.title_opacity),
        view.title_scale,
    );

    // Bottom-left build badge.
    if view.build_opacity > 0.001 {
        let r = 3.2;
        p.fill(
            Rect::from_center_size(dot, Vec2::splat(r * 2.0)),
            Corner::Radius(r),
            Color::rgba(1.0, 0.45, 0.72, view.build_opacity),
        );
        let text_top = row_center - build.height * 0.5;
        paint_tracked_left(
            &mut p,
            &build,
            screen.left() + 54.0 + view.build_dx,
            text_top,
            Color::rgba(1.0, 0.96, 1.0, 0.82 * view.build_opacity),
        );
    }

    // Bottom-right skip hint.
    if view.skip_opacity > 0.001 {
        let hint_rect = Rect::from_min_size(
            vec2(
                screen.right() - 38.0 - hint.size.x,
                screen.bottom() - 38.0 - hint.size.y,
            ),
            hint.size,
        );
        p.text(
            hint_rect.min,
            &hint,
            Color::rgba(1.0, 0.92, 1.0, view.skip_opacity),
        );
    }

    // A faint progress line along the very bottom, showing the hold is moving.
    let progress = view.progress;
    let bar_w = w * 0.18;
    let bar = Rect::from_center_size(vec2(cx, screen.bottom() - 20.0), vec2(bar_w, 1.5));
    let base = Color::rgba(1.0, 0.86, 0.96, 0.10 * a);
    p.fill(bar, Corner::Radius(0.75), base);
    let fill_w = (bar_w * progress).max(0.0);
    if fill_w > 0.0 {
        p.fill(
            Rect::from_min_size(bar.min, vec2(fill_w, bar.height())),
            Corner::Radius(0.75),
            Color::rgba(1.0, 0.44, 0.72, 0.65 * a),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_timeline_assembles_holds_and_leaves() {
        let start = timeline(0.0, None);
        assert_eq!(start.alpha, 1.0);
        assert_eq!(start.logo_opacity, 0.0);
        assert_eq!(start.orb, 0.0);
        assert!(!start.finished);

        let composed = timeline(1.7, None);
        assert_eq!(composed.alpha, 1.0);
        assert!(composed.logo_opacity > 0.99);
        assert!(composed.title_opacity > 0.99);
        assert!(composed.orb > 0.99);
        assert!((composed.logo_scale - 1.0).abs() < 0.01);
        assert!(!composed.finished);

        let fading = timeline(HOLD_END + FADE_OUT * 0.5, None);
        assert!(fading.alpha > 0.0 && fading.alpha < 1.0);
        assert!(!fading.finished);

        let gone = timeline(HOLD_END + FADE_OUT + 0.01, None);
        assert_eq!(gone.alpha, 0.0);
        assert!(gone.finished);
    }

    #[test]
    fn skipping_fades_quickly_from_where_it_was() {
        let before = timeline(1.0, Some(1.0));
        assert_eq!(before.alpha, 1.0);
        let fading = timeline(1.1, Some(1.0));
        assert!(fading.alpha > 0.0 && fading.alpha < 1.0);
        assert!(fading.out > 0.0);
        let gone = timeline(1.0 + SKIP_FADE + 0.01, Some(1.0));
        assert!(gone.finished);
        assert_eq!(gone.alpha, 0.0);
    }

    #[test]
    fn the_intro_skips_when_motion_is_reduced_or_env_is_set() {
        let mut ctx = Context::new();
        ctx.theme.reduce_motion = true;
        let mut intro = Intro::new();
        assert!(!intro.active(&mut ctx));
    }
}
