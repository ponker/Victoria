// SPDX-License-Identifier: GPL-3.0-or-later

//! The launcher's frame: the icon rail down the left, the window controls that slide in at the
//! top-right corner when the pointer goes there, and the edge margin that resizes the window.
//!
//! There is no title bar. The rail's icons move between Home, Launcher settings, Game settings,
//! Mods, Tools, Saves and Controls; a lit circle slides between them to mark the active tab. A
//! round glass info button sits at the bottom-left corner. Holding any empty part of the window
//! moves it.

use rust_glass::Painter;
use rust_glass::context::{Cursor, HostCommand};
use rust_glass::prelude::*;
use rust_glass::winit::window::ResizeDirection;

use crate::app::Page;
use crate::fx;
use crate::window;

/// The reference design the layout is drawn from: a 1037 by 649 window.
pub const DESIGN: (f32, f32) = (1037.0, 649.0);
/// The icon rail: design width, the margin from the left edge, and the vertical shift (the
/// reference centres it a touch above the window's middle).
const RAIL_X: f32 = 18.0;
const RAIL_W: f32 = 44.0;
const RAIL_UP: f32 = 3.0;
/// Where the first icon centre sits below the rail's top, and the distance between icons.
const ICON_TOP: f32 = 30.5;
const ICON_PITCH: f32 = 41.0;
/// The rail's height: equal padding above and below the icons, whichever entries it holds.
const RAIL_H: f32 = ICON_TOP * 2.0 + ICON_PITCH * (RAIL.len() as f32 - 1.0);
/// The round info button at the bottom-left corner: its size and its gap from the bottom edge.
const INFO_SIZE: f32 = 44.0;
const INFO_BOTTOM: f32 = 20.0;

/// What an icon in the rail draws.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RailGlyph {
    Home,
    Settings,
    Game,
    Download,
    Tools,
    Save,
    Controls,
}

/// The rail's entries, top to bottom, and the page each one opens.
pub const RAIL: [(Page, RailGlyph); 7] = [
    (Page::Play, RailGlyph::Home),
    (Page::Settings, RailGlyph::Settings),
    (Page::GameSettings, RailGlyph::Game),
    (Page::Mods, RailGlyph::Download),
    (Page::Tools, RailGlyph::Tools),
    (Page::Saves, RailGlyph::Save),
    (Page::Controls, RailGlyph::Controls),
];

/// The scale that maps the reference design onto `screen`.
pub fn scale(screen: Rect) -> f32 {
    (screen.width() / DESIGN.0).min(screen.height() / DESIGN.1).max(0.4)
}

/// The page area for the pages other than Home: right of the rail, inside the window margins.
pub fn page_body(screen: Rect) -> Rect {
    let k = scale(screen);
    let left = screen.left() + (RAIL_X + RAIL_W + 24.0) * k;
    let right = (screen.right() - 24.0 * k).max(left + 40.0);
    let top = screen.top() + 26.0 * k;
    let bottom = screen.bottom() - 22.0 * k;
    Rect { min: vec2(left, top), max: vec2(right, bottom.max(top + 40.0)) }
}

/// What the frame needs to know about the launcher.
pub struct Header<'a> {
    pub page: &'a mut Page,
    pub glow: Option<ImageId>,
    /// Written by [`header`]: how far the window controls at the top-right corner are shown
    /// (0 at rest, 1 fully in). Home fades its profile pill out from under them as they arrive.
    pub controls_open: f32,
    /// The rail entry the highlight sits on. It stays on the last rail tab while the info tab is
    /// open, so the highlight fades in place there.
    pub rail_at: usize,
}

/// Draws the frame, returning the rectangle the pages below it may use. Home places its own
/// elements on the whole window; the other pages lay out inside this rectangle.
pub fn header(ctx: &mut Context, header: &mut Header) -> Rect {
    let screen = ctx.screen;
    let k = scale(screen);
    // The whole window drags, except the window controls and a border or corner, where the press
    // goes to the controls or resizes the window (see `edges`). The decision uses where the press
    // started, as `edges` does, so the two always agree. Registered first, on the background
    // layer, so every control a page or the rail draws later wins the press where it sits.
    let layer = ctx.layer(Id::new("window-drag"), Order::Background);
    let controls_or_edge = window_controls_rect(screen, k).contains(ctx.input.press_origin)
        || resize_edge(screen, k, ctx.input.press_origin, window::is_fullscreen(ctx.window)).is_some();
    let drag = !controls_or_edge
        && ctx.interact(Id::new("window-drag-hit"), screen, Rect::EVERYTHING, layer, Sense::Press).held;
    if drag {
        window::drag(ctx.window);
    }
    draw_rail(ctx, screen, k, header);
    header.controls_open = draw_window_controls(ctx, screen, k);
    page_body(screen)
}

fn rail_rect(screen: Rect, k: f32) -> Rect {
    Rect::from_min_size(
        vec2(screen.left() + RAIL_X * k, screen.center().y - (RAIL_H * 0.5 + RAIL_UP) * k),
        vec2(RAIL_W * k, RAIL_H * k),
    )
}

fn info_rect(screen: Rect, k: f32) -> Rect {
    Rect::from_min_size(
        vec2(screen.left() + RAIL_X * k, screen.bottom() - (INFO_BOTTOM + INFO_SIZE) * k),
        Vec2::splat(INFO_SIZE * k),
    )
}

fn draw_rail(ctx: &mut Context, screen: Rect, k: f32, header: &mut Header) {
    let rail = rail_rect(screen, k);
    let corner = Corner::Radius(RAIL_W * 0.5 * k);
    let layer = ctx.layer(Id::new("rail"), Order::Bar);
    // The glass body first, so the icons sit on top of it.
    let mut g = Glass::new(rail, corner, ctx.theme.thick);
    g.material.blur *= 0.85;
    let _ = ctx.prepare_glass(Id::new("rail-glass"), &mut g, false);
    {
        let mut p = ctx.painter(layer, screen);
        p.shadow(rail, corner, 14.0 * k, Color::black(0.30));
        p.glass(&g);
        p.fill(rail, corner, Color::rgba(0.055, 0.050, 0.085, 0.34));
        p.stroke(rail.shrink(0.5), corner, 1.0, Color::white(0.22));
    }
    // The lit circle marks the active tab and slides to the next one on a spring.
    let active = RAIL.iter().position(|(p, _)| *p == *header.page);
    if let Some(i) = active {
        header.rail_at = i;
    }
    let at = header.rail_at.min(RAIL.len() - 1);
    // The spring runs in design units from the rail's top, so a window resize moves the circle
    // with its tab instead of sending it chasing after the tab.
    let target_dy = ICON_TOP + at as f32 * ICON_PITCH;
    let hl_dy = ctx.animate(Id::new("rail-hl-y"), target_dy, Tuning::new(0.36, 0.68));
    let hl_y = rail.top() + hl_dy * k;
    let hl_on = ctx.animate_bool(Id::new("rail-hl-on"), active.is_some(), Tuning::SNAP);
    if hl_on > 0.01 {
        let c = vec2(rail.center().x, hl_y);
        let tile = Rect::from_center_size(c, Vec2::splat(34.0 * k));
        let mut p = ctx.painter(layer, screen);
        if let Some(gl) = header.glow {
            fx::glow(&mut p, gl, c, Vec2::splat(58.0 * k), Color::rgba(1.0, 0.36, 0.66, 0.17 * hl_on));
        }
        p.fill(tile, Corner::Capsule, Color::white(0.16 * hl_on));
        p.stroke(tile.shrink(0.5), Corner::Capsule, 1.0, Color::white(0.22 * hl_on));
    }
    let mut clicked: Option<Page> = None;
    for (i, (page, glyph)) in RAIL.iter().enumerate() {
        let center = vec2(rail.center().x, rail.top() + (ICON_TOP + i as f32 * ICON_PITCH) * k);
        let hit = Rect::from_center_size(center, Vec2::splat(ICON_PITCH * k));
        let id = Id::new(("rail-ico", i));
        let r = ctx.interact(id, hit, screen, layer, Sense::Click);
        let hover = ctx.animate_bool(id.with("hover"), r.hovered, Tuning::SNAP);
        let active = *header.page == *page;
        if r.hovered {
            ctx.cursor = Cursor::Pointer;
        }
        let level = hover.max(if active { 1.0 } else { 0.0 });
        let mut p = ctx.painter(layer, screen);
        if hover > 0.01 && !active {
            // A hovered tab gets a faint circle of its own under the pointer.
            let tile = Rect::from_center_size(center, Vec2::splat(34.0 * k));
            p.fill(tile, Corner::Capsule, Color::white(0.12 * hover));
            if let Some(gl) = header.glow {
                fx::glow(&mut p, gl, center, Vec2::splat((50.0 + 10.0 * hover) * k), Color::rgba(1.0, 0.36, 0.66, 0.11 * hover));
            }
        }
        let color = Color::white((0.84 + 0.16 * level).min(1.0));
        let size = 21.0 * k;
        match glyph {
            RailGlyph::Home => p.icon(center, size, Icon::Home, color),
            RailGlyph::Settings => p.icon(center, size, Icon::Gear, color),
            RailGlyph::Game => p.icon(center, size, Icon::Sliders, color),
            RailGlyph::Download => p.icon(center, size, Icon::Download, color),
            RailGlyph::Tools => p.icon(center, size * 1.06, Icon::Tools, color),
            RailGlyph::Save => p.icon(center, size * 1.06, Icon::Save, color),
            RailGlyph::Controls => glyph_controls(&mut p, center, size * 1.08, color),
        }
        if r.clicked {
            clicked = Some(*page);
        }
    }
    if let Some(page) = clicked {
        *header.page = page;
    }
    // The round glass info button at the bottom-left corner opens the project info tab. Only the
    // circle itself counts, not the corners of its square.
    let rect = info_rect(screen, k);
    let icorner = Corner::Radius(INFO_SIZE * 0.5 * k);
    let mut ig = Glass::new(rect, icorner, ctx.theme.thick);
    ig.material.blur *= 0.85;
    let _ = ctx.prepare_glass(Id::new("rail-info-glass"), &mut ig, false);
    let r = ctx.interact(Id::new("rail-info"), rect, screen, layer, Sense::Click);
    let on_circle = ctx.input.pointer.is_some_and(|p| (p - rect.center()).length() <= INFO_SIZE * 0.5 * k);
    let hovered = r.hovered && on_circle;
    let hover = ctx.animate_bool(Id::new("rail-info-hover"), hovered, Tuning::SNAP);
    let active = *header.page == Page::About;
    if hovered {
        ctx.cursor = Cursor::Pointer;
    }
    {
        let mut p = ctx.painter(layer, screen);
        p.shadow(rect, icorner, 14.0 * k, Color::black(0.30));
        p.glass(&ig);
        p.fill(rect, icorner, Color::rgba(0.055, 0.050, 0.085, 0.34 + 0.10 * hover));
        p.stroke(rect.shrink(0.5), icorner, 1.0, Color::white(0.22 + 0.24 * hover));
        if let Some(gl) = header.glow {
            let glow_a = if active { 0.17 } else { 0.11 * hover };
            fx::glow(&mut p, gl, rect.center(), Vec2::splat((58.0 + 10.0 * hover) * k), Color::rgba(1.0, 0.36, 0.66, glow_a));
        }
        if active {
            p.fill(rect.shrink(5.0 * k), icorner, Color::white(0.16));
            p.stroke(rect.shrink(5.5 * k), icorner, 1.0, Color::white(0.22));
        }
        let level = hover.max(if active { 1.0 } else { 0.0 });
        p.icon(rect.center(), 21.0 * k, Icon::Info, Color::white((0.84 + 0.16 * level).min(1.0)));
    }
    if r.clicked && on_circle {
        *header.page = Page::About;
    }
}

/// A point in a 24 by 24 glyph grid, centred on `c` and drawn `size` points across.
fn unit(c: Vec2, size: f32, x: f32, y: f32) -> Vec2 {
    vec2(c.x + (x / 24.0 - 0.5) * size, c.y + (y / 24.0 - 0.5) * size)
}

/// A stroke width in the same 24-grid units.
fn stroke_w(size: f32, units: f32) -> f32 {
    (units / 24.0 * size).max(1.0)
}

/// A terminal window with a prompt: the Controls glyph.
fn glyph_controls(p: &mut Painter, c: Vec2, size: f32, color: Color) {
    let u = |x: f32, y: f32| unit(c, size, x, y);
    let w = |units: f32| stroke_w(size, units);
    let body = Rect::from_min_size(u(3.2, 5.0), vec2(size * 17.6 / 24.0, size * 14.2 / 24.0));
    p.stroke(body, Corner::Radius(size * 2.6 / 24.0), w(1.9), color);
    p.line(u(7.4, 9.6), u(10.6, 12.4), w(1.9), color);
    p.line(u(10.6, 12.4), u(7.4, 15.2), w(1.9), color);
    p.line(u(12.6, 15.2), u(16.4, 15.2), w(1.9), color);
}

/// Where the window controls rest when they are shown: the capsule near the top-right corner.
fn window_controls_rect(screen: Rect, k: f32) -> Rect {
    let size = vec2(96.0 * k, 26.0 * k);
    Rect::from_min_size(vec2(screen.right() - 24.0 * k - size.x, screen.top() + 4.0 * k), size)
}

/// The edge a press at `press_origin` resizes: none on the window controls, in fullscreen, or
/// away from a border or corner. `header` uses the same answer to keep those presses from
/// starting a drag.
fn resize_edge(screen: Rect, k: f32, press_origin: Vec2, fullscreen: bool) -> Option<ResizeDirection> {
    if fullscreen || window_controls_rect(screen, k).contains(press_origin) {
        return None;
    }
    window::edge_at(screen, Some(press_origin))
}

/// The three window-control buttons: minimise, fullscreen and close, left to right. `rect` is the
/// capsule that holds them; each button is 30 design points wide and as tall as the capsule.
fn window_control_hits(rect: Rect, k: f32) -> [Rect; 3] {
    [0usize, 1, 2].map(|i| {
        let dx = (i as f32 - 1.0) * 32.0 * k;
        Rect::from_center_size(vec2(rect.center().x + dx, rect.center().y), vec2(30.0 * k, rect.height()))
    })
}

/// Minimise, fullscreen and close, hidden above the window's top-right corner until the pointer
/// goes there. Returns how far they are shown, so Home can clear the profile pill out from under
/// them.
fn draw_window_controls(ctx: &mut Context, screen: Rect, k: f32) -> f32 {
    let pointer = ctx.input.pointer;
    let rest = window_controls_rect(screen, k);
    // The capsule's own place, up to the corner: nothing left of it belongs to the controls, so
    // the profile pill stays clickable there while they are hidden.
    let zone = Rect { min: vec2(rest.min.x, screen.top()), max: vec2(screen.right(), rest.max.y) };
    let near = pointer.is_some_and(|p| zone.contains(p));
    let layer = ctx.layer(Id::new("window-controls"), Order::Bar);
    let open = ctx.animate_bool(Id::new("window-controls-open"), near, Tuning::SMOOTH);
    if open <= 0.01 {
        return open;
    }
    let size = rest.size();
    let hidden_y = screen.top() - size.y - 4.0 * k;
    let t = open.clamp(0.0, 1.08);
    let rect = Rect::from_min_size(vec2(rest.min.x, hidden_y + (rest.min.y - hidden_y) * t), size);
    let alpha = open.clamp(0.0, 1.0);
    let mut g = Glass::new(rect, Corner::Capsule, ctx.theme.regular);
    let _ = ctx.prepare_glass(Id::new("window-controls-glass"), &mut g, false);
    {
        let mut p = ctx.painter(layer, screen);
        p.opacity = alpha;
        p.shadow(rect, Corner::Capsule, 10.0 * k, Color::black(0.30));
        p.glass(&g);
        p.fill(rect, Corner::Capsule, Color::rgba(0.055, 0.050, 0.085, 0.55));
        p.stroke(rect.shrink(0.5), Corner::Capsule, 1.0, Color::white(0.24));
    }
    let full = window::is_fullscreen(ctx.window);
    // 0 minimise, 1 fullscreen, 2 close.
    let mut clicked: Option<usize> = None;
    for (i, hit) in window_control_hits(rect, k).into_iter().enumerate() {
        let c = hit.center();
        let r = ctx.interact(Id::new(("win-ctl", i)), hit, screen, layer, Sense::Click);
        let hov = ctx.animate_bool(Id::new(("win-ctl-hover", i)), r.hovered, Tuning::SNAP);
        if r.hovered {
            ctx.cursor = Cursor::Pointer;
        }
        let mut p = ctx.painter(layer, screen);
        if hov > 0.01 {
            let tint = if i == 2 { Color::rgba(0.95, 0.28, 0.30, 0.80 * hov) } else { Color::white(0.16 * hov) };
            p.fill(hit.shrink(2.0), Corner::Capsule, tint.fade(alpha));
        }
        let col = Color::white(0.94).fade(alpha);
        match i {
            0 => {
                p.line(c + vec2(-5.0, 0.0) * k, c + vec2(5.0, 0.0) * k, 1.6 * k, col);
            }
            1 => {
                if full {
                    // Back to a window: the small square in front, with the corner of the one behind.
                    let front = Rect::from_center_size(c + vec2(1.6, 1.6) * k, Vec2::splat(7.6 * k));
                    p.stroke(front, Corner::Radius(1.6 * k), 1.5 * k, col);
                    p.line(c + vec2(-5.0, -1.8) * k, c + vec2(-5.0, -5.0) * k, 1.5 * k, col);
                    p.line(c + vec2(-5.0, -5.0) * k, c + vec2(-1.8, -5.0) * k, 1.5 * k, col);
                } else {
                    // Fullscreen: a square filling the monitor.
                    let square = Rect::from_center_size(c, Vec2::splat(10.0 * k));
                    p.stroke(square, Corner::Radius(2.0 * k), 1.5 * k, col);
                }
            }
            _ => {
                p.line(c + vec2(-4.5, -4.5) * k, c + vec2(4.5, 4.5) * k, 1.6 * k, col);
                p.line(c + vec2(-4.5, 4.5) * k, c + vec2(4.5, -4.5) * k, 1.6 * k, col);
            }
        }
        if r.clicked {
            clicked = Some(i);
        }
    }
    match clicked {
        Some(0) => window::minimise(ctx.window),
        Some(1) => window::toggle_fullscreen(ctx.window),
        Some(2) => ctx.host_commands.push(HostCommand::Close),
        _ => {}
    }
    open
}

/// Starts a resize when a press begins on one of the window's edges or corners.
pub fn edges(ctx: &mut Context) {
    if !ctx.input.pressed {
        return;
    }
    let screen = ctx.screen;
    let edge = resize_edge(screen, scale(screen), ctx.input.press_origin, window::is_fullscreen(ctx.window));
    if let Some(edge) = edge {
        window::resize(ctx.window, edge);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rail_opens_every_sidebar_page_once() {
        let pages: Vec<Page> = RAIL.iter().map(|(p, _)| *p).collect();
        assert!(pages == [
            Page::Play,
            Page::Settings,
            Page::GameSettings,
            Page::Mods,
            Page::Tools,
            Page::Saves,
            Page::Controls,
        ]);
    }

    #[test]
    fn the_info_button_sits_inside_the_window_below_the_rail() {
        let screen = Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0));
        let k = scale(screen);
        let rail = rail_rect(screen, k);
        let info = info_rect(screen, k);
        assert!(info.min.x >= screen.min.x && info.max.x <= screen.max.x);
        assert!(info.min.y >= rail.max.y, "the info button overlaps the rail");
        assert!(info.max.y <= screen.bottom());
        assert!((info.width() - info.height()).abs() < 0.01, "the info button is not round");
    }

    #[test]
    fn the_three_window_controls_sit_inside_their_capsule() {
        let screen = Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0));
        let k = scale(screen);
        let capsule = window_controls_rect(screen, k);
        let hits = window_control_hits(capsule, k);
        for (i, hit) in hits.iter().enumerate() {
            let inside = hit.min.x >= capsule.min.x
                && hit.max.x <= capsule.max.x
                && hit.min.y >= capsule.min.y
                && hit.max.y <= capsule.max.y;
            assert!(inside, "control {i} pokes out of the capsule");
        }
        assert!(hits[0].max.x < hits[1].min.x && hits[1].max.x < hits[2].min.x, "controls overlap");
    }

    #[test]
    fn a_press_on_the_controls_is_not_a_resize() {
        let screen = Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0));
        let k = scale(screen);
        let capsule = window_controls_rect(screen, k);
        let inside = vec2(capsule.center().x, capsule.top() + 0.5);
        assert_eq!(resize_edge(screen, k, inside, false), None);
        let border = vec2(screen.center().x, screen.top() + 1.0);
        assert_eq!(resize_edge(screen, k, border, false), Some(ResizeDirection::North));
        assert_eq!(resize_edge(screen, k, border, true), None);
    }

    #[test]
    fn the_icons_sit_inside_the_rail() {
        let k = scale(Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0)));
        let screen = Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0));
        let rail = rail_rect(screen, k);
        for (i, _) in RAIL.iter().enumerate() {
            let cy = rail.top() + (ICON_TOP + i as f32 * ICON_PITCH) * k;
            let tile = Rect::from_center_size(vec2(rail.center().x, cy), Vec2::splat(34.0 * k));
            assert!(tile.min.x >= rail.min.x && tile.max.x <= rail.max.x, "icon {i} pokes out sideways");
            assert!(tile.min.y >= rail.min.y && tile.max.y <= rail.max.y, "icon {i} pokes out of the rail");
        }
        // The rail is centred a touch above the window's middle, as in the reference.
        assert!((rail.center().y - (screen.center().y - RAIL_UP * k)).abs() < 0.01);
    }
}
