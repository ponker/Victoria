// SPDX-License-Identifier: GPL-3.0-or-later

//! The window's own chrome: the bar along the top, the controls in its right corner, and the
//! margin along the edges that resizes the window.
//!
//! There is no title bar. The launcher draws its own, with the mark in the corner, the page names on
//! one baseline, and the thin lines that minimise and close. Holding the bar moves the window.

use rust_glass::context::HostCommand;
use rust_glass::prelude::*;
use rust_glass::winit::window::ResizeDirection;

use crate::app::Page;
use crate::window;

/// Height of the bar, in points.
pub const HEADER: f32 = 52.0;
/// The window's corner, which the backdrop and the panels follow.
pub const RADIUS: f32 = 16.0;
/// The width of the margin the pages keep from the window's edge.
pub const MARGIN: f32 = 24.0;

/// The page names, in the order the launcher shows them.
pub const PAGES: [(Page, &str); 7] = [
    (Page::Play, "HOME"),
    (Page::Settings, "SETTINGS"),
    (Page::Controls, "CONTROLS"),
    (Page::Mods, "MODS"),
    (Page::Saves, "SAVES"),
    (Page::Tools, "TOOLS"),
    (Page::About, "ABOUT"),
];

/// What the bar needs to know about the launcher.
pub struct Header<'a> {
    pub page: &'a mut Page,
}

/// Draws the bar, returning the rectangle the pages below it may use.
pub fn header(ctx: &mut Context, header: &mut Header) -> Rect {
    let screen = ctx.screen;
    let bar = Rect::from_min_size(screen.min, vec2(screen.width(), HEADER));
    // Decided inside the bar's region, acted on just below it: the context is borrowed until then.
    let mut clicked_close = false;
    let mut clicked_minimise = false;
    let mut dragging = false;

    region(ctx, "header", bar, |ui| {
        let mid = HEADER * 0.5;

        // The whole bar drags the window. Registered before the controls so they win the hit test
        // where they are drawn (rust-glass prefers the widget registered last under the pointer).
        let grip = Rect::from_min_size(
            vec2(screen.left() + 96.0, screen.top()),
            vec2((screen.width() - 192.0).max(0.0), HEADER),
        );
        dragging = ui.interact(Id::new("bar grip"), grip, Sense::Press).held;

        // Nothing else sits at the left of the bar. The owner asked for the breadcrumb and the library mark to go:
        // the wordmark belongs to Home's hero, where it is drawn large, not up here as a second small copy.

        // The page names, centred on the bar. Measured: they already land dead centre (window centre
        // 688 px, tabs 397..979), so this stays centred on the window rather than nudged toward the
        // window controls — an offset here reads as "off" from every other edge.
        // The row is tall enough for the name and, under it, the rule. Its top is raised 4 points
        // from the old 26-point row so that adding 8 points of height spends them underneath: the
        // labels stay on their old line and the rule has room below them.
        let row = Rect::from_min_size(vec2(screen.center().x - 320.0, mid - 17.0), vec2(640.0, 34.0));
        ui.in_rect(Id::new("pages"), row, |ui| {
            ui.horizontal_centered(|ui| {
                for (page, label) in PAGES {
                    let on = *header.page == page;
                    let response = ui.add(Button::new(label).plain());
                    if on {
                        // The rule sits under the whole name, not a stub at its centre: sized to
                        // the label, dropped just below the text and clear of its descenders so
                        // nothing crosses the letters.
                        let accent = ui.ctx.theme.accent;
                        let text = response.rect;
                        let width = (text.width() - 6.0).max(0.0);
                        let rule = Rect::from_min_size(
                            vec2(text.center().x - width * 0.5, text.bottom() + 6.0),
                            vec2(width, 2.0),
                        );
                        ui.painter().fill(rule, Corner::Radius(1.0), accent);
                    }
                    if response.clicked {
                        *header.page = page;
                    }
                }
            });
        });

        // Minimise and close: thin lines, as our launcher draws them rather than Windows' own.
        for (i, close) in [(0usize, true), (1, false)] {
            // Symmetric right margin with the page content's left: MARGIN, then 30.0 spacing lanes.
            let centre = vec2(screen.right() - MARGIN - 13.0 - i as f32 * 30.0, mid);
            let hit = Rect::from_center_size(centre, vec2(26.0, 26.0));
            let response = ui.interact(ui.make_id(("window control", i)), hit, Sense::Click);
            if response.hovered {
                ui.painter().fill(hit, Corner::Radius(8.0), Color::white(0.12));
            }
            let colour = if response.hovered { Color::WHITE } else { Color::white(0.62) };
            let mut painter = ui.painter();
            let width = 1.5;
            if close {
                painter.line(centre + vec2(-5.5, -5.5), centre + vec2(5.5, 5.5), width, colour);
                painter.line(centre + vec2(-5.5, 5.5), centre + vec2(5.5, -5.5), width, colour);
            } else {
                painter.line(centre + vec2(-6.0, 3.0), centre + vec2(6.0, 3.0), width, colour);
            }
            if response.clicked {
                if close {
                    clicked_close = true;
                } else {
                    clicked_minimise = true;
                }
            }
        }
    });

    // winit moves the window itself from here: it cannot be asked to while the bar is drawing.
    if dragging {
        window::drag(ctx.window);
    }
    if clicked_close {
        ctx.host_commands.push(HostCommand::Close);
    }
    if clicked_minimise {
        window::minimise(ctx.window);
    }

    // The pages start under the bar and keep the same margin from every edge.
    Rect::from_min_size(
        vec2(screen.left() + MARGIN, screen.top() + HEADER + 12.0),
        vec2(screen.width() - MARGIN * 2.0, screen.height() - HEADER - 12.0 - MARGIN),
    )
}

/// Starts a resize when the pointer presses one of the window's edges.
pub fn edges(ctx: &mut Context) {
    let screen = ctx.screen;
    let Some(edge) = window::edge_at(screen, ctx.input.pointer) else { return };
    // A strip along the edge the pointer is nearest: the middle of the window stays clickable.
    let strip = window::EDGE * 12.0;
    let rect = match edge {
        ResizeDirection::West => Rect::from_min_size(screen.min, vec2(strip, screen.height())),
        ResizeDirection::East => Rect::from_min_size(
            vec2(screen.right() - strip, screen.top()),
            vec2(strip, screen.height()),
        ),
        ResizeDirection::North => Rect::from_min_size(screen.min, vec2(screen.width(), strip)),
        ResizeDirection::South => Rect::from_min_size(
            vec2(screen.left(), screen.bottom() - strip),
            vec2(screen.width(), strip),
        ),
        _ => screen,
    };
    // A fresh press inside the strip: winit then draws the new edge from the pointer.
    let pressed = ctx.input.pressed && rect.contains(ctx.input.press_origin);
    if pressed {
        window::resize(ctx.window, edge);
    }
}
