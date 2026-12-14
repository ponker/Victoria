// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's own controls, after the MISTY launcher's: glass pills (the violet one for the main action),
//! round icon buttons, glass chips, and the icons they carry, drawn with lines so that no font has to have
//! them. Every glass shape is recorded for the next frame's glass pass (`live.rs`) by [`remember_glass`].

use crate::theme::*;
use eframe::egui::{self, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, Vec2};

/// The icons the launcher draws.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Home,
    Grid,
    Gear,
    Pad,
    Save,
    Wrench,
    Info,
    Play,
    Stop,
    Back,
    Folder,
    Copy,
    Bug,
    Log,
    Card,
    Check,
}

/// Keeps this frame's glass shape `rect` (corner `radius`) for the next frame's glass pass, clipped to where
/// `ui` may draw. `key` tells the shape from the others across frames.
pub fn remember_glass(ui: &egui::Ui, key: egui::Id, rect: Rect, radius: f32) {
    let ctx = ui.ctx();
    let frame = ctx.data(|d| d.get_temp::<u64>(egui::Id::unique("glass_frame")).unwrap_or(0));
    let clip = ui.clip_rect();
    ctx.data_mut(|d| {
        let mut cards: Vec<(egui::Id, Rect, f32, Rect, u64)> = d.get_temp(egui::Id::unique("glass_cards")).unwrap_or_default();
        cards.retain(|(id, _, _, _, _)| *id != key);
        cards.push((key, rect, radius, clip, frame));
        d.insert_temp(egui::Id::unique("glass_cards"), cards);
    });
}

/// Draws `icon` in a box of `size` around `c`, in `colour`.
pub fn draw_icon(painter: &egui::Painter, icon: Icon, c: Pos2, size: f32, colour: Color32) {
    let s = size / 2.0;
    let w = (size / 9.0).max(1.4);
    let stroke = Stroke::new(w, colour);
    let p = |x: f32, y: f32| Pos2::new(c.x + x * s, c.y + y * s);
    match icon {
        Icon::Home => {
            painter.add(Shape::convex_polygon(vec![p(0.0, -0.95), p(0.95, -0.05), p(-0.95, -0.05)], colour, Stroke::NONE));
            painter.rect_filled(Rect::from_min_max(p(-0.62, -0.1), p(0.62, 0.85)), 2.0, colour);
            painter.rect_filled(Rect::from_min_max(p(-0.18, 0.3), p(0.18, 0.85)), 1.0, BG);
        }
        Icon::Grid => {
            for (x, y) in [(-0.85, -0.85), (0.1, -0.85), (-0.85, 0.1), (0.1, 0.1)] {
                painter.rect_filled(Rect::from_min_size(p(x, y), Vec2::splat(0.75 * s)), 0.22 * s, colour);
            }
        }
        Icon::Gear => {
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (sn, cs) = a.sin_cos();
                painter.line_segment([p(cs * 0.55, sn * 0.55), p(cs * 0.95, sn * 0.95)], Stroke::new(w * 1.7, colour));
            }
            painter.circle_filled(c, 0.66 * s, colour);
            painter.circle_filled(c, 0.27 * s, BG);
        }
        Icon::Pad => {
            painter.rect_filled(Rect::from_min_max(p(-0.95, -0.45), p(0.95, 0.55)), 0.45 * s, colour);
            painter.line_segment([p(-0.62, 0.05), p(-0.22, 0.05)], Stroke::new(w, BG));
            painter.line_segment([p(-0.42, -0.15), p(-0.42, 0.25)], Stroke::new(w, BG));
            painter.circle_filled(p(0.35, -0.03), 0.12 * s, BG);
            painter.circle_filled(p(0.6, 0.18), 0.12 * s, BG);
        }
        Icon::Save => {
            painter.rect_filled(Rect::from_min_max(p(-0.85, -0.85), p(0.85, 0.85)), 0.2 * s, colour);
            painter.rect_filled(Rect::from_min_max(p(-0.45, -0.85), p(0.4, -0.3)), 1.0, BG);
            painter.rect_filled(Rect::from_min_max(p(-0.5, 0.2), p(0.5, 0.65)), 1.0, BG);
        }
        Icon::Wrench => {
            painter.line_segment([p(-0.75, 0.75), p(0.25, -0.25)], Stroke::new(w * 2.0, colour));
            painter.circle_stroke(p(0.45, -0.45), 0.38 * s, Stroke::new(w * 1.6, colour));
            painter.rect_filled(Rect::from_center_size(p(0.68, -0.68), Vec2::splat(0.32 * s)), 0.0, BG);
        }
        Icon::Info => {
            painter.circle_stroke(c, 0.85 * s, stroke);
            painter.circle_filled(p(0.0, -0.42), 0.11 * s, colour);
            painter.line_segment([p(0.0, -0.12), p(0.0, 0.48)], Stroke::new(w * 1.3, colour));
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(vec![p(-0.5, -0.75), p(0.8, 0.0), p(-0.5, 0.75)], colour, Stroke::NONE));
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_min_max(p(-0.6, -0.6), p(0.6, 0.6)), 0.15 * s, colour);
        }
        Icon::Back => {
            painter.line_segment([p(0.3, -0.6), p(-0.3, 0.0)], stroke);
            painter.line_segment([p(-0.3, 0.0), p(0.3, 0.6)], stroke);
        }
        Icon::Folder => {
            painter.rect_filled(Rect::from_min_max(p(-0.9, -0.7), p(-0.1, -0.35)), 1.5, colour);
            painter.rect_filled(Rect::from_min_max(p(-0.9, -0.45), p(0.9, 0.75)), 0.15 * s, colour);
        }
        Icon::Copy => {
            painter.rect_stroke(Rect::from_min_max(p(-0.8, -0.45), p(0.35, 0.85)), 0.15 * s, stroke, egui::StrokeKind::Middle);
            painter.rect_stroke(Rect::from_min_max(p(-0.35, -0.85), p(0.8, 0.45)), 0.15 * s, stroke, egui::StrokeKind::Middle);
        }
        Icon::Bug => {
            painter.circle_filled(p(0.0, 0.15), 0.6 * s, colour);
            painter.circle_filled(p(0.0, -0.55), 0.32 * s, colour);
            for y in [-0.15, 0.2, 0.55] {
                painter.line_segment([p(-0.95, y), p(0.95, y)], Stroke::new(w * 0.9, colour));
            }
            painter.line_segment([p(0.0, -0.2), p(0.0, 0.75)], Stroke::new(w * 0.8, BG));
        }
        Icon::Log => {
            for (i, y) in [-0.6f32, -0.2, 0.2, 0.6].into_iter().enumerate() {
                let end = if i == 3 { 0.2 } else { 0.85 };
                painter.line_segment([p(-0.85, y), p(end, y)], stroke);
            }
        }
        Icon::Card => {
            painter.rect_filled(Rect::from_min_max(p(-0.95, -0.55), p(0.95, 0.55)), 0.15 * s, colour);
            painter.circle_filled(p(0.35, 0.0), 0.3 * s, BG);
            painter.circle_filled(p(-0.35, 0.0), 0.3 * s, BG);
        }
        Icon::Check => {
            painter.line_segment([p(-0.65, 0.0), p(-0.15, 0.5)], Stroke::new(w * 1.3, colour));
            painter.line_segment([p(-0.15, 0.5), p(0.7, -0.5)], Stroke::new(w * 1.3, colour));
        }
    }
}

/// How a pill looks: the violet one of the main action, a red one to stop, or the smoky glass of the rest.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Accent,
    Danger,
    Glass,
}

/// A glass pill with an icon and a text in capitals, `height` high: the MISTY launcher's buttons.
pub fn pill(ui: &mut egui::Ui, icon: Option<Icon>, text: &str, tone: Tone, height: f32) -> egui::Response {
    let font = FontId::new((height * 0.33).clamp(11.0, 17.0), semi());
    let foreground = if tone == Tone::Accent { Color32::from_rgb(42, 29, 39) } else { TEXT };
    let galley = ui.painter().layout_no_wrap(text.to_uppercase(), font, foreground);
    let icon_room = if icon.is_some() { height * 0.42 + 9.0 } else { 0.0 };
    let width = galley.size().x + icon_room + height * 0.95;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let radius = height / 2.0;
    remember_glass(ui, response.id, rect, radius);
    let hovered = response.hovered();
    let painter = ui.painter();
    match tone {
        Tone::Accent | Tone::Danger => {
            if tone == Tone::Accent {
                // A soft pink-to-peach highlight for the primary action.
                let lift = if hovered { 1.1 } else { 1.0 };
                painter.add(gradient_pill(rect, [Color32::from_rgb(250, 142, 177), Color32::from_rgb(255, 173, 166), Color32::from_rgb(255, 204, 154)].map(|c| c.gamma_multiply(lift))));
            } else {
                let fill = if hovered { DANGER.gamma_multiply(1.12) } else { DANGER };
                painter.rect_filled(rect, radius, fill.gamma_multiply(0.92));
            }
            // A lit top edge, so the coloured glass reads as a slab.
            painter.line_segment(
                [Pos2::new(rect.left() + radius, rect.top() + 1.0), Pos2::new(rect.right() - radius, rect.top() + 1.0)],
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
            );
        }
        Tone::Glass => {
            if hovered {
                painter.rect_filled(rect, radius, Color32::from_rgba_unmultiplied(255, 255, 255, 16));
            }
        }
    }
    let mut x = rect.left() + height * 0.475;
    if let Some(icon) = icon {
        let size = height * 0.42;
        let centre = Pos2::new(x + size / 2.0, rect.center().y);
        if tone == Tone::Glass {
            draw_icon(painter, icon, centre, size * 0.8, TEXT);
        } else if tone == Tone::Accent {
            draw_icon(painter, icon, centre, size * 0.65, foreground);
        } else {
            painter.circle_filled(centre, size * 0.62, Color32::from_rgba_unmultiplied(255, 255, 255, 46));
            draw_icon(painter, icon, centre, size * 0.55, Color32::WHITE);
        }
        x += size + 9.0;
    }
    painter.galley(Pos2::new(x, rect.center().y - galley.size().y / 2.0), galley, foreground);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// A stadium (a pill's shape) filled with a gradient from left to right through `stops`.
fn gradient_pill(rect: Rect, stops: [Color32; 3]) -> Shape {
    let colour_at = |x: f32| {
        let f = ((x - rect.left()) / rect.width().max(1.0)).clamp(0.0, 1.0) * 2.0;
        let (a, b, t) = if f < 1.0 { (stops[0], stops[1], f) } else { (stops[1], stops[2], f - 1.0) };
        let lerp = |p: u8, q: u8| (f32::from(p) + (f32::from(q) - f32::from(p)) * t).round() as u8;
        Color32::from_rgb(lerp(a.r(), b.r()), lerp(a.g(), b.g()), lerp(a.b(), b.b()))
    };
    let r = rect.height() / 2.0;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.push(egui::epaint::Vertex { pos: rect.center(), uv: egui::epaint::WHITE_UV, color: colour_at(rect.center().x) });
    // The right end's half circle, top to bottom, then the left end's, bottom to top.
    let mut n = 0u32;
    for (centre, start) in [(Pos2::new(rect.right() - r, rect.center().y), -std::f32::consts::FRAC_PI_2), (Pos2::new(rect.left() + r, rect.center().y), std::f32::consts::FRAC_PI_2)] {
        for step in 0..=12 {
            let a = start + step as f32 / 12.0 * std::f32::consts::PI;
            let pos = Pos2::new(centre.x + r * a.cos(), centre.y + r * a.sin());
            mesh.vertices.push(egui::epaint::Vertex { pos, uv: egui::epaint::WHITE_UV, color: colour_at(pos.x) });
            n += 1;
        }
    }
    for i in 0..n {
        mesh.indices.extend([0, 1 + i, 1 + (i + 1) % n]);
    }
    Shape::mesh(mesh)
}

/// A round icon button `size` across: the sidebar's. `active`: the page shown (a pink icon on a faint disc).
pub fn round_icon(ui: &mut egui::Ui, icon: Icon, active: bool, size: f32, tip: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let painter = ui.painter();
    let hovered = response.hovered();
    if active {
        painter.circle_filled(rect.center(), size / 2.0, Color32::from_rgba_unmultiplied(255, 79, 168, 40));
    } else if hovered {
        painter.circle_filled(rect.center(), size / 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    let colour = if active {
        PINK
    } else if hovered {
        TEXT
    } else {
        FAINT
    };
    draw_icon(painter, icon, rect.center(), size * 0.42, colour);
    response.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tip)
}

/// A glass chip with `add` inside, `padding` around it and fully round ends: the MISTY top row's.
pub fn chip<R>(ui: &mut egui::Ui, key: &str, padding: Vec2, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let inner = egui::Frame::default().inner_margin(egui::Margin::symmetric(padding.x as i8, padding.y as i8)).show(ui, add);
    let rect = inner.response.rect;
    remember_glass(ui, ui.scope_id().with(("chip", key)), rect, rect.height() / 2.0);
    inner.inner
}

/// A small outlined tag, as the MISTY cards list their mods.
pub fn tag(ui: &mut egui::Ui, text: &str) {
    let font = FontId::new(10.5, egui::FontFamily::Proportional);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, MUTED);
    let size = galley.size() + Vec2::new(16.0, 7.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_stroke(rect, size.y / 2.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 30)), egui::StrokeKind::Inside);
    ui.painter().galley(rect.min + Vec2::new(8.0, 3.5), galley, MUTED);
}

/// A heading in the heavy face.
pub fn heading(text: &str, size: f32) -> egui::RichText {
    egui::RichText::new(text).family(heavy()).size(size).color(TEXT)
}

/// A label in the semibold face.
pub fn label(text: &str, size: f32, colour: Color32) -> egui::RichText {
    egui::RichText::new(text).family(semi()).size(size).color(colour)
}

/// A neutral glass seam: a soft core that fades at both ends and into its surroundings.
pub fn glass_divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 4.0), Sense::hover());
    let mut mesh = egui::Mesh::default();
    for (row, opacity) in [0, 52, 0].into_iter().enumerate() {
        for (x, fade) in [(0.0, 0), (0.15, opacity), (0.85, opacity), (1.0, 0)] {
            mesh.colored_vertex(Pos2::new(rect.left() + rect.width() * x, rect.top() + row as f32 * 2.0),
                Color32::from_white_alpha(fade));
        }
    }
    for row in 0..2 {
        for col in 0..3 {
            let i = row * 4 + col;
            mesh.indices.extend([i, i + 1, i + 4, i + 1, i + 5, i + 4]);
        }
    }
    ui.painter().add(egui::Shape::mesh(mesh));
}
