// SPDX-License-Identifier: GPL-3.0-or-later

//! The eight pages. Home is the reference layout: the hero column on the left, two pills at the top
//! right, six glass boxes down the right side that spring open under the pointer, and the startup
//! report pill at the foot of the left column. The other pages lay out inside the frame's body
//! rectangle: Launcher settings, Game settings, Controls, Mods, Saves, Tools and About.

use std::rc::Rc;

use rust_glass::accessibility::Role;
use rust_glass::context::Cursor;
use rust_glass::prelude::*;
use rust_glass::text::TextLayout;
use rust_glass::Painter;

use crate::app::{Action, CatalogState, Launcher, Page, Pending};
use crate::commands;
use crate::catalog::{self, Support};
use crate::fx;
use crate::settings::{self, Settings as LauncherSettings, EXPECTED_EXE};
use crate::{cards, mods, saves, shell, theme};

/// The gap between everything on a page.
const GAP: f32 = 16.0;

/// The console profile in use: Series S, Series X, or PS5 Pro (Series X with the PS5 Pro picture preset).
fn profile_name(s: &LauncherSettings) -> &'static str {
    if s.ps5_pro {
        "PS5 Pro"
    } else if s.series_s {
        "Series S"
    } else {
        "Series X"
    }
}

/// The engine row: Victoria's usual Classic engine, or the experimental native engine. Shown only
/// when `native\victoria-native.exe` lies in its folder. Returns true when the player picked Native
/// and the first-time box must be shown first.
fn engine_row(ui: &mut Ui, engine: &mut String, native_there: bool) -> bool {
    let native = engine.as_str() == commands::NATIVE;
    // Also shown when Native is chosen but its program is gone, so the usual engine can be
    // chosen again instead of every PLAY falling back.
    if !native_there && !native {
        return false;
    }
    let mut ask_native = false;
    ui.horizontal(|ui| {
        ui.styled_text("ENGINE", TextStyle::new(10.0).weight(Weight::Semibold), Color::white(0.52));
        let usual = if native { Button::new("Usual").small() } else { Button::new("Usual").small().prominent() };
        if ui.add(usual).clicked() {
            *engine = commands::USUAL.to_string();
        }
        let second = if native {
            Button::new("Native (experimental)").small().prominent()
        } else {
            Button::new("Native (experimental)").small()
        };
        if ui.add(second).clicked() && !native && native_there {
            ask_native = true;
        }
    });
    if native_there {
        ui.caption("Usual: Victoria's Classic engine. Native (experimental): the second engine in native\\victoria-native.exe. It stays off until you turn it on; only PLAY uses it, and its first start makes its own shaders and pipelines ready.");
    } else {
        ui.caption("The native engine's program (native\\victoria-native.exe) is not in its folder: PLAY falls back to the usual engine and says why. Pick Usual to stop asking for it.");
    }
    ask_native
}

/// The first-time box for the native engine, built from the current settings.
fn native_pending(settings: &LauncherSettings, repo: &std::path::Path) -> Pending {
    let missing = commands::native_missing(settings, repo);
    let copies = settings.data_root().join("7952987A").join("saves-before-native");
    Pending::native_engine(&missing, &copies)
}

// ---------------------------------------------------------------------------------------------
// Home
// ---------------------------------------------------------------------------------------------

/// How many glass boxes sit down Home's right side: the five of the reference layout plus the
/// engine swap block at the foot of the stack.
const BOXES: usize = 6;
/// Their design geometry: width, the top of the first, height, the gap between them, and the
/// margin from the window's right edge.
const BOX_W: f32 = 245.0;
const BOX_TOP: f32 = 110.0;
const BOX_H: f32 = 76.0;
const BOX_GAP: f32 = 12.0;
const BOX_RIGHT: f32 = 23.0;
const BOX_RADIUS: f32 = 14.0;
/// What each box of the stack is called.
const BOX_TITLES: [&str; BOXES] = [
    "PROFILE",
    "UPSCALER & FG",
    "PIPELINE PRELOAD",
    "TRAINER & MODS",
    "DLC ENTITLEMENTS",
    "ENGINE",
];
/// The hero column's left edge, in design points from the window's left edge.
const HERO_X: f32 = 95.0;
/// The startup report pill: under the hero, at the foot of the left column. It rests off the left
/// edge and springs out when the pointer goes to its slot.
const LOGS_W: f32 = 168.0;
const LOGS_H: f32 = 29.0;
const LOGS_TOP: f32 = 550.0;

/// The small mark at the left of a box's bottom chip.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ChipMark {
    Target,
    Gear,
    List,
    Check,
}

/// The place box `i` occupies on Home: one of the six slots down the right side of the window.
fn home_slot(screen: Rect, i: usize) -> Rect {
    let k = shell::scale(screen);
    Rect::from_min_size(
        vec2(
            screen.right() - (BOX_RIGHT + BOX_W) * k,
            screen.top() + (BOX_TOP + i as f32 * (BOX_H + BOX_GAP)) * k,
        ),
        vec2(BOX_W * k, BOX_H * k),
    )
}

/// The place the startup report pill occupies: under the hero, at the foot of the left column.
fn logs_slot(screen: Rect) -> Rect {
    let k = shell::scale(screen);
    Rect::from_min_size(
        vec2(screen.left() + HERO_X * k, screen.top() + LOGS_TOP * k),
        vec2(LOGS_W * k, LOGS_H * k),
    )
}

/// The engine box's swap control: the outer capsule and its two halves, Classic (left) and Native
/// (right), at the box's top right.
fn engine_swap(rect: Rect, k: f32) -> (Rect, [Rect; 2]) {
    let outer = Rect::from_min_size(
        vec2(rect.right() - (13.0 + 94.0) * k, rect.min.y + 11.0 * k),
        vec2(94.0 * k, 20.0 * k),
    );
    let inner = outer.shrink(2.0 * k);
    let split_x = inner.min.x + inner.width() * 0.52;
    (
        outer,
        [
            Rect { min: inner.min, max: vec2(split_x, inner.max.y) },
            Rect { min: vec2(split_x, inner.min.y), max: inner.max },
        ],
    )
}

/// The profile box's switcher: the outer capsule and its three thirds (Series S, Series X, PS5 Pro),
/// along the bottom of the box.
fn profile_swap(rect: Rect, k: f32) -> (Rect, [Rect; 3]) {
    let pad = 15.0 * k;
    let outer = Rect::from_min_size(
        vec2(rect.min.x + pad, rect.min.y + 48.0 * k),
        vec2((rect.width() - pad * 2.0).max(60.0), 19.5 * k),
    );
    let inner = outer.shrink(1.8 * k);
    let third = inner.width() / 3.0;
    let seg = |i: usize| Rect {
        min: vec2(inner.min.x + third * i as f32, inner.min.y),
        max: vec2(inner.min.x + third * (i as f32 + 1.0), inner.max.y),
    };
    (outer, [seg(0), seg(1), seg(2)])
}

/// Home: the live beach behind the hero column on the left and a stack of glass boxes on the right.
///
/// Each box waits off the right edge in its own slot. When the pointer goes to the place a box
/// sits, that box alone springs open; when the pointer leaves, its spring settles it back. The
/// startup report pill at the foot of the left column works the same way, from the left edge. The
/// hero buttons and the two top pills light up under the pointer.
pub fn play(app: &mut Launcher, ctx: &mut Context, _body: Rect) {
    let screen = ctx.screen;
    let pointer = ctx.input.pointer;
    // Which slot the pointer is in, if any. Each block has its own spring, so they move one at a time.
    let hot = pointer.and_then(|p| (0..BOXES).find(|&i| home_slot(screen, i).contains(p)));
    let mut open = [0.0f32; BOXES];
    for i in 0..BOXES {
        open[i] = ctx.animate(
            Id::new(("home-box", i)),
            if hot == Some(i) { 1.0 } else { 0.0 },
            Tuning::new(0.42, 0.56),
        );
    }
    let hot_logs = pointer.is_some_and(|p| logs_slot(screen).contains(p));
    let logs_open = ctx.animate(Id::new("home-logs-open"), if hot_logs { 1.0 } else { 0.0 }, Tuning::new(0.42, 0.56));
    let glow = app.glow();
    region(ctx, "home", screen, |ui| {
        let k = shell::scale(screen);
        let time = ui.ctx.time as f32;
        home_hero(app, ui, screen, k, glow, time);
        home_pills(app, ui, screen, k, glow);
        home_boxes(app, ui, screen, k, glow, pointer, hot, open);
        home_logs(app, ui, screen, k, glow, logs_open, hot_logs);
    });
}

/// The box line nobody changes: what the hidden preload job uses, as the reference states it.
const PRELOAD_LINE: &str = "8 Workers · 32 GB RAM Allocation";

/// The left column: the wordmark, the runtime line, the key hints, PLAY and SAFE MODE, and the
/// launcher's state underneath.
fn home_hero(app: &mut Launcher, ui: &mut Ui, screen: Rect, k: f32, glow: Option<ImageId>, time: f32) {
    let hero_x = screen.left() + HERO_X * k;
    let cy = screen.center().y;
    let pulse = fx::pulse(time, 0.8, 0.0);
    let running = app.game_up();

    // The wordmark, 259 design points wide, sits over the subtitle with its middle on the hero's.
    let mark_w = 259.0 * k;
    let mark_h = mark_w * 657.0 / 1200.0;
    let mark_top = cy - 132.5 * k;
    {
        let mut p = ui.painter();
        if let Some(gl) = glow {
            fx::glow(
                &mut p,
                gl,
                vec2(hero_x + mark_w * 0.42, mark_top + mark_h * 0.58),
                vec2(mark_w * 1.35, mark_h * 2.1),
                Color::rgba(1.0, 0.32, 0.62, 0.13 + 0.05 * pulse),
            );
        }
        if let Some(wordmark) = app.wordmark() {
            p.image(
                Rect::from_min_size(vec2(hero_x, mark_top), vec2(mark_w, mark_h)),
                0.0,
                wordmark,
                Rect::from_min_size(Vec2::ZERO, vec2(1.0, 1.0)),
                Color::WHITE,
            );
        }
    }

    let subtitle = ui.layout_text(
        "Victoria Runtime · GTA VI (Xbox Series)",
        &TextStyle::new(17.2 * k).weight(Weight::Bold),
    );
    let body_style = TextStyle::new(13.6 * k);
    let hints: Vec<_> = [
        "Direct layer execution of Grand Theft Auto VI via Victoria.",
        "Press [F1] Settings, [F3] Performance Stats, [F9] Toggle HUD,",
        "or [F4] Menyoo Trainer.",
    ]
    .iter()
    .map(|line| ui.layout_text(line, &body_style))
    .collect();
    {
        let mut p = ui.painter();
        p.text(vec2(hero_x, cy + 7.0 * k), &subtitle, Color::WHITE);
        for (i, line) in hints.iter().enumerate() {
            p.text(vec2(hero_x, cy + (47.0 + 18.5 * i as f32) * k), line, Color::white(0.80));
        }
    }

    // PLAY (or STOP while the game is up) and SAFE MODE, side by side under the hints.
    let play_rect = Rect::from_min_size(vec2(hero_x, cy + 127.5 * k), vec2(100.0 * k, 42.0 * k));
    let safe_rect = Rect::from_min_size(vec2(hero_x + 119.0 * k, cy + 127.5 * k), vec2(126.0 * k, 42.0 * k));
    let play_label = ui.layout_text(
        if running { "STOP" } else { "PLAY" },
        &TextStyle::new(14.2 * k).weight(Weight::Bold),
    );
    let safe_label = ui.layout_text("SAFE MODE", &TextStyle::new(13.2 * k).weight(Weight::Bold));

    let play_resp = ui.interact(ui.make_id("home-play"), play_rect, Sense::Click);
    let play_hover = ui.ctx.animate_bool(ui.make_id("home-play-hover"), play_resp.hovered, Tuning::SNAP);
    let play_held = ui.ctx.animate_bool(ui.make_id("home-play-held"), play_resp.held, Tuning::PRESS);
    if play_resp.hovered {
        ui.ctx.cursor = Cursor::Pointer;
    }
    let play_rect = Rect::from_center_size(play_rect.center(), play_rect.size() * (1.0 - 0.035 * play_held));
    {
        let corner = Corner::Capsule;
        let r = play_rect;
        let mut p = ui.painter();
        if let Some(gl) = glow {
            if running {
                fx::glow(&mut p, gl, r.center(), vec2(r.width() * 1.7, r.height() * 2.6), Color::rgba(1.0, 0.30, 0.34, 0.34 + 0.18 * play_hover));
            } else {
                // The rim's light: cool on the left, pink on the right, as the reference has it.
                fx::glow(&mut p, gl, vec2(r.min.x + r.width() * 0.26, r.center().y), vec2(r.width() * 1.45, r.height() * 2.6), Color::rgba(0.42, 0.86, 1.0, 0.30 + 0.20 * play_hover));
                fx::glow(&mut p, gl, vec2(r.min.x + r.width() * 0.74, r.center().y), vec2(r.width() * 1.45, r.height() * 2.6), Color::rgba(1.0, 0.36, 0.74, 0.36 + 0.22 * play_hover));
            }
        }
        if running {
            p.fill(r, corner, Color::rgba(0.32, 0.07, 0.10, 0.86));
            p.stroke(r.shrink(0.6), corner, 1.4, Color::rgba(1.0, 0.52, 0.54, 0.90));
        } else {
            p.fill(r, corner, Color::rgb(0.90, 0.94, 1.0));
            p.gradient(
                r,
                corner,
                Color::rgba(0.84, 0.93, 1.0, 0.98),
                Color::rgba(1.0, 0.87, 0.96, 0.98),
                vec2(1.0, 0.20),
            );
            if play_hover > 0.01 {
                p.fill(r, corner, Color::white(0.14 * play_hover));
            }
            p.stroke(r.shrink(0.65), corner, 1.5, Color::rgba(0.84, 0.72, 1.0, 0.92));
        }
        let (label, icon, ink) = if running {
            (&play_label, Icon::Pause, Color::WHITE)
        } else {
            (&play_label, Icon::Play, Color::rgb(0.07, 0.06, 0.17))
        };
        let icon_sz = 15.0 * k;
        let gap = 7.0 * k;
        let start = r.center().x - (icon_sz + gap + label.size.x) * 0.5;
        p.icon(vec2(start + icon_sz * 0.5, r.center().y), icon_sz, icon, ink);
        p.text(vec2(start + icon_sz + gap, r.center().y - label.size.y * 0.5 - 0.6 * k), label, ink);
    }

    let safe_resp = ui.interact(ui.make_id("home-safe"), safe_rect, Sense::Click);
    let safe_hover = ui.ctx.animate_bool(ui.make_id("home-safe-hover"), safe_resp.hovered, Tuning::SNAP);
    if safe_resp.hovered {
        ui.ctx.cursor = Cursor::Pointer;
    }
    {
        let corner = Corner::Capsule;
        let r = safe_rect;
        let mut p = ui.painter();
        if let Some(gl) = glow {
            fx::glow(&mut p, gl, r.center(), vec2(r.width() * 1.30, r.height() * 1.9), Color::rgba(1.0, 0.84, 0.95, 0.12 + 0.20 * safe_hover));
        }
        p.fill(r, corner, Color::rgba(0.080, 0.075, 0.110, 0.64 + 0.08 * safe_hover));
        p.stroke(r.shrink(0.5), corner, 1.0, Color::white(0.30 + 0.32 * safe_hover));
        let icon_sz = 15.5 * k;
        let gap = 6.5 * k;
        let start = r.center().x - (icon_sz + gap + safe_label.size.x) * 0.5;
        glyph_shield(&mut p, vec2(start + icon_sz * 0.5, r.center().y), icon_sz, Color::white(0.94));
        p.text(
            vec2(start + icon_sz + gap, r.center().y - safe_label.size.y * 0.5 - 0.5 * k),
            &safe_label,
            Color::white(0.95),
        );
    }

    if play_resp.clicked {
        if running {
            app.pending = Some(Pending::stop());
            app.asking = true;
        } else {
            app.start_play(false);
        }
    }
    if safe_resp.clicked {
        app.start_play(true);
    }

    // One line under the buttons: what the launcher is doing, and any short note it has for you.
    let has_exe = settings::game_exe_present(&app.settings.game_dir);
    let (line, tone) = if !has_exe {
        (format!("Choose the game folder in Launcher settings: {EXPECTED_EXE} is not there"), theme::WARN)
    } else if running {
        (app.state.clone(), theme::PINK)
    } else {
        ("Ready to play".to_string(), Color::from_hsv(145.0, 0.55, 0.95))
    };
    let note = app.note().map(str::to_string);
    let line_layout = ui.layout_text(&line, &TextStyle::new(11.6 * k));
    let note_layout = note.as_ref().map(|text| ui.layout_text(text, &TextStyle::new(11.2 * k)));
    {
        let mut p = ui.painter();
        let y = cy + 181.0 * k;
        let dot = vec2(hero_x + 4.0 * k, y + line_layout.size.y * 0.5);
        let pulse2 = 0.5 + 0.5 * (time * 2.0).sin();
        if let Some(gl) = glow {
            fx::glow(&mut p, gl, dot, Vec2::splat(20.0 * k), tone.alpha(0.32 + 0.16 * pulse2));
        }
        p.fill(Rect::from_center_size(dot, Vec2::splat(6.5 * k)), Corner::Radius(3.25 * k), tone.alpha(0.85 + 0.15 * pulse2));
        p.text(vec2(hero_x + 14.0 * k, y), &line_layout, Color::white(0.84));
        if let Some(layout) = &note_layout {
            let nx = hero_x + 14.0 * k + line_layout.size.x + 16.0 * k;
            p.text(vec2(nx, y + 1.0 * k), layout, Color::white(0.62));
        }
    }
}

/// The two glass pills at the top right: the preload and intro state, and the console profile.
/// Both open Settings.
fn home_pills(app: &mut Launcher, ui: &mut Ui, screen: Rect, k: f32, glow: Option<ImageId>) {
    let preload = if app.settings.precompile { "PRELOAD READY" } else { "PRELOAD OFF" };
    let intro = if app.settings.skip_intro { "SKIP INTRO" } else { "INTRO PLAYS" };
    let profile = profile_name(&app.settings).to_uppercase();
    let style = TextStyle::new(11.2 * k).weight(Weight::Semibold);
    let l1 = ui.layout_text(&format!("{preload} · {intro}"), &style);
    let l2 = ui.layout_text(&format!("VICTORIA · {profile} PROFILE"), &style);
    let h = 32.0 * k;
    let y = screen.top() + 19.0 * k;
    let w2 = 12.0 * k + 16.0 * k + 7.0 * k + l2.size.x + 14.0 * k;
    let w1 = 12.0 * k + 16.0 * k + 7.0 * k + l1.size.x + 14.0 * k;
    let r2 = Rect::from_min_size(vec2(screen.right() - 24.0 * k - w2, y), vec2(w2, h));
    let r1 = Rect::from_min_size(vec2(r2.min.x - 11.0 * k - w1, y), vec2(w1, h));
    // The window controls slide in over the profile pill's corner; the pill fades out from under
    // them while they are there, and takes no clicks until they have gone.
    let profile_shown = 1.0 - app.controls_open.clamp(0.0, 1.0);
    let mut go_settings = false;
    for (i, (rect, layout)) in [(r1, &l1), (r2, &l2)].into_iter().enumerate() {
        let vis = if i == 1 { profile_shown } else { 1.0 };
        let live = vis >= 0.5;
        let resp = ui.interact(ui.make_id(("home-pill", i)), rect, if live { Sense::Click } else { Sense::Hover });
        if !live {
            continue;
        }
        let hov = ui.ctx.animate_bool(ui.make_id(("home-pill-hover", i)), resp.hovered, Tuning::SNAP);
        if resp.hovered {
            ui.ctx.cursor = Cursor::Pointer;
        }
        let corner = Corner::Capsule;
        let mut p = ui.painter();
        p.opacity = vis;
        if let Some(gl) = glow {
            fx::glow(&mut p, gl, rect.center(), vec2(rect.width() * 1.15, rect.height() * 2.4), Color::rgba(1.0, 0.44, 0.74, 0.08 + 0.20 * hov));
        }
        p.fill(rect, corner, Color::rgba(0.105, 0.100, 0.135, 0.44 + 0.12 * hov));
        p.gradient(rect, corner, Color::white(0.07 + 0.08 * hov), Color::rgba(1.0, 1.0, 1.0, 0.0), vec2(0.0, 1.0));
        p.stroke(rect.shrink(0.5), corner, 1.0, Color::white(0.24 + 0.32 * hov));
        let ic = vec2(rect.min.x + 20.0 * k, rect.center().y);
        let green = Color::rgb(0.36, 0.78, 0.50);
        if i == 0 {
            // A green disc with a tick when the preload is ready; a dim ring when it is off.
            let (fill, tick) = if app.settings.precompile {
                (green, Color::WHITE)
            } else {
                (Color::rgba(0.45, 0.46, 0.52, 0.85), Color::white(0.75))
            };
            p.fill(Rect::from_center_size(ic, Vec2::splat(15.0 * k)), Corner::Radius(7.5 * k), fill);
            p.icon(ic, 10.5 * k, Icon::Check, tick);
        } else {
            p.icon(ic, 16.0 * k, Icon::Gear, green);
        }
        p.text(vec2(ic.x + 8.0 * k + 7.0 * k, rect.center().y - layout.size.y * 0.5), layout, Color::white(0.96));
        if resp.clicked {
            go_settings = true;
        }
    }
    if go_settings {
        app.page = Page::GameSettings;
    }
}

/// The stack of six glass boxes on Home's right side. Each one is hidden off the right edge in
/// its own slot until the pointer goes there, then springs open and shows its own live state.
#[allow(clippy::too_many_arguments)]
fn home_boxes(
    app: &mut Launcher,
    ui: &mut Ui,
    screen: Rect,
    k: f32,
    glow: Option<ImageId>,
    pointer: Option<Vec2>,
    hot: Option<usize>,
    open: [f32; BOXES],
) {
    let corner = Corner::Radius(BOX_RADIUS * k);
    let pad = 15.0 * k;
    let title_style = TextStyle::new(14.2 * k).weight(Weight::Bold);
    let line_style = TextStyle::new(12.6 * k);
    let chip_style = TextStyle::new(9.5 * k).weight(Weight::Semibold);

    // Everything the boxes say, taken from the launcher once so the drawing below is read-only.
    let s = &app.settings;
    let series_s = s.series_s;
    let ps5_pro = s.ps5_pro;
    // The profile box's switcher: Series S, Series X or PS5 Pro. Two springs make one sliding value:
    // 0 for Series S, 1 for Series X and 2 for PS5 Pro.
    let profile_pick = if ps5_pro { 2 } else if series_s { 0 } else { 1 };
    let profile_t = ui.ctx.animate_bool(Id::new("home-profile-past-s"), profile_pick >= 1, Tuning::SMOOTH)
        + ui.ctx.animate_bool(Id::new("home-profile-pro"), profile_pick == 2, Tuning::SMOOTH);
    let profile_style = TextStyle::new(8.8 * k).weight(Weight::Semibold);
    let profile_meta = [("SERIES S", Icon::Xbox), ("SERIES X", Icon::Xbox), ("PS5 PRO", Icon::PlayStation)];
    let profile_text = profile_meta.map(|(name, _)| ui.layout_text(name, &profile_style));
    let profile_icons = profile_meta.map(|(_, icon)| icon);
    let (_, profile_rest) = profile_swap(home_slot(screen, 0), k);
    let profile_hov = [0usize, 1, 2].map(|j| {
        let over = open[0] > 0.55 && pointer.is_some_and(|q| profile_rest[j].contains(q));
        ui.ctx.animate_bool(Id::new(("home-profile-hover", j)), over, Tuning::SNAP)
    });
    // While a preload job runs the bar follows its live percent; at rest it says whether the preload
    // is switched on, not a made-up number.
    let (preload_frac, preload_label) = match &app.preload {
        Some(pre) => (pre.percent as f32 / 100.0, format!("{}%", pre.percent)),
        None if s.precompile => (1.0, "READY".to_string()),
        None => (0.0, "OFF".to_string()),
    };
    let scripts = script_count(app);
    let upscaler = upscaler_line(s);
    let auto_on = s.dlss || s.frame_gen > 0 || s.fsr_frame_gen;
    let native_on = s.engine == commands::NATIVE;

    // The engine box's swap control: which half the pointer is on, and how far the lit half has
    // slid towards Native. Stepped every frame, so it never jumps when the box opens.
    let (_, engine_segs) = engine_swap(home_slot(screen, 5), k);
    let engine_hovering = [
        open[5] > 0.55 && pointer.is_some_and(|q| engine_segs[0].contains(q)),
        open[5] > 0.55 && pointer.is_some_and(|q| engine_segs[1].contains(q)),
    ];
    let engine_hov = [
        ui.ctx.animate_bool(Id::new(("home-engine-hover", 0usize)), engine_hovering[0], Tuning::SNAP),
        ui.ctx.animate_bool(Id::new(("home-engine-hover", 1usize)), engine_hovering[1], Tuning::SNAP),
    ];
    let engine_t = ui.ctx.animate_bool(Id::new("home-engine-swap"), native_on, Tuning::SMOOTH);
    let engine_style = TextStyle::new(8.4 * k).weight(Weight::Semibold);
    let mut engine_pick: Option<bool> = None;

    for i in 0..BOXES {
        let o = open[i];
        let alpha = o.clamp(0.0, 1.0);
        let rest = home_slot(screen, i);
        // Hidden: the box rests just past the right edge. Open: fully in its slot.
        let slide = (1.0 - o) * (rest.width() + 34.0 * k);
        let rect = Rect::from_min_size(vec2(rest.min.x + slide, rest.min.y), rest.size());

        // While a box rests, a small handle at the window's right edge marks where it lives.
        let sliver = (1.0 - alpha) * if hot == Some(i) { 0.0 } else { 1.0 };
        if sliver > 0.01 {
            let c = vec2(screen.right() - 6.0 * k, rest.center().y);
            let mut p = ui.painter();
            p.fill(Rect::from_center_size(c, vec2(3.4 * k, 26.0 * k)), Corner::Capsule, Color::white(0.30 * sliver));
        }
        if alpha <= 0.01 {
            continue;
        }

        let hovered = pointer.is_some_and(|q| rect.contains(q));
        let hover = ui.ctx.animate_bool(Id::new(("home-box-hover", i)), hovered, Tuning::SNAP);
        let opens = matches!(i, 0 | 1 | 3);
        // The box's own hit area comes first so the toggle and the bar below it win where they sit.
        let resp = ui.interact(
            Id::new(("home-box-hit", i)),
            rect,
            if opens { Sense::Click } else { Sense::Hover },
        );
        if resp.hovered {
            ui.ctx.cursor = Cursor::Pointer;
        }

        let mut g = Glass::new(rect, corner, ui.ctx.theme.regular);
        let _ = ui.ctx.prepare_glass(Id::new(("home-box-glass", i)), &mut g, false);
        {
            let mut p = ui.painter();
            p.opacity = alpha;
            if let Some(gl) = glow {
                fx::glow(
                    &mut p,
                    gl,
                    rect.center(),
                    vec2(rect.width() * 1.30, rect.height() * 1.75),
                    Color::rgba(1.0, 0.42, 0.72, 0.06 + 0.14 * hover),
                );
            }
            p.shadow(rect, corner, 12.0 * k, Color::black(0.22));
            p.glass(&g);
            p.fill(rect, corner, Color::rgba(0.10, 0.095, 0.125, 0.24 + 0.05 * hover));
            p.gradient(rect, corner, Color::white(0.10 + 0.05 * hover), Color::rgba(1.0, 1.0, 1.0, 0.0), vec2(0.0, 1.0));
            p.stroke(rect.shrink(0.5), corner, 1.0, Color::white(0.26 + 0.28 * hover));
        }

        let title = ui.layout_text(BOX_TITLES[i], &title_style);
        let (line_text, chip_text, mark) = match i {
            0 => {
                let line = if ps5_pro {
                    "Higher picture preset on Series X"
                } else if series_s {
                    "Less memory · Xbox Series S"
                } else {
                    "Full fidelity · Xbox Series X"
                };
                (line.to_string(), String::new(), ChipMark::Target)
            }
            1 => (
                upscaler.clone(),
                if auto_on { "AUTO-UPSCALING ENABLED".to_string() } else { "AUTO-UPSCALING OFF".to_string() },
                ChipMark::Gear,
            ),
            2 => (PRELOAD_LINE.to_string(), String::new(), ChipMark::Target),
            3 => (
                "Victoria Menyoo - [F4] - bin/mods loaded".to_string(),
                format!("{scripts} {} ACTIVE", if scripts == 1 { "SCRIPT" } else { "SCRIPTS" }),
                ChipMark::List,
            ),
            4 => (
                "Ultimate + Vintage Vice City Pack".to_string(),
                "VERIFIED & MOUNTED".to_string(),
                ChipMark::Check,
            ),
            _ => {
                let line = if native_on {
                    "Native engine · Experimental build"
                } else {
                    "Classic engine · Victoria Runtime"
                };
                let chip = format!("ACTIVE: {} ENGINE", if native_on { "NATIVE" } else { "CLASSIC" });
                (line.to_string(), chip, ChipMark::Target)
            }
        };
        let line = ui.layout_text(&line_text, &line_style);
        // Long lines (a fuller upscaler setting, for one) shrink to stay inside the box's padding.
        let line_scale = ((rect.width() - pad * 2.0) / line.size.x.max(1.0)).min(1.0);
        let chip = ui.layout_text(&chip_text, &chip_style);
        let pre_label = ui.layout_text(&preload_label, &TextStyle::new(10.8 * k).weight(Weight::Semibold));
        // The engine box's swap control and its two labels. The lit half is rust-glass, like the
        // boxes themselves: one capsule that slides to the engine in use.
        let swap = if i == 5 {
            let (outer, segs) = engine_swap(rect, k);
            let hl = Rect {
                min: vec2(segs[0].min.x + (segs[1].min.x - segs[0].min.x) * engine_t, segs[0].min.y),
                max: vec2(segs[0].max.x + (segs[1].max.x - segs[0].max.x) * engine_t, segs[0].max.y),
            };
            let sel_hov = if native_on { engine_hov[1] } else { engine_hov[0] };
            let mut g = Glass::new(hl, Corner::Capsule, ui.ctx.theme.regular);
            g.material.tint = Some(Color::white(0.26 + 0.08 * sel_hov));
            let _ = ui.ctx.prepare_glass(Id::new("home-engine-glass"), &mut g, false);
            Some((
                outer,
                segs,
                hl,
                g,
                ui.layout_text("CLASSIC", &engine_style),
                ui.layout_text("NATIVE", &engine_style),
            ))
        } else {
            None
        };
        // The profile box's switcher: a track with a rust-glass lit third that slides to the mode in
        // use, like the engine swap below.
        let profile_art = if i == 0 {
            let (outer, segs) = profile_swap(rect, k);
            let step = segs[1].min.x - segs[0].min.x;
            let hl = Rect::from_min_size(vec2(segs[0].min.x + step * profile_t, segs[0].min.y), segs[0].size());
            let mut g = Glass::new(hl, Corner::Capsule, ui.ctx.theme.regular);
            g.material.tint = Some(Color::white(0.26 + 0.08 * profile_hov[profile_pick]));
            let _ = ui.ctx.prepare_glass(Id::new("home-profile-glass"), &mut g, false);
            Some((outer, segs, hl, g))
        } else {
            None
        };
        let x = rect.min.x + pad;
        {
            let mut p = ui.painter();
            p.opacity = alpha;
            p.text(vec2(x, rect.min.y + 8.5 * k), &title, Color::white(0.97));
            let line_at = vec2(x, rect.min.y + 26.5 * k);
            p.text_scaled(line_at, &line, Color::white(0.90), line_scale, line_at);
            if i == 2 {
                // The preload bar: its fill follows the job live; its label sits on the right.
                let bar = Rect::from_min_size(
                    vec2(x, rect.min.y + 51.0 * k),
                    vec2((rect.width() - (15.0 + 50.0) * k).max(24.0), 6.5 * k),
                );
                let cap = Corner::Capsule;
                p.fill(bar, cap, Color::rgba(0.06, 0.055, 0.08, 0.50));
                p.stroke(bar.shrink(0.4), cap, 0.8, Color::white(0.16));
                let frac = preload_frac.clamp(0.0, 1.0);
                if frac > 0.0 {
                    let w = (bar.width() * frac).max(bar.height());
                    p.gradient(
                        Rect::from_min_size(bar.min, vec2(w, bar.height())),
                        cap,
                        Color::rgb(1.0, 0.96, 0.98),
                        Color::rgb(1.0, 0.80, 0.90),
                        vec2(1.0, 0.0),
                    );
                }
                p.text(
                    vec2(rect.right() - 13.0 * k - pre_label.size.x, bar.center().y - pre_label.size.y * 0.5),
                    &pre_label,
                    Color::white(0.92),
                );
            } else if let Some((outer, segs, hl, g)) = &profile_art {
                // The profile switcher: a dark track with a rust-glass lit third that slides to the
                // mode in use. Each third has its console's mark and name.
                let cap = Corner::Capsule;
                let sel_hov = profile_hov[profile_pick];
                p.fill(*outer, cap, Color::rgba(0.06, 0.055, 0.08, 0.55));
                p.stroke(outer.shrink(0.4), cap, 0.8, Color::white(0.18));
                p.glass(g);
                p.stroke(hl.shrink(0.4), cap, 0.8, Color::white(0.24 + 0.20 * sel_hov));
                for (j, (seg, layout)) in segs.iter().zip(profile_text.iter()).enumerate() {
                    let selected = j == profile_pick;
                    let a = if selected { 0.98 } else { 0.58 + 0.24 * profile_hov[j] };
                    let ink = Color::white(a);
                    let w = 10.5 * k + 4.0 * k + layout.size.x;
                    let start = seg.center().x - w * 0.5;
                    p.icon(vec2(start + 5.25 * k, seg.center().y), 10.5 * k, profile_icons[j], ink);
                    p.text(vec2(start + 10.5 * k + 4.0 * k, seg.center().y - layout.size.y * 0.5), layout, ink);
                }
            } else {
                let chip_w = 10.0 * k + 11.0 * k + 4.0 * k + chip.size.x + 9.0 * k;
                let chip_rect = Rect::from_min_size(vec2(x, rect.min.y + 48.5 * k), vec2(chip_w, 17.5 * k));
                draw_chip(&mut p, chip_rect, k, mark, &chip);
            }
            if let Some((outer, segs, hl, g, classic, native)) = &swap {
                // The engine swap: a dark track with a rust-glass lit half that slides to the engine in use.
                let cap = Corner::Capsule;
                let sel_hov = if native_on { engine_hov[1] } else { engine_hov[0] };
                p.fill(*outer, cap, Color::rgba(0.06, 0.055, 0.08, 0.55));
                p.stroke(outer.shrink(0.4), cap, 0.8, Color::white(0.18));
                p.glass(g);
                p.stroke(hl.shrink(0.4), cap, 0.8, Color::white(0.24 + 0.20 * sel_hov));
                for (j, (seg, layout)) in [(&segs[0], classic), (&segs[1], native)].into_iter().enumerate() {
                    let selected = (j == 1) == native_on;
                    let a = if selected { 0.98 } else { 0.58 + 0.24 * engine_hov[j] };
                    p.text_centered(*seg, layout, Color::white(a), 1.0);
                }
            }
        }

        // The profile box's three modes take clicks ahead of the box's own open area.
        let mut profile_clicked: Option<usize> = None;
        if i == 0 {
            let (_, segs) = profile_swap(rect, k);
            for j in 0..3usize {
                let r = ui.interact(Id::new(("home-profile-seg", j)), segs[j], Sense::Click);
                if r.hovered {
                    ui.ctx.cursor = Cursor::Pointer;
                }
                if r.clicked && o > 0.55 {
                    profile_clicked = Some(j);
                }
            }
        }
        if let Some(pick) = profile_clicked {
            app.settings.series_s = pick == 0;
            app.settings.series_x = pick != 0;
            app.settings.ps5_pro = pick == 2;
            app.save();
        }
        // The engine box's two halves take clicks ahead of the box's own hover area.
        if i == 5 {
            let (_, segs) = engine_swap(rect, k);
            for (j, native_side) in [(0usize, false), (1usize, true)] {
                let r = ui.interact(Id::new(("home-engine-seg", j)), segs[j], Sense::Click);
                if r.hovered {
                    ui.ctx.cursor = Cursor::Pointer;
                }
                if r.clicked && o > 0.55 {
                    engine_pick = Some(native_side);
                }
            }
        }
        if opens && resp.clicked && o > 0.55 {
            app.page = match i {
                0 | 1 => Page::GameSettings,
                _ => Page::Mods,
            };
        }
    }
    if let Some(native) = engine_pick {
        if native && !native_on {
            if commands::native_there(&app.settings, &app.repo) {
                // First switch to Native asks first, as the Game settings page does.
                app.pending = Some(native_pending(&app.settings, &app.repo));
                app.asking = true;
            } else {
                app.flash("Native engine not installed: native\\victoria-native.exe is not in its folder.");
            }
        } else if !native && native_on {
            app.settings.engine = commands::USUAL.to_string();
            app.save();
        }
    }
}

/// The bottom line of a box: a small mark and a capitalised fact in a faint capsule.
fn draw_chip(p: &mut Painter, rect: Rect, k: f32, mark: ChipMark, text: &Rc<TextLayout>) {
    let cap = Corner::Capsule;
    p.fill(rect, cap, Color::white(0.11));
    p.stroke(rect.shrink(0.4), cap, 0.8, Color::white(0.14));
    let ic = vec2(rect.min.x + 14.5 * k, rect.center().y);
    let ink = Color::white(0.82);
    match mark {
        ChipMark::Target => {
            let tau = std::f32::consts::TAU;
            p.arc(ic, 4.6 * k, 1.1 * k, 0.0, tau, ink, ink);
            p.fill(Rect::from_center_size(ic, Vec2::splat(3.0 * k)), Corner::Radius(1.5 * k), ink);
        }
        ChipMark::Gear => p.icon(ic, 10.5 * k, Icon::Gear, ink),
        ChipMark::List => p.icon(ic, 10.5 * k, Icon::Layers, ink),
        ChipMark::Check => p.icon(ic, 10.5 * k, Icon::Check, Color::white(0.88)),
    }
    p.text(
        vec2(rect.min.x + 10.0 * k + 11.0 * k + 4.0 * k, rect.center().y - text.size.y * 0.5),
        text,
        Color::white(0.84),
    );
}

/// The startup report pill at the foot of the left column: it rests off the left edge as a small
/// handle and springs out when the pointer goes to its slot. A click opens the report in the logs
/// folder.
#[allow(clippy::too_many_arguments)]
fn home_logs(
    app: &mut Launcher,
    ui: &mut Ui,
    screen: Rect,
    k: f32,
    glow: Option<ImageId>,
    open: f32,
    hot: bool,
) {
    let rest = logs_slot(screen);
    let alpha = open.clamp(0.0, 1.0);
    // While it rests, a small handle at the window's left edge marks where it lives.
    let sliver = (1.0 - alpha) * if hot { 0.0 } else { 1.0 };
    if sliver > 0.01 {
        let c = vec2(screen.left() + 6.0 * k, rest.center().y);
        let mut p = ui.painter();
        p.fill(Rect::from_center_size(c, vec2(3.4 * k, 26.0 * k)), Corner::Capsule, Color::white(0.30 * sliver));
    }
    if alpha <= 0.01 {
        return;
    }
    // Hidden: just off the left edge. Open: fully in its slot under the hero.
    let slide = -(1.0 - open) * (rest.width() + rest.min.x - screen.left() + 24.0 * k);
    let rect = Rect::from_min_size(vec2(rest.min.x + slide, rest.min.y), rest.size());
    let layout = ui.layout_text("STARTUP REPORT LOGS", &TextStyle::new(11.0 * k).weight(Weight::Semibold));
    // The fixed slot width leaves 123 design points for the label, between the left padding and
    // the chevron; a wider label shrinks to fit.
    let fit = ((rect.width() - (14.0 + 7.0 + 11.0 + 13.0) * k) / layout.size.x.max(1.0)).min(1.0);
    let resp = ui.interact(ui.make_id("home-logs"), rect, Sense::Click);
    let hov = ui.ctx.animate_bool(ui.make_id("home-logs-hover"), resp.hovered, Tuning::SNAP);
    if resp.hovered {
        ui.ctx.cursor = Cursor::Pointer;
    }
    {
        let cap = Corner::Capsule;
        let mut p = ui.painter();
        p.opacity = alpha;
        if let Some(gl) = glow {
            fx::glow(&mut p, gl, rect.center(), vec2(rect.width() * 1.25, rect.height() * 2.3), Color::rgba(1.0, 0.44, 0.74, 0.10 + 0.20 * hov));
        }
        p.fill(rect, cap, Color::rgba(0.080, 0.075, 0.100, 0.58 + 0.10 * hov));
        p.stroke(rect.shrink(0.5), cap, 1.0, Color::white(0.30 + 0.32 * hov));
        let label_at = vec2(rect.min.x + 14.0 * k, rect.center().y - layout.size.y * 0.5 * fit);
        p.text_scaled(label_at, &layout, Color::white(0.94), fit, label_at);
        let cx = rect.right() - 13.0 * k - 5.5 * k + 2.5 * k * hov;
        p.icon(vec2(cx, rect.center().y), 11.0 * k, Icon::ChevronRight, Color::white(0.90));
    }
    if resp.clicked && open > 0.55 {
        app.open_logs();
    }
}

/// The status line's shield: an outline with a small keyhole mark inside it.
fn glyph_shield(p: &mut Painter, c: Vec2, size: f32, color: Color) {
    let u = |x: f32, y: f32| vec2(c.x + (x / 24.0 - 0.5) * size, c.y + (y / 24.0 - 0.5) * size);
    let w = (1.9 / 24.0 * size).max(1.0);
    let pts = [
        (12.0, 3.0),
        (19.2, 5.9),
        (19.0, 11.4),
        (17.6, 14.9),
        (15.0, 18.0),
        (12.0, 20.6),
        (9.0, 18.0),
        (6.4, 14.9),
        (5.0, 11.4),
        (4.8, 5.9),
    ];
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        p.line(u(a.0, a.1), u(b.0, b.1), w, color);
    }
    p.line(u(12.0, 7.6), u(12.0, 12.4), w, color);
    p.fill(
        Rect::from_center_size(u(12.0, 15.4), Vec2::splat(size * 2.6 / 24.0)),
        Corner::Radius(size * 1.3 / 24.0),
        color,
    );
}

/// The upscaler and frame generation line, from the launcher's settings.
fn upscaler_line(s: &LauncherSettings) -> String {
    let up = if s.dlss {
        match s.dlss_mode.as_str() {
            "quality" => "DLSS Quality",
            "balanced" => "DLSS Balanced",
            "performance" => "DLSS Performance",
            "ultra" => "DLSS Ultra Perf",
            _ => "DLSS",
        }
    } else {
        "No DLSS"
    };
    let fg = if s.no_frame_gen {
        "No FG".to_string()
    } else if s.fsr_frame_gen {
        "FSR FG".to_string()
    } else {
        match s.frame_gen {
            0 => "No FG".to_string(),
            n => format!("MFG {n}x"),
        }
    };
    format!("OptiScaler v0.9.5 · {up} / {fg}")
}

/// How many mod scripts are active: native mods, VISE plugins and scripts, and Lua mods. The
/// folders are read at most once every two seconds, so the live backdrop never waits on a scan.
fn script_count(app: &Launcher) -> usize {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static CACHE: Mutex<Option<(Instant, usize)>> = Mutex::new(None);
    if let Ok(guard) = CACHE.lock()
        && let Some((at, n)) = *guard
        && at.elapsed() < Duration::from_secs(2)
    {
        return n;
    }
    let dir = settings::mods_dir_of(&app.settings, &app.repo);
    let (rows, _) = mods::list(&dir);
    let custom = if app.settings.mods_dir.trim().is_empty() { None } else { Some(dir.as_path()) };
    let native = mods::scan_native(&app.repo, custom);
    let native_on = native.mods.iter().filter(|m| m.enabled && !m.shadowed).count();
    let vise_on = mods::scan_vise(&app.repo)
        .filter(|v| v.enabled())
        .map(|v| v.plugins.iter().filter(|i| i.enabled).count() + v.scripts.iter().filter(|i| i.enabled).count())
        .unwrap_or(0);
    let n = native_on + vise_on + rows.len();
    if let Ok(mut guard) = CACHE.lock() {
        *guard = Some((Instant::now(), n));
    }
    n
}



/// A small status line with a gently pulsing dot, used for the launcher's current state.
fn status_inline(ui: &mut Ui, text: &str, tone: Color, glow: Option<ImageId>, strong: bool) {
    let style = TextStyle::new(if strong { 11.5 } else { 10.5 });
    let layout = ui.layout_text(text, &style);
    let width = layout.size.x + 18.0;
    let height = layout.size.y.max(15.0);
    let rect = ui.allocate(vec2(width, height));
    let time = ui.ctx.time as f32;
    let pulse = 0.5 + 0.5 * (time * 2.0).sin();
    let dot_c = vec2(rect.min.x + 5.0, rect.center().y);
    let mut p = ui.painter();
    if let Some(g) = glow {
        fx::glow(
            &mut p,
            g,
            dot_c,
            Vec2::splat(if strong { 22.0 } else { 17.0 }),
            tone.alpha(0.34 + 0.16 * pulse),
        );
    }
    p.fill(
        Rect::from_center_size(dot_c, Vec2::splat(if strong { 7.0 } else { 5.5 })),
        Corner::Radius(4.0),
        tone.alpha(0.82 + 0.18 * pulse),
    );
    p.text(
        vec2(rect.min.x + 15.0, rect.min.y + (height - layout.size.y) * 0.5),
        &layout,
        Color::white(if strong { 0.72 } else { 0.60 }),
    );
}

fn status_pill(ui: &mut Ui, text: &str, tone: Color, glow: Option<ImageId>, time: f32) {
    let style = TextStyle::new(10.0).weight(Weight::Semibold);
    let layout = ui.layout_text(text, &style);
    let rect = ui.allocate(vec2(layout.size.x + 30.0, 24.0));
    let pulse = fx::pulse(time, 1.7, 0.0);
    let mut p = ui.painter();
    if let Some(g) = glow {
        fx::glow(
            &mut p,
            g,
            vec2(rect.min.x + 12.0, rect.center().y),
            Vec2::splat(20.0),
            tone.alpha(0.28 + 0.12 * pulse),
        );
    }
    p.fill(rect, Corner::Capsule, Color::white(0.055));
    p.stroke(rect, Corner::Capsule, 1.0, tone.alpha(0.30));
    p.fill(
        Rect::from_center_size(vec2(rect.min.x + 11.0, rect.center().y), Vec2::splat(5.0)),
        Corner::Radius(2.5),
        tone.alpha(0.85 + 0.15 * pulse),
    );
    p.text(
        vec2(rect.min.x + 19.0, rect.center().y - layout.size.y * 0.5),
        &layout,
        Color::white(0.80),
    );
}

fn summary_chip(ui: &mut Ui, text: &str, glow: Option<ImageId>, tone: Color, time: f32) {
    let style = TextStyle::new(9.5).weight(Weight::Semibold);
    let layout = ui.layout_text(text, &style);
    let rect = ui.allocate(vec2(layout.size.x + 24.0, 24.0));
    ui.space(0.0);
    let pulse = fx::pulse(time, 1.8, 0.0);
    {
        if let Some(g) = glow {
            fx::glow(
                &mut ui.painter(),
                g,
                vec2(rect.min.x + 11.0, rect.center().y),
                Vec2::splat(17.0),
                tone.alpha(0.20 + 0.08 * pulse),
            );
        }
    }
    let mut p = ui.painter();
    p.fill(rect, Corner::Capsule, Color::white(0.055));
    p.stroke(rect, Corner::Capsule, 1.0, tone.alpha(0.26));
    p.fill(
        Rect::from_center_size(vec2(rect.min.x + 10.0, rect.center().y), Vec2::splat(4.5)),
        Corner::Radius(2.25),
        tone.alpha(0.85 + 0.15 * pulse),
    );
    p.text(
        vec2(rect.min.x + 17.0, rect.center().y - layout.size.y * 0.5),
        &layout,
        Color::white(0.82),
    );
}

fn settings_summary_chips(ui: &mut Ui, s: &LauncherSettings, glow: Option<ImageId>, time: f32) {
    let console = profile_name(s).to_uppercase();
    let preload = if s.precompile { "ON" } else { "OFF" };
    let intro = if s.skip_intro { "SKIPPED" } else { "PLAYS" };
    ui.horizontal_with_gap(8.0, |ui| {
        summary_chip(ui, &console, glow, Color::from_hsv(330.0, 0.55, 0.98), time);
        summary_chip(ui, &format!("PIPELINES {preload}"), glow, Color::rgb(0.62, 0.78, 1.0), time);
        summary_chip(ui, &format!("INTRO {intro}"), glow, Color::rgb(1.0, 0.72, 0.52), time);
        summary_chip(ui, "TRAINER MENYOO F4", glow, Color::from_hsv(145.0, 0.55, 0.95), time);
    });
}

fn section_header(
    ui: &mut Ui,
    icon: Icon,
    title: &str,
    note: &str,
    accent: Color,
    glow: Option<ImageId>,
    action: Option<&str>,
) -> bool {
    let width = ui.available_width();
    let action_w = if action.is_some() { 164.0 } else { 0.0 };
    let text_w = (width - 48.0 - if action.is_some() { action_w + 12.0 } else { 0.0 }).max(140.0);
    let title_layout = ui.layout_text(title, &TextStyle::new(12.5).weight(Weight::Semibold));
    let note_layout = ui.layout_text(note, &TextStyle::new(10.5).wrap(text_w));
    let row_h = (22.0 + note_layout.size.y + 4.0).max(40.0);
    let row = ui.allocate(vec2(width, row_h));
    let tile = Rect::from_min_size(vec2(row.min.x, row.min.y + 2.0), vec2(36.0, 36.0));
    let time = ui.ctx.time as f32;
    let pulse = fx::pulse(time, 1.3, 0.0);
    {
        let mut p = ui.painter();
        if let Some(g) = glow {
            fx::glow(
                &mut p,
                g,
                tile.center(),
                vec2(62.0, 62.0),
                accent.alpha(0.24 + 0.08 * pulse),
            );
        }
        p.fill(tile, Corner::Radius(11.0), Color::rgba(0.03, 0.025, 0.06, 0.38));
        p.fill(tile, Corner::Radius(11.0), accent.alpha(0.17));
        p.stroke(tile, Corner::Radius(11.0), 1.0, accent.alpha(0.44));
        p.icon(tile.center(), 18.0, icon, accent.lerp(Color::WHITE, 0.58));
    }
    {
        let mut p = ui.painter();
        p.text(vec2(row.min.x + 48.0, row.min.y + 2.0), &title_layout, Color::white(0.92));
        p.text(vec2(row.min.x + 48.0, row.min.y + 21.0), &note_layout, Color::white(0.46));
    }
    let mut clicked = false;
    if let Some(label) = action {
        let button_rect = Rect::from_min_size(
            vec2(row.max.x - action_w, row.min.y + 4.0),
            vec2(action_w, 32.0),
        );
        ui.row_in_rect("section-action", button_rect, |ui| {
            if ui.add(Button::new(label).small().width(action_w)).clicked() {
                clicked = true;
            }
        });
    }
    ui.space(14.0);
    clicked
}

fn game_folder_block(ui: &mut Ui, dir: &mut String, glow: Option<ImageId>) {
    ui.styled_text(
        "INSTALL LOCATION",
        TextStyle::new(10.0).weight(Weight::Semibold),
        Color::white(0.52),
    );
    let width = ui.available_width();
    let shown = if dir.is_empty() { "No folder chosen yet" } else { dir.as_str() };
    let path_layout = ui.layout_text(
        shown,
        &TextStyle::new(11.5).mono().wrap((width - 24.0).max(120.0)),
    );
    let box_rect = ui.allocate(vec2(width, path_layout.size.y + 20.0));
    {
        let mut p = ui.painter();
        p.fill(box_rect, Corner::Radius(10.0), Color::rgba(0.02, 0.018, 0.045, 0.48));
        p.stroke(box_rect, Corner::Radius(10.0), 1.0, Color::white(0.10));
        p.text(
            vec2(box_rect.min.x + 12.0, box_rect.min.y + 10.0),
            &path_layout,
            if dir.is_empty() { Color::white(0.40) } else { Color::white(0.86) },
        );
    }
    ui.space(8.0);
    let present = settings::game_exe_present(dir);
    ui.horizontal(|ui| {
        if ui.add(Button::new("Choose folder").icon(Icon::Folder).small()).clicked() {
            if let Some(picked) = rfd::FileDialog::new().pick_folder() {
                *dir = picked.to_string_lossy().into_owned();
            }
        }
        status_inline(
            ui,
            &if present {
                format!("{EXPECTED_EXE} found")
            } else {
                format!("{EXPECTED_EXE} missing")
            },
            if present { Color::from_hsv(145.0, 0.55, 0.95) } else { theme::WARN },
            glow,
            false,
        );
    });
}

fn console_tile(
    ui: &mut Ui,
    rect: Rect,
    title: &str,
    detail: &str,
    icon: Icon,
    selected: bool,
    glow: Option<ImageId>,
) -> bool {
    let hover_id = ui.make_id(("console-hover", title));
    let response = ui.interact(hover_id, rect, Sense::Click);
    let hovered = response.hovered;
    let click = response.clicked;
    let (hover, pulse) = {
        let time = ui.ctx.time as f32;
        (
            ui.ctx.animate_bool(hover_id, hovered, Tuning::SNAP),
            fx::pulse(time, 1.6, 0.0),
        )
    };
    let accent = ui.ctx.theme.accent;
    let title_layout = ui.layout_text(title, &TextStyle::new(11.5).weight(Weight::Semibold));
    let detail_layout = ui.layout_text(detail, &TextStyle::new(10.0));
    {
        let mut p = ui.painter();
        if let Some(g) = glow {
            fx::glow(
                &mut p,
                g,
                vec2(rect.center().x, rect.min.y + 8.0),
                vec2(rect.width() * 1.05, 90.0),
                accent.alpha(if selected { 0.17 + 0.05 * pulse } else { 0.05 * hover }),
            );
        }
    }
    {
        let mut p = ui.painter();
        let base = if selected {
            Color::rgba(1.0, 0.36, 0.67, 0.20)
        } else {
            Color::white(0.045 + 0.05 * hover)
        };
        p.fill(rect, Corner::Radius(14.0), Color::rgba(0.025, 0.02, 0.05, 0.32));
        p.fill(rect, Corner::Radius(14.0), base);
        p.stroke(
            rect,
            Corner::Radius(14.0),
            if selected { 1.5 } else { 1.0 },
            if selected { accent.alpha(0.86) } else { Color::white(0.11 + 0.16 * hover) },
        );
        let icon_c = vec2(rect.min.x + 24.0, rect.center().y);
        p.fill(
            Rect::from_center_size(icon_c, Vec2::splat(26.0)),
            Corner::Radius(8.0),
            if selected { accent.alpha(0.30) } else { Color::white(0.07) },
        );
        p.icon(icon_c, 14.0, icon, if selected { Color::WHITE } else { Color::white(0.62) });
        let text_x = rect.min.x + 44.0;
        let text_h = title_layout.size.y + 4.0 + detail_layout.size.y;
        let y0 = rect.center().y - text_h * 0.5;
        p.text(
            vec2(text_x, y0),
            &title_layout,
            if selected { Color::WHITE } else { Color::white(0.82) },
        );
        p.text(
            vec2(text_x, y0 + title_layout.size.y + 4.0),
            &detail_layout,
            if selected { Color::rgba(1.0, 0.86, 0.94, 0.92) } else { Color::white(0.46) },
        );
        if selected {
            p.fill(
                Rect::from_center_size(vec2(rect.right() - 17.0, rect.center().y), Vec2::splat(8.0)),
                Corner::Radius(4.0),
                accent,
            );
        }
    }
    if let Some(node) = ui.access(hover_id, Role::RadioButton, rect) {
        node.label(title);
        node.selected(selected);
    }
    click
}

fn console_profile_block(ui: &mut Ui, series_s: &mut bool, series_x: &mut bool, ps5_pro: &mut bool, glow: Option<ImageId>) {
    ui.styled_text(
        "CONSOLE PROFILE",
        TextStyle::new(10.0).weight(Weight::Semibold),
        Color::white(0.52),
    );
    ui.styled_text(
        "Series S uses less memory. PS5 Pro uses the Series X with Victoria's higher picture preset.",
        TextStyle::new(10.5),
        Color::white(0.42),
    );
    ui.space(8.0);
    let gap = 10.0;
    let row_w = ui.available_width();
    let tile_w = ((row_w - gap * 2.0) / 3.0).max(120.0);
    let row = ui.allocate(vec2(row_w, 74.0));
    let left = Rect::from_min_size(row.min, vec2(tile_w, 74.0));
    let middle = Rect::from_min_size(vec2(row.min.x + tile_w + gap, row.min.y), vec2(tile_w, 74.0));
    let right = Rect::from_min_size(vec2(row.min.x + (tile_w + gap) * 2.0, row.min.y), vec2(tile_w, 74.0));
    let mut pick = if *series_s {
        0
    } else if *ps5_pro {
        2
    } else {
        1
    };
    if console_tile(ui, left, "SERIES S", "Less memory", Icon::Xbox, pick == 0, glow) {
        pick = 0;
    }
    if console_tile(ui, middle, "SERIES X", "Full fidelity", Icon::Xbox, pick == 1, glow) {
        pick = 1;
    }
    if console_tile(ui, right, "PS5 PRO", "Higher picture preset", Icon::PlayStation, pick == 2, glow) {
        pick = 2;
    }
    *series_s = pick == 0;
    *series_x = pick != 0;
    *ps5_pro = pick == 2;
}

fn glass_slider(ui: &mut Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) {
    let width = ui.available_width();
    let label_layout = ui.layout_text(label, &TextStyle::new(11.0).weight(Weight::Semibold));
    let value_text = format!("{:.2}", *value);
    let value_layout = ui.layout_text(&value_text, &TextStyle::new(10.0).mono());
    let rect = ui.allocate(vec2(width, 44.0));
    let top = rect.min.y;
    {
        let mut p = ui.painter();
        p.text(
            vec2(rect.min.x, top + 7.0 - label_layout.size.y * 0.5),
            &label_layout,
            Color::white(0.86),
        );
        p.text(
            vec2(rect.max.x - value_layout.size.x, top + 7.0 - value_layout.size.y * 0.5),
            &value_layout,
            Color::rgba(1.0, 0.66, 0.82, 0.82),
        );
    }
    let slider_rect = Rect::from_min_size(vec2(rect.min.x, top + 22.0), vec2(width, 20.0));
    ui.in_rect(("glass-slider", label), slider_rect, |ui| {
        ui.add(Slider::new(value, range).width(width).scale(0.52));
    });
}

fn glass_preview(ui: &mut Ui, glow: Option<ImageId>, g: &settings::GlassSettings, height: f32) {
    let width = ui.available_width();
    let rect = ui.allocate(vec2(width, height));
    let time = ui.ctx.time as f32;
    let label_layout = ui.layout_text("LIVE PREVIEW", &TextStyle::new(9.5).weight(Weight::Semibold));
    let cap_layout = ui.layout_text(
        "Reacting to every slider in real time.",
        &TextStyle::new(9.5),
    );
    let demo_layout = ui.layout_text("LIQUID GLASS", &TextStyle::new(10.0).weight(Weight::Semibold));
    let screenbox = rect.shrink(12.0);
    let mut p = ui.painter();
    p.fill(rect, Corner::Radius(18.0), Color::rgba(0.04, 0.032, 0.068, 0.62));
    p.stroke(rect, Corner::Radius(18.0), 1.0, Color::white(0.11));
    let mask = p.add_mask(screenbox, Corner::Radius(12.0), false, Default::default());
    let gtex_opt = glow;
    p.with_mask(mask, |p| {
        p.gradient(
            screenbox,
            0.0,
            Color::rgb(0.065, 0.075, 0.205),
            Color::rgb(0.93, 0.52, 0.36),
            vec2(0.0, 1.0),
        );
        if let Some(gtex) = gtex_opt {
            fx::glow(
                p,
                gtex,
                vec2(
                    screenbox.right() - screenbox.width() * 0.25,
                    screenbox.bottom() - screenbox.height() * 0.20,
                ),
                vec2(screenbox.width() * 0.9, screenbox.height() * 0.8),
                Color::rgba(1.0, 0.70, 0.46, 0.78),
            );
            for i in 0..22u32 {
                let sx = screenbox.left() + screenbox.width() * fx::hash(i + 1, 401);
                let sy = screenbox.top() + screenbox.height() * 0.46 * fx::hash(i + 2, 403);
                let tw = 0.5 + 0.5 * (time * (0.8 + fx::hash(i, 405)) + i as f32).sin();
                let r = 0.8 + 1.1 * fx::hash(i, 407);
                let star = Color::white((0.18 + 0.55 * fx::hash(i, 409)) * tw);
                fx::glow(p, gtex, vec2(sx, sy), Vec2::splat(r * 7.0), star.alpha(0.16 * tw));
                p.fill(
                    Rect::from_center_size(vec2(sx, sy), Vec2::splat(r * 1.6)),
                    Corner::Radius(r),
                    star,
                );
            }
            let sheen = screenbox.left()
                + screenbox.width() * (0.25 + 0.5 * (0.5 + 0.5 * (time * 0.22).sin()));
            fx::glow(
                p,
                gtex,
                vec2(sheen, screenbox.top() + screenbox.height() * 0.32),
                vec2(screenbox.width() * 0.75, screenbox.height() * 0.55),
                Color::rgba(0.62, 0.42, 1.0, 0.14),
            );
            fx::glow(
                p,
                gtex,
                vec2(screenbox.right() - 40.0, screenbox.top() + 34.0),
                vec2(120.0, 70.0),
                Color::rgba(1.0, 0.42, 0.68, 0.12),
            );
        }
        let base_y = screenbox.top() + screenbox.height() * 0.62;
        p.fill(
            Rect::from_min_size(
                vec2(screenbox.left(), base_y),
                vec2(screenbox.width(), screenbox.bottom() - base_y),
            ),
            0.0,
            Color::rgba(0.022, 0.024, 0.050, 0.90),
        );
        for i in 0..8u32 {
            let tw = screenbox.width() * (0.065 + 0.055 * fx::hash(i + 11, 411));
            let th = screenbox.height() * (0.10 + 0.25 * fx::hash(i + 13, 413));
            let tx = screenbox.left()
                + screenbox.width() * (i as f32 * 0.125 + fx::hash(i + 17, 415) * 0.025);
            p.fill(
                Rect::from_min_size(vec2(tx, base_y - th), vec2(tw, th)),
                0.0,
                Color::rgba(0.052, 0.056, 0.105, 0.96),
            );
            p.fill(
                Rect::from_min_size(vec2(tx + tw * 0.34, base_y - th * 0.74), vec2(tw * 0.24, 2.2)),
                0.0,
                Color::rgba(1.0, 0.78, 0.48, 0.82),
            );
        }
        p.fill(
            Rect::from_min_size(
                vec2(screenbox.left(), screenbox.bottom() - screenbox.height() * 0.16),
                vec2(screenbox.width(), 2.5),
            ),
            0.0,
            Color::rgba(0.62, 0.46, 0.44, 0.42),
        );
        // The preview pane's own glass: tint, frost haze and edge refraction all move with the sliders.
        let tint_a = (0.08 + g.tint * 0.46).clamp(0.0, 0.65);
        p.fill(screenbox, 0.0, Color::rgba(0.030, 0.030, 0.064, tint_a));
        p.fill(screenbox, 0.0, Color::rgba(0.86, 0.84, 0.95, 0.015 + 0.16 * g.frost));
        let refr = g.refraction.clamp(0.0, 1.0);
        if refr > 0.01 {
            let bw = screenbox.width() * (0.035 + 0.09 * refr);
            p.gradient(
                Rect::from_min_size(screenbox.min, vec2(bw, screenbox.height())),
                0.0,
                Color::rgba(0.75, 0.85, 1.0, 0.08 + 0.20 * refr),
                Color::rgba(0.75, 0.85, 1.0, 0.0),
                vec2(1.0, 0.0),
            );
            p.gradient(
                Rect::from_min_size(vec2(screenbox.right() - bw, screenbox.top()), vec2(bw, screenbox.height())),
                0.0,
                Color::rgba(1.0, 0.70, 0.65, 0.0),
                Color::rgba(1.0, 0.70, 0.65, 0.07 + 0.16 * refr),
                vec2(1.0, 0.0),
            );
        }
        if let Some(gtex) = glow {
            // Drifting sheen across the pane; the highlight tracks where the light is set.
            let sweep_x = screenbox.left()
                + screenbox.width() * (0.20 + 0.60 * (0.5 + 0.5 * (time * 0.55).sin()));
            fx::glow(
                p,
                gtex,
                vec2(sweep_x, screenbox.top() + screenbox.height() * 0.42),
                vec2(screenbox.width() * 0.30, screenbox.height() * 1.05),
                Color::rgba(1.0, 0.88, 0.96, 0.035 + 0.075 * g.highlight),
            );
            let light_x = screenbox.left() + screenbox.width() * (0.10 + 0.80 * g.light.0);
            let light_y = screenbox.top() + screenbox.height() * (0.10 + 0.80 * g.light.1);
            let cx = screenbox.center().x;
            let cy = screenbox.center().y;
            let spread = 0.30 + 0.70 * g.specular.0.clamp(0.0, 1.0);
            let sx = cx + (light_x - cx) * spread;
            let sy = cy + (light_y - cy) * spread;
            fx::glow(
                p,
                gtex,
                vec2(sx, sy),
                vec2(screenbox.width() * 0.40, screenbox.height() * 0.30),
                Color::rgba(1.0, 0.95, 1.0, (0.06 + 0.24 * g.specular.1).clamp(0.0, 0.48)),
            );
            fx::glow(
                p,
                gtex,
                vec2(sx + 10.0, sy - 6.0),
                vec2(46.0, 34.0),
                Color::rgba(1.0, 1.0, 1.0, (0.10 + 0.55 * g.specular.1).clamp(0.0, 0.80)),
            );
        }
        let chip = Rect::from_center_size(screenbox.center(), vec2(190.0, 42.0));
        p.fill(chip, Corner::Capsule, Color::rgba(0.035, 0.030, 0.068, 0.38 + 0.24 * g.tint));
        p.fill(chip, Corner::Capsule, Color::white(0.025 + 0.07 * g.frost));
        p.stroke(
            chip,
            Corner::Capsule,
            1.0 + 1.4 * g.rim,
            Color::rgba(1.0, 0.50, 0.74, (0.20 + 0.64 * g.highlight).clamp(0.0, 0.92)),
        );
        if g.fringe > 0.01 {
            p.stroke(
                chip.shrink(2.0),
                Corner::Capsule,
                1.0,
                Color::rgba(0.52, 0.78, 1.0, (0.12 + 1.0 * g.fringe).min(0.75)),
            );
        }
        p.text_centered(chip, &demo_layout, Color::white(0.86), 1.0);
    });
    p.stroke(
        screenbox,
        Corner::Radius(12.0),
        1.0 + 1.6 * g.rim,
        Color::rgba(1.0, 0.60, 0.80, (0.14 + 0.52 * g.highlight).clamp(0.0, 0.88)),
    );
    if g.fringe > 0.01 {
        p.stroke(
            screenbox.shrink(1.8),
            Corner::Radius(11.0),
            1.0,
            Color::rgba(0.55, 0.80, 1.0, (0.10 + 0.9 * g.fringe).min(0.70)),
        );
    }
    let pill = Rect::from_min_size(vec2(rect.min.x + 18.0, rect.min.y + 16.0), vec2(label_layout.size.x + 22.0, 21.0));
    p.fill(pill, Corner::Capsule, Color::rgba(0.025, 0.020, 0.050, 0.74));
    p.fill(
        Rect::from_center_size(
            vec2(pill.left() + 10.0, pill.center().y),
            Vec2::splat(5.0),
        ),
        Corner::Radius(2.5),
        Color::rgba(1.0, 0.42, 0.72, 0.70 + 0.30 * fx::pulse(time, 1.9, 0.0)),
    );
    p.text(
        vec2(pill.left() + 18.0, pill.center().y - label_layout.size.y * 0.5),
        &label_layout,
        Color::white(0.88),
    );
    let cap_pill = Rect::from_min_size(
        vec2(rect.min.x + 18.0, rect.bottom() - 32.0),
        vec2(rect.width() - 36.0, 21.0),
    );
    p.fill(cap_pill, Corner::Radius(8.0), Color::rgba(0.020, 0.016, 0.040, 0.66));
    p.text(
        vec2(cap_pill.min.x + 8.0, cap_pill.center().y - cap_layout.size.y * 0.5),
        &cap_layout,
        Color::white(0.62),
    );
}

/// The hero's Save button, drawn as tinted glass like the Save button at the foot of the settings
/// pages. On the hero's glass panel a plain prominent button would draw as a flat fill instead.
fn save_button(ui: &mut Ui) -> bool {
    let surface = ui.surface;
    ui.surface = Surface::Content { dark: ui.ctx.theme.dark };
    let clicked = ui
        .add(Button::new("Save settings").icon(Icon::Check).prominent().width(174.0))
        .clicked();
    ui.surface = surface;
    clicked
}

/// Settings: every preference the launcher keeps, grouped into cards with a sticky save bar.
/// The sticky summary hero shared by Launcher settings and Game settings: the title and copy on
/// the left above the current-settings chips, the Save button and the live note on the right.
/// Returns true when Save was pressed.
#[allow(clippy::too_many_arguments)]
fn settings_hero(
    ui: &mut Ui,
    material: Material,
    title: &str,
    copy: &str,
    s: &LauncherSettings,
    note: Option<&str>,
    glow: Option<ImageId>,
    time: f32,
) -> bool {
    let mut save = false;
    ui.glass_panel(material, |ui| {
        let pulse = fx::pulse(time, 0.9, 0.0);
        {
            let hero = ui.used();
            let mut p = ui.painter();
            if let Some(g) = glow {
                fx::glow(
                    &mut p,
                    g,
                    vec2(hero.right() - 80.0, hero.min.y + 58.0),
                    vec2(420.0, 170.0),
                    Color::rgba(1.0, 0.32, 0.64, 0.10 + 0.045 * pulse),
                );
                fx::glow(
                    &mut p,
                    g,
                    vec2(hero.min.x + 120.0, hero.min.y + 92.0),
                    vec2(330.0, 130.0),
                    Color::rgba(0.60, 0.40, 1.0, 0.065),
                );
            }
        }
        // The hero row is laid out by hand inside fixed rects: the left block holds the title,
        // copy and summary chips, the right block holds the sticky Save button and live status.
        let hero_w = ui.available_width();
        let row = ui.allocate(vec2(hero_w, 108.0));
        let left_w = ((hero_w - 24.0) * 0.64).max(300.0);
        let right_w = (hero_w - 24.0 - left_w).max(190.0);
        let left_rect = Rect::from_min_size(row.min, vec2(left_w, 108.0));
        let right_rect = Rect::from_min_size(vec2(row.min.x + left_w + 24.0, row.min.y), vec2(right_w, 108.0));
        ui.in_rect("settings-hero-left", left_rect, |ui| {
            ui.heading(title);
            ui.secondary(copy);
            ui.space(4.0);
            if left_w > 520.0 {
                settings_summary_chips(ui, s, glow, time);
            } else {
                let text = format!(
                    "{}  ·  Pipelines {}  ·  Intro {}  ·  Menyoo F4",
                    profile_name(s),
                    if s.precompile { "On" } else { "Off" },
                    if s.skip_intro { "Skipped" } else { "Plays" },
                );
                ui.styled_text(&text, TextStyle::new(10.5).weight(Weight::Semibold), Color::white(0.66));
            }
        });
        ui.in_rect("settings-hero-right", right_rect, |ui| {
            ui.horizontal_right(|ui| {
                if save_button(ui) {
                    save = true;
                }
            });
            ui.space(6.0);
            ui.horizontal_right(|ui| {
                let (line, tone) = match note {
                    Some(n) => (n.to_string(), Color::from_hsv(145.0, 0.50, 0.95)),
                    None => ("Changes preview live".to_string(), Color::rgba(1.0, 0.62, 0.78, 0.92)),
                };
                status_pill(ui, &line, tone, glow, time);
            });
        });
    });
    save
}

pub fn settings(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    let material = ctx.theme.thick;
    let glow = app.glow();
    let note = app.note().map(str::to_string);
    let bottom_note = note.clone();
    let default_data = settings::victoria_data_root();
    let default_cache = commands::cache_dir(&app.settings, &app.repo);
    region(ctx, "settings", body, |ui| {
        let time = ui.ctx.time as f32;

        if settings_hero(
            ui,
            material,
            "Launcher settings",
            "Tune the launcher: the game folder, folders and the glass look. Game options live under Game settings.",
            &app.settings,
            note.as_deref(),
            glow,
            time,
        ) {
            app.save();
        }

        ui.space(GAP);
        ScrollArea::new()
            .id("settings-scroll")
            .show(ui, |ui| {
                let mut save_bottom = false;
                {
                    let s = &mut app.settings;
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Folder,
                            "GAME FOLDER",
                            "Where the game lives. PLAY starts the game from this folder.",
                            Color::rgb(1.0, 0.38, 0.68),
                            glow,
                            None,
                        );
                        let field_w = ui.available_width().min(660.0);
                        let row = ui.allocate(vec2(field_w, 118.0));
                        let rect = Rect::from_min_size(row.min, vec2(field_w, 118.0));
                        ui.in_rect("game-folder", rect, |ui| game_folder_block(ui, &mut s.game_dir, glow));
                    });

                    ui.space(GAP);
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Folder,
                            "FOLDERS & ADVANCED",
                            "Override Victoria's folders and pass VICKI_* variables. Blank folders use the defaults below.",
                            Color::rgb(0.64, 0.76, 1.0),
                            glow,
                            None,
                        );
                        let field_w = ui.available_width().min(660.0);
                        ui.styled_text("DATA FOLDER", TextStyle::new(10.5).weight(Weight::Semibold), Color::white(0.72));
                        ui.add(
                            TextEdit::new(&mut s.data_dir)
                                .hint("Default: %LOCALAPPDATA%\\Victoria\\data")
                                .width(field_w),
                        );
                        ui.caption(&format!(
                            "Saves live in <data>\\7952987A\\saves. Default: {}",
                            default_data.display()
                        ));
                        ui.space(8.0);
                        ui.styled_text("MODS FOLDER", TextStyle::new(10.5).weight(Weight::Semibold), Color::white(0.72));
                        ui.add(
                            TextEdit::new(&mut s.mods_dir)
                                .hint("Default: the mods folder beside victoria.exe")
                                .width(field_w),
                        );
                        ui.caption("Used for Lua mods (folders with mod.json). Native DLL/ASI mods load from the mods folder beside victoria.exe and %LOCALAPPDATA%\\Victoria\\mods.");
                        ui.space(8.0);
                        ui.styled_text("ADVANCED VICKI_* VARIABLES", TextStyle::new(10.5).weight(Weight::Semibold), Color::white(0.72));
                        ui.add(
                            TextEdit::new(&mut s.advanced)
                                .hint("VICKI_CACHE_DIR=D:\\Victoria\\cache")
                                .rows(3)
                                .width(field_w),
                        );
                        ui.caption("One NAME=value per line or separated by ;. Names must start with VICKI_. These are passed last and win over the launcher's own values. Inherited VICKI_* variables from the shell are not passed.");
                        let wrong = commands::parse_advanced(&s.advanced).1;
                        if !wrong.is_empty() {
                            ui.styled_text(
                                &format!("Ignored entries: {}", wrong.join("; ")),
                                TextStyle::new(10.5).wrap(ui.available_width()),
                                theme::WARN,
                            );
                        }
                        ui.caption(&format!("Cache folder: {}. Set VICKI_CACHE_DIR above to move it.", default_cache.display()));
                    });

                    ui.space(GAP);
                    // The glass, live: the material is rebuilt from this every frame, and the preview
                    // pane next to the sliders reflects frost, tint, light and rim settings as you drag.
                    ui.glass_panel(material, |ui| {
                        let reset = section_header(
                            ui,
                            Icon::Palette,
                            "LIQUID GLASS",
                            "Every slider rebuilds the glass live. Choose Save to keep it.",
                            Color::rgb(1.0, 0.72, 0.46),
                            glow,
                            Some("Reset glass"),
                        );
                        let mut glass = s.glass.clone();
                        if reset {
                            glass = settings::GlassSettings::default();
                        }
                        let width = ui.available_width();
                        let gap = 18.0;
                        let preview_w = (width * 0.34).clamp(260.0, 420.0);
                        let sliders_w = (width - preview_w - gap).max(320.0);
                        let col_gap = 14.0;
                        let col_w = ((sliders_w - col_gap) * 0.5).max(140.0);
                        let row = ui.allocate(vec2(width, 320.0));
                        let preview_rect = Rect::from_min_size(
                            vec2(row.min.x + sliders_w + gap, row.min.y),
                            vec2(preview_w, 320.0),
                        );
                        let left_rect = Rect::from_min_size(row.min, vec2(col_w, 320.0));
                        let right_rect = Rect::from_min_size(
                            vec2(row.min.x + col_w + col_gap, row.min.y),
                            vec2(col_w, 320.0),
                        );
                        ui.in_rect("glass-sliders-left", left_rect, |ui| {
                            glass_slider(ui, "Frost", &mut glass.frost, 0.0..=1.0);
                            glass_slider(ui, "Refraction", &mut glass.refraction, 0.0..=1.0);
                            glass_slider(ui, "Highlight", &mut glass.highlight, 0.0..=1.0);
                            glass_slider(ui, "Tint", &mut glass.tint, 0.0..=0.8);
                            glass_slider(ui, "Rim bevel", &mut glass.rim, 0.0..=1.0);
                            glass_slider(ui, "Colour fringe", &mut glass.fringe, 0.0..=0.6);
                        });
                        ui.in_rect("glass-sliders-right", right_rect, |ui| {
                            glass_slider(ui, "Light position - across", &mut glass.light.0, 0.0..=1.0);
                            glass_slider(ui, "Light position - down", &mut glass.light.1, 0.0..=1.0);
                            glass_slider(ui, "Specular - position", &mut glass.specular.0, 0.0..=1.0);
                            glass_slider(ui, "Specular - brightness", &mut glass.specular.1, 0.0..=1.0);
                            ui.space(8.0);
                            ui.caption("Frost blurs the backdrop, refraction bends it at the rim, and specular places the moving light glint.");
                        });
                        ui.in_rect("glass-preview", preview_rect, |ui| {
                            glass_preview(ui, glow, &glass, 320.0);
                        });
                        s.glass = glass;
                    });

                }
                ui.space(GAP);
                let mut open_about = false;
                ui.horizontal(|ui| {
                    if ui.add(Button::new("Save settings").icon(Icon::Check).prominent().width(174.0)).clicked() {
                        save_bottom = true;
                    }
                    if ui.add(Button::new("About Victoria").icon(Icon::Info)).clicked() {
                        open_about = true;
                    }
                    if let Some(n) = &bottom_note {
                        ui.caption(n);
                    } else {
                        ui.caption("Changes preview live. Save writes the launcher settings.");
                    }
                });
                if open_about {
                    app.page = Page::About;
                }
                if save_bottom {
                    app.save();
                }
            });
    });
}

/// Game settings: the options that change how the game starts and what it shows. The console
/// profile, the engine and the startup options (pipeline prewarm and intro skip) live here; the
/// launcher's own folders and glass live on Launcher settings.
pub fn game_settings(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    let material = ctx.theme.thick;
    let glow = app.glow();
    let note = app.note().map(str::to_string);
    region(ctx, "game-settings", body, |ui| {
        let time = ui.ctx.time as f32;

        if settings_hero(
            ui,
            material,
            "Game settings",
            "Choose how Victoria starts the game and which console profile it loads. The game's own menus stay in the game: F1 settings and F4 Menyoo DX12.",
            &app.settings,
            note.as_deref(),
            glow,
            time,
        ) {
            app.save();
        }

        ui.space(GAP);
        ScrollArea::new()
            .id("game-settings-scroll")
            .show(ui, |ui| {
                let native_there = commands::native_there(&app.settings, &app.repo);
                let native_chosen = app.settings.engine == commands::NATIVE;
                let mut ask_native = false;
                {
                    let s = &mut app.settings;
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Window,
                            "CONSOLE PROFILE & ENGINE",
                            "Which console Victoria mimics and which engine runs the game.",
                            Color::rgb(1.0, 0.38, 0.68),
                            glow,
                            None,
                        );
                        let width = ui.available_width().min(660.0);
                        let row = ui.allocate(vec2(width, 124.0));
                        let rect = Rect::from_min_size(row.min, vec2(width, 124.0));
                        ui.in_rect("console-profile", rect, |ui| console_profile_block(ui, &mut s.series_s, &mut s.series_x, &mut s.ps5_pro, glow));
                        if native_there || native_chosen {
                            ui.space(10.0);
                            ask_native |= engine_row(ui, &mut s.engine, native_there);
                        }
                    });

                    ui.space(GAP);
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Flash,
                            "STARTUP & PIPELINES",
                            "How the launcher prepares Victoria before the story starts. Menyoo DX12 is the F4 menu.",
                            Color::rgb(1.0, 0.68, 0.48),
                            glow,
                            None,
                        );
                        let width = ui.available_width();
                        let gap = 28.0;
                        if width >= 620.0 {
                            let col_w = (width - gap) * 0.5;
                            let row = ui.allocate(vec2(width, 162.0));
                            let left_rect = Rect::from_min_size(row.min, vec2(col_w, 162.0));
                            let right_rect = Rect::from_min_size(vec2(row.min.x + col_w + gap, row.min.y), vec2(col_w, 162.0));
                            let precompile = &mut s.precompile;
                            let skip_intro = &mut s.skip_intro;
                            ui.in_rect("startup-left", left_rect, |ui| {
                                ui.checkbox(precompile, "Warm pipelines before play");
                                ui.caption("Runs Victoria's first-start (shaders and pipelines) in a hidden job with progress before the story starts. When off, Victoria runs its first-start at launch in the console window.");
                                ui.space(8.0);
                                ui.caption("F4 opens the Victoria Menyoo DX12 menu. The built-in F4 trainer is off by default.");
                            });
                            ui.in_rect("startup-right", right_rect, |ui| {
                                ui.checkbox(skip_intro, "Skip the intro video");
                                ui.caption("Starts straight into the story and skips the game's opening sequence.");
                                ui.space(12.0);
                                status_pill(
                                    ui,
                                    if *precompile { "PIPELINES PREWARMED" } else { "FIRST-START AT LAUNCH" },
                                    if *precompile { Color::from_hsv(145.0, 0.50, 0.95) } else { Color::white(0.55) },
                                    glow,
                                    time,
                                );
                                ui.space(6.0);
                                status_pill(
                                    ui,
                                    if *skip_intro { "INTRO VIDEO SKIPPED" } else { "INTRO VIDEO PLAYS" },
                                    Color::rgb(0.64, 0.76, 1.0),
                                    glow,
                                    time,
                                );
                            });
                        } else {
                            ui.checkbox(&mut s.precompile, "Warm pipelines before play");
                            ui.caption("Runs Victoria's first-start (shaders and pipelines) in a hidden job with progress before the story starts. When off, Victoria runs its first-start at launch in the console window.");
                            ui.checkbox(&mut s.skip_intro, "Skip the intro video");
                            ui.caption("Starts straight into the story and skips the game's opening sequence.");
                            ui.caption("F4 opens the Victoria Menyoo DX12 menu. The built-in F4 trainer is off by default.");
                        }
                    });

                }
                if ask_native {
                    app.pending = Some(native_pending(&app.settings, &app.repo));
                    app.asking = true;
                }
            });
    });
}

pub fn controls(_app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // `Panel::show` needs the context to itself, so this page is placed straight from `body`: a
    // region round the page would hold a borrow of `ctx` that the panels below cannot share.
    let layer = ctx.layer(Id::new("controls-layer"), Order::Content);
    let scroll = ctx.scroll_area(Id::new("controls-scroll"), body, layer);
    let mut ui = Ui::new(ctx, layer, Id::new("controls"), body);
    ui.cursor.y -= scroll.y;

    ui.heading("Controls");
    ui.secondary("Victoria's in-game options are in its F1 menu. These are the controller defaults shown for reference.");
    ui.space(GAP);
    // Two columns of blocks: on foot, and behind the wheel. The page had a short list and then
    // empty space, so each binding now says what it does rather than only naming a button.
    // The binding sits on its own line above the description. Side by side, the name and the
    // button were painted into the same spot and overlapped ("Walk" over "stick").
    let binding_row = |ui: &mut Ui, action: &str, button: &str, detail: &str| {
        ui.styled_text(action, TextStyle::new(11.5).weight(Weight::Semibold), Color::white(0.86));
        ui.styled_text(button, TextStyle::new(10.5).mono(), Color::white(0.52));
        ui.styled_text(detail, TextStyle::new(10.5), Color::white(0.42));
        ui.space(8.0);
    };
    // Panels take their rect up front, so these are laid out inside explicit boxes rather than
    // sized from the previous frame. Heights are honest: nothing here may overflow.
    let column = (body.width() - GAP) * 0.5;
    let here = ui.next_pos();
    let left = Rect::from_min_size(here, vec2(column, 344.0));
    let right = Rect::from_min_size(vec2(here.x + column + GAP, here.y), vec2(column, 396.0));
    Panel::new("controls on foot", left).padding(18.0).show(ctx, |ui| {
        ui.caption("ON FOOT");
        ui.space(6.0);
        binding_row(ui, "Walk", "Left stick", "Move at walking pace. Hold the stick in a direction to keep going.");
        binding_row(ui, "Aim", "Left trigger", "Raise a weapon and tighten the reticle.");
        binding_row(ui, "Fire", "RT", "Shoot whatever is in the reticle.");
    });
    Panel::new("controls driving", right).padding(18.0).show(ctx, |ui| {
        ui.caption("BEHIND THE WHEEL");
        ui.space(6.0);
        binding_row(ui, "Drive", "RT / LT", "Accelerate and brake.");
        ui.space(GAP);
        ui.caption("MENUS");
        ui.space(6.0);
        binding_row(ui, "Phone", "Up on the d-pad", "Opens the in-game phone: contacts, missions and the camera.");
        binding_row(ui, "Map", "Hold Back", "Hold to read the map, release to go back to play.");
    });
}

/// A compact status pill for dense mod rows (no glow, so long lists stay calm).
fn badge(ui: &mut Ui, text: &str, tone: Color) {
    let style = TextStyle::new(9.0).weight(Weight::Semibold);
    let layout = ui.layout_text(text, &style);
    let rect = ui.allocate(vec2(layout.size.x + 16.0, 18.0));
    let mut p = ui.painter();
    p.fill(rect, Corner::Capsule, tone.alpha(0.13));
    p.stroke(rect, Corner::Capsule, 1.0, tone.alpha(0.36));
    p.text(
        vec2(rect.min.x + 8.0, rect.center().y - layout.size.y * 0.5),
        &layout,
        tone.lerp(Color::WHITE, 0.55),
    );
}

fn clip_text(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        text.to_string()
    } else {
        let mut out: String = text.chars().take(max.saturating_sub(1)).collect();
        out.push_str("...");
        out
    }
}

fn ok_green() -> Color {
    Color::from_hsv(145.0, 0.52, 0.95)
}

fn off_gray() -> Color {
    Color::white(0.42)
}

fn native_row(ui: &mut Ui, item: &mods::NativeMod, folder_label: &str, locked: bool, app: &mut Launcher) {
    let mut on = item.enabled;
    ui.space(4.0);
    ui.horizontal(|ui| {
        let toggle = ui.add_enabled(!locked && !item.conflict, |ui| {
            ui.add(Toggle::new(&mut on).scale(0.80))
        });
        if toggle.changed() {
            match mods::set_native_enabled(item, on) {
                Ok(_) => app.flash(format!("{} {}", item.name, if on { "enabled" } else { "disabled" })),
                Err(why) => app.flash(why),
            }
        }
        ui.styled_text(
            &clip_text(&item.name, 40),
            TextStyle::new(12.0).weight(Weight::Semibold),
            if item.enabled { Color::white(0.92) } else { Color::white(0.54) },
        );
        badge(ui, item.kind.label(), Color::rgb(0.70, 0.56, 1.0));
        badge(
            ui,
            if item.enabled { "ENABLED" } else { "DISABLED" },
            if item.enabled { ok_green() } else { off_gray() },
        );
        if item.via_vice_hook {
            badge(ui, "VIA VICEHOOK", Color::rgb(0.62, 0.78, 1.0));
        }
        if item.conflict {
            badge(ui, "CONFLICT", theme::WARN);
        }
        if item.shadowed {
            badge(ui, "SHADOWED", theme::WARN);
        }
    });
    let meta = format!(
        "{}  -  {}  -  {}",
        saves::size_text(item.size),
        folder_label,
        item.path.display()
    );
    ui.styled_text(
        &meta,
        TextStyle::new(10.2).wrap(ui.available_width()),
        Color::white(0.42),
    );
    ui.space(6.0);
}

fn vise_row(
    ui: &mut Ui,
    repo: &std::path::Path,
    kind: mods::ViseItemKind,
    item: &mods::ViseItem,
    locked: bool,
    app: &mut Launcher,
) {
    let mut on = item.enabled;
    ui.space(4.0);
    ui.horizontal(|ui| {
        let toggle = ui.add_enabled(!locked && !item.conflict, |ui| {
            ui.add(Toggle::new(&mut on).scale(0.80))
        });
        if toggle.changed() {
            match mods::set_vise_item_enabled(repo, kind, &item.name, on) {
                Ok(()) => app.flash(format!("{} {}", item.name, if on { "enabled" } else { "disabled" })),
                Err(why) => app.flash(why),
            }
        }
        ui.styled_text(
            &clip_text(&item.name, 44),
            TextStyle::new(12.0).weight(Weight::Semibold),
            if item.enabled { Color::white(0.92) } else { Color::white(0.54) },
        );
        badge(
            ui,
            if item.enabled { "ENABLED" } else { "DISABLED" },
            if item.enabled { ok_green() } else { off_gray() },
        );
        if item.conflict {
            badge(ui, "CONFLICT", theme::WARN);
        }
    });
    ui.styled_text(
        &format!("{}  -  VISE {}", saves::size_text(item.size), kind.label().to_lowercase()),
        TextStyle::new(10.2),
        Color::white(0.42),
    );
    ui.space(6.0);
}

fn lua_row(ui: &mut Ui, row: &mods::ModRow, locked: bool, app: &mut Launcher) {
    let mut on = row.enabled;
    ui.space(4.0);
    ui.horizontal(|ui| {
        let toggle = ui.add_enabled(!locked, |ui| ui.add(Toggle::new(&mut on).scale(0.80)));
        if toggle.changed() {
            match mods::set_enabled(&row.path, on) {
                Ok(()) => app.flash(format!("{} {}", row.name, if on { "enabled" } else { "disabled" })),
                Err(why) => app.flash(why),
            }
        }
        ui.styled_text(
            &clip_text(&row.name, 42),
            TextStyle::new(12.0).weight(Weight::Semibold),
            if row.enabled { Color::white(0.92) } else { Color::white(0.54) },
        );
        badge(
            ui,
            if row.enabled { "ENABLED" } else { "DISABLED" },
            if row.enabled { ok_green() } else { off_gray() },
        );
        if row.swaps > 0 {
            badge(ui, &format!("{} ARCHETYPE SWAPS", row.swaps), Color::rgb(0.70, 0.56, 1.0));
        }
    });
    ui.styled_text(
        &format!("{}  -  {}", row.folder, row.path.display()),
        TextStyle::new(10.2).wrap(ui.available_width()),
        Color::white(0.42),
    );
    ui.space(6.0);
}

pub fn mods(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // Read before the region borrows ctx; see the note in `settings`.
    let material = ctx.theme.thick;
    let glow = app.glow();
    let locked = app.game_up() || app.is_running();
    let note = app.note().map(str::to_string);
    let repo = app.repo.clone();
    let dir = settings::mods_dir_of(&app.settings, &app.repo);
    let custom = if app.settings.mods_dir.trim().is_empty() { None } else { Some(dir.clone()) };
    let native = mods::scan_native(&repo, custom.as_deref());
    let vise = mods::scan_vise(&repo);
    let vise_ready = matches!(mods::vise_install_dirs(&repo), Ok(Some(_)));
    let (lua_rows, lua_errors) = mods::list(&dir);

    let native_on = native.mods.iter().filter(|m| m.enabled).count();
    let lua_on = lua_rows.iter().filter(|r| r.enabled).count();
    let mut alerts: Vec<String> = Vec::new();
    for m in &native.mods {
        if m.conflict {
            alerts.push(format!("{}: duplicate copies in {}", m.name, m.folder.display()));
        }
        if m.shadowed {
            alerts.push(format!("{}: shadowed by an earlier folder ({})", m.name, m.folder.display()));
        }
    }
    if let Some(v) = &vise {
        for item in v.plugins.iter().chain(v.scripts.iter()) {
            if item.conflict {
                alerts.push(format!("VISE {}: duplicate copies", item.name));
            }
        }
        alerts.extend(v.warnings.iter().cloned());
    }
    alerts.extend(native.warnings.iter().cloned());
    alerts.extend(lua_errors.iter().cloned());
    alerts.sort();
    alerts.dedup();

    region(ctx, "mods", body, |ui| {
        ScrollArea::new().id("mods-scroll").show(ui, |ui| {
            let time = ui.ctx.time as f32;
            ui.glass_panel(material, |ui| {
                ui.heading("Mods");
                ui.secondary(
                    "Native DLL and ASI mods (including Menyoo DX12), VISE plugins and scripts, \
                     and Lua mods. Changes take effect the next time you launch.",
                );
                ui.space(6.0);
                let vise_chip = match &vise {
                    Some(v) => format!("VISE {}", if v.enabled() { "ON" } else { "OFF" }),
                    None => "VISE NOT INSTALLED".to_string(),
                };
                ui.horizontal_with_gap(8.0, |ui| {
                    summary_chip(
                        ui,
                        &format!("NATIVE {native_on}/{}", native.mods.len()),
                        glow,
                        Color::from_hsv(330.0, 0.55, 0.98),
                        time,
                    );
                    summary_chip(ui, &vise_chip, glow, Color::rgb(0.62, 0.78, 1.0), time);
                    summary_chip(
                        ui,
                        &format!("LUA {lua_on}/{}", lua_rows.len()),
                        glow,
                        ok_green(),
                        time,
                    );
                    if !alerts.is_empty() {
                        summary_chip(ui, &format!("{} TO REVIEW", alerts.len()), glow, theme::WARN, time);
                    }
                });
                if locked {
                    ui.space(6.0);
                    status_pill(ui, "GAME RUNNING - MOD CHANGES LOCKED", theme::WARN, glow, time);
                }
                if let Some(note) = &note {
                    ui.space(4.0);
                    ui.caption(note);
                }
            });

            ui.space(12.0);
            let tabs = ["Overview", "Native", "VISE", "Lua"];
            let mut tab = app.mods_tab.min(tabs.len() - 1);
            ui.add(
                Segmented::new(&mut tab, &tabs)
                    .width(ui.available_width().min(580.0))
                    .scale(0.92),
            );
            app.mods_tab = tab;
            ui.space(12.0);

            match tab {
                0 => {
                    if !alerts.is_empty() {
                        ui.glass_panel(material, |ui| {
                            section_header(
                                ui,
                                Icon::Warning,
                                "NEEDS ATTENTION",
                                "Duplicate and shadowed files, or folder notes from this scan. Resolve these before launching.",
                                theme::WARN,
                                glow,
                                None,
                            );
                            for alert in &alerts {
                                ui.styled_text(
                                    &format!("- {alert}"),
                                    TextStyle::new(11.0).wrap(ui.available_width()),
                                    Color::white(0.62),
                                );
                            }
                        });
                        ui.space(GAP);
                    }

                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Folder,
                            "FOLDERS & LOADERS",
                            "Native mods load in this folder order. VISE and Lua mods live where their loaders expect them.",
                            Color::rgb(1.0, 0.38, 0.68),
                            glow,
                            None,
                        );
                        for folder in &native.folders {
                            let count = native.mods.iter().filter(|m| m.folder == folder.path).count();
                            ui.horizontal(|ui| {
                                ui.styled_text(
                                    folder.label,
                                    TextStyle::new(11.5).weight(Weight::Semibold),
                                    Color::white(0.82),
                                );
                                badge(
                                    ui,
                                    &format!("{count} FILE{}", if count == 1 { "" } else { "S" }),
                                    Color::rgb(0.70, 0.56, 1.0),
                                );
                                if ui.add(Button::new("Open").small()).clicked() {
                                    app.open_folder(folder.path.clone());
                                }
                            });
                            ui.styled_text(
                                &folder.path.display().to_string(),
                                TextStyle::new(10.2).mono().wrap(ui.available_width()),
                                Color::white(0.40),
                            );
                            ui.space(6.0);
                        }
                        ui.separator();
                        ui.space(6.0);
                        match &vise {
                            Some(v) => {
                                ui.horizontal(|ui| {
                                    ui.styled_text(
                                        "VISE",
                                        TextStyle::new(11.5).weight(Weight::Semibold),
                                        Color::white(0.82),
                                    );
                                    badge(
                                        ui,
                                        v.proxy_label(),
                                        if v.enabled() { ok_green() } else { theme::WARN },
                                    );
                                    badge(
                                        ui,
                                        &format!("{} PLUGINS", v.plugins.len()),
                                        Color::rgb(0.62, 0.78, 1.0),
                                    );
                                    badge(
                                        ui,
                                        &format!("{} SCRIPTS", v.scripts.len()),
                                        Color::rgb(0.62, 0.78, 1.0),
                                    );
                                });
                                if let Some(cfg) = &v.config {
                                    ui.horizontal(|ui| {
                                        if ui.add(Button::new("Open plugins").small()).clicked() {
                                            app.open_folder(cfg.plugins_dir.clone());
                                        }
                                        if ui.add(Button::new("Open scripts").small()).clicked() {
                                            app.open_folder(cfg.scripts_dir.clone());
                                        }
                                    });
                                } else if ui.add(Button::new("Open VISE folder").small()).clicked() {
                                    app.open_folder(v.dir.clone());
                                }
                            }
                            None => {
                                ui.horizontal(|ui| {
                                    ui.styled_text(
                                        "VISE",
                                        TextStyle::new(11.5).weight(Weight::Semibold),
                                        Color::white(0.82),
                                    );
                                    badge(ui, "NOT INSTALLED", off_gray());
                                });
                                ui.styled_text(
                                    &format!(
                                        "Install VISE in {}. See the VISE tab for details.",
                                        mods::vise_dir(&repo).display()
                                    ),
                                    TextStyle::new(10.5).wrap(ui.available_width()),
                                    Color::white(0.42),
                                );
                            }
                        }
                        ui.space(6.0);
                        ui.separator();
                        ui.space(6.0);
                        ui.horizontal(|ui| {
                            ui.styled_text(
                                "LUA MODS",
                                TextStyle::new(11.5).weight(Weight::Semibold),
                                Color::white(0.82),
                            );
                            badge(
                                ui,
                                &format!("{} FOUND", lua_rows.len()),
                                ok_green(),
                            );
                            if ui.add(Button::new("Open mods folder").small()).clicked() {
                                app.open_folder(dir.clone());
                            }
                        });
                        ui.styled_text(
                            &dir.display().to_string(),
                            TextStyle::new(10.2).mono().wrap(ui.available_width()),
                            Color::white(0.40),
                        );
                        ui.space(4.0);
                    });
                    ui.space(GAP);

                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Info,
                            "HOW LOADING WORKS",
                            "Toggles rename files or edit mod.json only. The launcher never executes a mod or DLL.",
                            Color::rgb(0.64, 0.76, 1.0),
                            glow,
                            None,
                        );
                        for line in [
                            "Native: enabled .dll and .asi files load from the mods folder beside victoria.exe, then %LOCALAPPDATA%\\Victoria\\mods. A later duplicate of an enabled name is shadowed.",
                            "Menyoo DX12: mods/MenyooDX12.dll with menyooStuff is the Victoria F4 menu; toggle it here, then restart the game.",
                            "VISE: installed in the install folder beside victoria.exe; plugins (.asi) and scripts (.luau) toggle in place, and VISE attaches through xinput1_4.dll.",
                            "Lua: folders with mod.json are read from the selected mods folder.",
                            "Restart the game after changing mods.",
                        ] {
                            ui.styled_text(
                                &format!("- {line}"),
                                TextStyle::new(10.8).wrap(ui.available_width()),
                                Color::white(0.52),
                            );
                        }
                    });
                }
                1 => {
                    let query = app.mods_query.trim().to_lowercase();
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Layers,
                            "NATIVE MODS",
                            "DLL and ASI files in the runtime's native folders, in load order. Toggling renames the file with .disabled.",
                            Color::rgb(0.70, 0.56, 1.0),
                            glow,
                            None,
                        );
                        ui.add(
                            TextEdit::new(&mut app.mods_query)
                                .hint("Search native mods")
                                .search()
                                .width(300.0),
                        );
                        if locked {
                            ui.space(4.0);
                            status_pill(ui, "GAME RUNNING - MOD CHANGES LOCKED", theme::WARN, glow, time);
                        }
                        ui.space(6.0);
                        for folder in &native.folders {
                            let items: Vec<&mods::NativeMod> = native
                                .mods
                                .iter()
                                .filter(|m| m.folder == folder.path)
                                .filter(|m| {
                                    if query.is_empty() {
                                        return true;
                                    }
                                    let hay = format!(
                                        "{} {} {} {} {}",
                                        m.name,
                                        m.kind.label(),
                                        folder.label,
                                        if m.enabled { "enabled" } else { "disabled" },
                                        if m.via_vice_hook { "via vicehook" } else { "" }
                                    )
                                    .to_lowercase();
                                    hay.contains(&query)
                                })
                                .collect();
                            ui.space(6.0);
                            ui.horizontal(|ui| {
                                ui.styled_text(
                                    folder.label,
                                    TextStyle::new(11.0).weight(Weight::Semibold),
                                    Color::white(0.72),
                                );
                                if ui.add(Button::new("Open").small()).clicked() {
                                    app.open_folder(folder.path.clone());
                                }
                            });
                            ui.styled_text(
                                &folder.path.display().to_string(),
                                TextStyle::new(10.0).mono().wrap(ui.available_width()),
                                Color::white(0.40),
                            );
                            if items.is_empty() {
                                ui.styled_text(
                                    if query.is_empty() {
                                        "No native mods here. Drop .dll or .asi files into this folder."
                                    } else {
                                        "No native mods match the search."
                                    },
                                    TextStyle::new(11.0),
                                    Color::white(0.40),
                                );
                            }
                            for item in items {
                                native_row(ui, item, folder.label, locked, app);
                            }
                            ui.space(4.0);
                            ui.separator();
                        }
                    });
                }
                2 => match &vise {
                    Some(v) => {
                        let query = app.mods_query.trim().to_lowercase();
                        ui.glass_panel(material, |ui| {
                            section_header(
                                ui,
                                Icon::Flash,
                                "VISE",
                                "Runs beside victoria.exe in the install folder. VISE loads plugins (.asi) and scripts (.luau) when attached through xinput1_4.dll.",
                                Color::rgb(0.62, 0.78, 1.0),
                                glow,
                                None,
                            );
                            let mut on = v.enabled();
                            ui.horizontal(|ui| {
                                let toggle = ui.add_enabled(!locked && v.can_toggle(), |ui| {
                                    ui.add(Toggle::new(&mut on).scale(0.90))
                                });
                                if toggle.changed() {
                                    match mods::set_vise_enabled(&repo, on) {
                                        Ok(()) => app.flash(format!(
                                            "VISE {}",
                                            if on { "enabled" } else { "disabled" }
                                        )),
                                        Err(why) => app.flash(why),
                                    }
                                }
                                ui.styled_text(
                                    "VISE",
                                    TextStyle::new(12.5).weight(Weight::Semibold),
                                    Color::white(0.92),
                                );
                                badge(
                                    ui,
                                    v.proxy_label(),
                                    if v.enabled() { ok_green() } else { theme::WARN },
                                );
                                if let Some(cfg) = &v.config {
                                    badge(
                                        ui,
                                        if cfg.watch { "LUAU WATCH ON" } else { "LUAU WATCH OFF" },
                                        Color::rgb(0.62, 0.78, 1.0),
                                    );
                                }
                            });
                            ui.styled_text(
                                &format!(
                                    "Master switch renames xinput1_4.dll <-> xinput1_4.dll.off in {}",
                                    v.dir.display()
                                ),
                                TextStyle::new(10.5).wrap(ui.available_width()),
                                Color::white(0.42),
                            );
                            for warn in &v.warnings {
                                ui.styled_text(
                                    warn,
                                    TextStyle::new(10.5).wrap(ui.available_width()),
                                    theme::WARN,
                                );
                            }
                            if let Some(err) = &v.config_error {
                                ui.styled_text(
                                    &format!("vise.ini could not be used: {err}"),
                                    TextStyle::new(10.5).wrap(ui.available_width()),
                                    theme::WARN,
                                );
                            }
                            ui.styled_text(
                                "VISE-native .asi plugins and .luau scripts live here: drop .asi files into the plugins folder and .luau scripts into the scripts folder. ViceHook-API .asi plugins belong in mods\\ beside ViceHook.dll, which hosts them itself.",
                                TextStyle::new(10.2).wrap(ui.available_width()),
                                Color::white(0.46),
                            );
                            ui.space(4.0);
                            if let Some(cfg) = &v.config {
                                ui.horizontal(|ui| {
                                    if ui.add(Button::new("Open plugins folder").small()).clicked() {
                                        app.open_folder(cfg.plugins_dir.clone());
                                    }
                                    if ui.add(Button::new("Open scripts folder").small()).clicked() {
                                        app.open_folder(cfg.scripts_dir.clone());
                                    }
                                    if ui.add(Button::new("Open VISE folder").small()).clicked() {
                                        app.open_folder(v.dir.clone());
                                    }
                                });
                            } else if ui.add(Button::new("Open VISE folder").small()).clicked() {
                                app.open_folder(v.dir.clone());
                            }
                        });
                        ui.space(GAP);

                        if let Some(cfg) = &v.config {
                            ui.add(
                                TextEdit::new(&mut app.mods_query)
                                    .hint("Search VISE plugins and scripts")
                                    .search()
                                    .width(320.0),
                            );
                            ui.space(8.0);

                            ui.glass_panel(material, |ui| {
                                section_header(
                                    ui,
                                    Icon::Grid,
                                    "PLUGINS (.ASI)",
                                    &format!("Loaded from {}", cfg.plugins_dir.display()),
                                    Color::rgb(0.62, 0.78, 1.0),
                                    glow,
                                    None,
                                );
                                let items: Vec<&mods::ViseItem> = v
                                    .plugins
                                    .iter()
                                    .filter(|i| query.is_empty() || i.name.to_lowercase().contains(&query))
                                    .collect();
                                if items.is_empty() {
                                    ui.styled_text(
                                        if query.is_empty() {
                                            "No VISE plugins. Drop .asi files into the plugins folder."
                                        } else {
                                            "No VISE plugins match the search."
                                        },
                                        TextStyle::new(11.0),
                                        Color::white(0.40),
                                    );
                                }
                                for item in items {
                                    vise_row(ui, &repo, mods::ViseItemKind::Plugin, item, locked, app);
                                }
                                ui.caption("Disabling moves the file into .disabled/; VISE ignores parked files.");
                            });
                            ui.space(GAP);

                            ui.glass_panel(material, |ui| {
                                section_header(
                                    ui,
                                    Icon::Pencil,
                                    "SCRIPTS (.LUAU)",
                                    &format!("Loaded from {}", cfg.scripts_dir.display()),
                                    Color::rgb(0.62, 0.78, 1.0),
                                    glow,
                                    None,
                                );
                                let items: Vec<&mods::ViseItem> = v
                                    .scripts
                                    .iter()
                                    .filter(|i| query.is_empty() || i.name.to_lowercase().contains(&query))
                                    .collect();
                                if items.is_empty() {
                                    ui.styled_text(
                                        if query.is_empty() {
                                            "No VISE scripts. Drop .luau files into the scripts folder."
                                        } else {
                                            "No VISE scripts match the search."
                                        },
                                        TextStyle::new(11.0),
                                        Color::white(0.40),
                                    );
                                }
                                for item in items {
                                    vise_row(ui, &repo, mods::ViseItemKind::Script, item, locked, app);
                                }
                                ui.caption("Disabling moves the file into .disabled/; VISE ignores parked files.");
                            });
                        }
                    }
                    None => {
                        ui.glass_panel(material, |ui| {
                            section_header(
                                ui,
                                Icon::Info,
                                "VISE IS NOT INSTALLED",
                                "VISE is not required for native DLL/ASI mods or Lua mods. To run VISE mods, install VISE beside victoria.exe.",
                                Color::rgb(0.62, 0.78, 1.0),
                                glow,
                                None,
                            );
                            ui.styled_text(
                                &format!(
                                    "Expected location: {}",
                                    mods::vise_dir(&repo).join(mods::VISE_CORE).display()
                                ),
                                TextStyle::new(11.0).wrap(ui.available_width()),
                                Color::white(0.62),
                            );
                            ui.styled_text(
                                "VISE ships vise_core.dll, xinput1_4.dll, vise.ini, plugins/ and scripts/ in the install folder beside victoria.exe.",
                                TextStyle::new(10.5).wrap(ui.available_width()),
                                Color::white(0.42),
                            );
                            ui.styled_text(
                                mods::VISE_URL,
                                TextStyle::new(10.5).mono().wrap(ui.available_width()),
                                Color::white(0.54),
                            );
                            ui.space(8.0);
                            ui.horizontal(|ui| {
                                if ui.add(Button::new("Open VISE on GitHub").icon(Icon::Link).small()).clicked() {
                                    app.open_url(mods::VISE_URL);
                                }
                                if ui.add(Button::new("Open install folder").small()).clicked() {
                                    app.open_folder(mods::vise_dir(&repo));
                                }
                            });
                        });
                    }
                },
                3 => {
                    let query = app.mods_query.trim().to_lowercase();
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Layers,
                            "LUA MODS",
                            "Folders in the selected mods folder with a mod.json manifest. Toggling edits mod.json only.",
                            ok_green(),
                            glow,
                            None,
                        );
                        ui.horizontal(|ui| {
                            ui.add(
                                TextEdit::new(&mut app.mods_query)
                                    .hint("Search Lua mods")
                                    .search()
                                    .width(280.0),
                            );
                            if ui.add(Button::new("Open mods folder").small()).clicked() {
                                app.open_folder(dir.clone());
                            }
                        });
                        ui.styled_text(
                            &format!("Mods folder: {}", dir.display()),
                            TextStyle::new(10.5).wrap(ui.available_width()),
                            Color::white(0.42),
                        );
                        if locked {
                            ui.space(4.0);
                            status_pill(ui, "GAME RUNNING - MOD CHANGES LOCKED", theme::WARN, glow, time);
                        }
                        ui.space(6.0);
                        let items: Vec<&mods::ModRow> = lua_rows
                            .iter()
                            .filter(|r| {
                                query.is_empty()
                                    || r.name.to_lowercase().contains(&query)
                                    || r.folder.to_lowercase().contains(&query)
                            })
                            .collect();
                        if items.is_empty() {
                            ui.styled_text(
                                if query.is_empty() {
                                    "No Lua mods found. Add a folder with mod.json to the mods folder."
                                } else {
                                    "No Lua mods match the search."
                                },
                                TextStyle::new(11.0),
                                Color::white(0.40),
                            );
                        }
                        for row in items {
                            lua_row(ui, row, locked, app);
                        }
                        for error in &lua_errors {
                            ui.styled_text(
                                &format!("- {error}"),
                                TextStyle::new(10.5).wrap(ui.available_width()),
                                theme::WARN,
                            );
                        }
                    });
                }
                _ => browse(ui, app, vise_ready),
            }
        });
    });
}

/// What each mod needs, as one short line, and whether Install can be offered.
fn support_note(entry: &catalog::Entry, vise_ready: bool) -> (String, bool) {
    match entry.support() {
        Support::Larp => ("Victoria runtime: runs here".to_string(), true),
        Support::ViceHook => ("ViceHook: runs via ViceHook".to_string(), true),
        Support::Vise => {
            if vise_ready {
                ("VISE: runs via VISE; plugins and scripts install under VISE".to_string(), true)
            } else {
                ("VISE: install VISE beside victoria.exe first; VISE manages its own plugins and scripts".to_string(), false)
            }
        }
        Support::Elsewhere(what) => (format!("Needs {what}, which Victoria does not run"), false),
        Support::Unknown => ("The listing names no runtime".to_string(), false),
    }
}

/// The catalogue from allgta6mods: its mods, searched and filtered by what Victoria can run.
///
/// This page stays on the glass-panel path, like Settings and Tools, because it scrolls and a
/// `Panel` needs the context to itself.
fn browse(ui: &mut Ui, app: &mut Launcher, vise_ready: bool) {
    ui.caption("FROM ALLGTA6MODS");
    ui.secondary(
        "Read from the live listing. allgta6mods hosts no files: each mod opens its own page, where its \
         author's download is linked. Victoria runs Lua mods, archetype swaps, ViceHook mods where \
         Victoria's runtime is supported, and VISE plugins and scripts when VISE is installed.",
    );
    if let Err(why) = mods::vise_install_dirs(&app.repo) {
        ui.caption(&format!("VISE: {why}"));
    }
    ui.space(8.0);

    let reading = matches!(app.catalog_state, CatalogState::Reading);
    ui.horizontal(|ui| {
        if ui.add_enabled(!reading, |ui| {
            ui.add(Button::new(if reading { "Reading..." } else { "Read the listing" }).prominent())
        }).clicked() {
            let ctx = &mut *ui.ctx;
            app.read_catalog(ctx);
        }
        let text = app.catalog.as_ref().map(|c| format!("{} mods, read {}", c.entries.len(), c.read_at));
        if let Some(text) = text {
            ui.caption(&text);
        }
    });
    if let CatalogState::Failed(why) = &app.catalog_state {
        ui.caption(why);
    }
    let Some(catalog) = &app.catalog else {
        ui.space(6.0);
        ui.caption("Nothing read yet. Select Read the listing to fetch every mod allgta6mods lists.");
        return;
    };

    ui.space(8.0);
    ui.horizontal(|ui| {
        ui.add(TextEdit::new(&mut app.catalog_query).hint("Search mods").search().width(280.0));
        let mut compatible_only = app.catalog_compatible_only;
        if ui.checkbox(&mut compatible_only, "Only mods Victoria can run").changed() {
            app.catalog_compatible_only = compatible_only;
        }
    });

    let query = app.catalog_query.trim().to_lowercase();
    let rows: Vec<&catalog::Entry> = catalog
        .entries
        .iter()
        .filter(|e| !app.catalog_compatible_only || e.support().runs_here())
        .filter(|e| {
            query.is_empty()
                || e.name.to_lowercase().contains(&query)
                || e.author.to_lowercase().contains(&query)
                || e.category.to_lowercase().contains(&query)
                || e.text.contains(&query)
        })
        .collect();

    ui.space(6.0);
    ui.caption(&format!("{} shown of {}", rows.len(), catalog.entries.len()));
    if rows.is_empty() {
        return;
    }

    let mut open: Option<String> = None;
    let mut install: Option<catalog::Entry> = None;
    ScrollArea::new().id("catalog-scroll").height(360.0).fade(24.0, 24.0).show_rows(ui, 62.0, rows.len(), |ui, range| {
        for i in range {
            let entry = rows[i];
            let support = entry.support();
            let (note, can_install) = support_note(entry, vise_ready);
            ui.horizontal(|ui| {
                ui.styled_text(&entry.name, TextStyle::new(12.0).weight(Weight::Semibold), Color::white(0.92));
                if support.runs_here() {
                    let (tag, tone) = match support {
                        Support::ViceHook => ("VIA VICEHOOK", Color::rgb(0.62, 0.78, 1.0)),
                        Support::Vise => ("VIA VISE", Color::rgb(0.62, 0.78, 1.0)),
                        _ => ("RUNS HERE", ok_green()),
                    };
                    badge(ui, tag, tone);
                }
                let meta = if entry.author.is_empty() {
                    entry.category_label()
                } else {
                    format!("{} - {}", entry.author, entry.category_label())
                };
                ui.caption(&meta);
                // Install is only offered for a mod that says it runs here, and VISE mods only when
                // VISE is installed. It takes a press on release, which is what a widget inside a
                // scroll area can rely on: the area itself owns the press, so `clicked()` never follows.
                let busy = app.install_of(&entry.slug).is_some();
                let button = ui.add_enabled(can_install && !busy, |ui| ui.add(Button::new("Install").small()));
                if can_install && !busy && (button.clicked() || (button.released && button.hovered)) {
                    install = Some(entry.clone());
                }
                let open_button = ui.add(Button::new("Open").small());
                if open_button.clicked() || (open_button.released && open_button.hovered) {
                    open = Some(entry.page());
                }
            });
            ui.styled_text(&note, TextStyle::new(10.5), Color::white(0.46));
            let blurb: String = entry.blurb.chars().take(150).collect();
            ui.styled_text(&blurb, TextStyle::new(10.5), Color::white(0.36));
            if let Some(progress) = app.install_of(&entry.slug) {
                ui.styled_text(&progress.line, TextStyle::new(10.5), Color::white(0.62));
            }
            ui.space(6.0);
        }
    });
    if let Some(page) = open {
        app.open_url(&page);
    }
    if let Some(entry) = install {
        app.start_install(&entry);
    }
}

pub fn saves(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // Like Controls, the panels need the context to themselves, so the page is placed from `body`.
    let data = app.settings.data_root();
    let root = saves::saves_root(&data);
    let config = settings::config_path();
    let rows = saves::scan(&root);
    let layer = ctx.layer(Id::new("saves-layer"), Order::Content);
    let scroll = ctx.scroll_area(Id::new("saves-scroll"), body, layer);
    let mut ui = Ui::new(ctx, layer, Id::new("saves"), body);
    ui.cursor.y -= scroll.y;

    ui.heading("Saves");
    ui.secondary("Keep saves and storage together when backing up or migrating your profile.");
    ui.space(GAP);

    // Measured with temporary probes, not guessed: the header (caption, note, gap) is 50 px, each
    // container row 57 px (two lines and their gap), and the panel pads 18 px top and bottom. The
    // WHERE block's content measures 166 px at the default window width, so its box is 202 px.
    // Keep these honest if the rows inside a block change.
    let rows_h = if rows.is_empty() { 17.0 } else { rows.len() as f32 * 57.0 };
    let containers = 36.0 + 50.0 + rows_h;
    let where_h = 202.0;
    let at = Rect::from_min_size(ui.next_pos(), vec2(body.width(), containers));
    let where_at = Rect::from_min_size(at.min + vec2(0.0, containers + GAP), vec2(body.width(), where_h));
    let buttons_at = Rect::from_min_size(where_at.min + vec2(0.0, where_h + GAP), vec2(body.width(), 32.0));
    // `Panel::show` needs the context to itself, so the page `Ui` is given up before the panels draw.
    drop(ui);

    Panel::new("saves containers", at).padding(18.0).show(ctx, |ui| {
        ui.caption("STORED CONTAINERS");
        ui.secondary("One container per thing the game stores: your player profile, your progress, and its settings.");
        ui.space(8.0);
        if rows.is_empty() {
            ui.styled_text("Nothing found on disk yet.", TextStyle::new(11.5), Color::white(0.44));
        }
        for container in &rows {
            ui.styled_text(&container.display, TextStyle::new(11.5), Color::white(0.86));
            ui.styled_text(
                &format!("{} - modified {}", saves::size_text(container.size), saves::time_text(container.modified)),
                TextStyle::new(11.0),
                Color::white(0.44),
            );
            ui.space(8.0);
        }
    });

    Panel::new("saves where", where_at).padding(18.0).show(ctx, |ui| {
        ui.caption("WHERE THEY LIVE");
        ui.secondary("The launcher reads Victoria's live data folder (VICKI_DATA_DIR). Saves sit under <data>/7952987A/saves.");
        ui.space(10.0);
        for (title, path) in [("Victoria saves", &root), ("Launcher settings", &config)] {
            ui.styled_text(title, TextStyle::new(11.0).weight(Weight::Semibold), Color::white(0.70));
            ui.styled_text(&path.display().to_string(), TextStyle::new(10.5).mono(), Color::white(0.42));
            ui.space(10.0);
        }
    });

    // The buttons are not on glass, so they get their own small layout under the last panel.
    let layer = ctx.layer(Id::new("saves-buttons"), Order::Content);
    let mut ui = Ui::new(ctx, layer, Id::new("saves-buttons-row"), buttons_at);
    ui.horizontal(|ui| {
        if ui.add(Button::new("Open saves folder")).clicked() {
            app.open_folder(root.clone());
        }
        if ui.add(Button::new("Open data folder")).clicked() {
            app.open_folder(data.clone());
        }
    });
}

pub fn tools(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // Read before the region borrows ctx; see the note in `settings`.
    let material = ctx.theme.thick;
    region(ctx, "tools", body, |ui| {
        ScrollArea::new().id("tools-scroll").show(ui, |ui| {
        ui.heading("Tools");
        ui.secondary("Menyoo DX12 and Victoria diagnostics. Nothing here changes your game files.");
        ui.space(GAP);
        ui.glass_panel(material, |ui| {
            ui.caption("MENYOO DX12");
            ui.secondary("The Victoria Menyoo reskin is the F4 menu. It loads from the mods folder with MenyooDX12.dll and menyooStuff. Switch it on or off on the Mods page.");
            ui.space(4.0);
            ui.horizontal(|ui| {
                if ui.add(Button::new("Open mods folder")).clicked() {
                    app.open_folder(app.repo.join("mods"));
                }
                if ui.add(Button::new("Open Menyoo folder")).clicked() {
                    app.open_folder(app.repo.join("menyooStuff"));
                }
            });
        });
        ui.space(GAP);
        ui.glass_panel(material, |ui| {
            ui.caption("DIAGNOSTICS");
            ui.secondary("Starts the game with Direct3D 12 device-removed debugging (VICKI_D3D12_DRED=1). The runtime output is shown below and saved to launcher.log in the logs folder.");
            ui.space(4.0);
            if ui.add(Button::new("Run with DRED diagnostics")).clicked() {
                app.pending = Some(Pending::diagnostic());
                app.asking = true;
            }
            ui.space(2.0);
            if ui.add(Button::new("Open logs folder")).clicked() {
                app.open_logs();
            }
        });
        ui.space(GAP);
        if app.is_running() {
            ui.caption(&app.state);
        }
        for line in app.log.iter().rev().take(8).rev() {
            ui.caption(line);
        }
        });
    });
}

/// About: what Victoria is as a project, where it came from, where it lives, and the build on
/// this machine. Facts come from the project's notes (What is Victoria, Lineage, Credits, Licences),
/// the GitHub repository description and the GTA HUB mirror description.
pub fn about(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    let material = ctx.theme.thick;
    let glow = app.glow();
    let time = ctx.time as f32;
    let runtime = commands::victoria_exe(&app.repo)
        .map(|path| path.display().to_string())
        .unwrap_or_else(|| "not found (cargo build --release -p victoria)".to_string());
    let repo_at = app.repo.display().to_string();
    let config_at = settings::config_path().display().to_string();
    let entries = cards::read_entries();
    let wordmark = app.wordmark();
    region(ctx, "about", body, |ui| {
        ScrollArea::new().id("about-scroll").show(ui, |ui| {
            // The mark, as everywhere else it is drawn: an image on the page, not in a box.
            if let Some(glow) = glow {
                let at = ui.next_pos();
                let pulse = fx::pulse(time, 0.9, 0.0);
                let mut p = ui.painter();
                fx::glow(
                    &mut p,
                    glow,
                    vec2(at.x + 66.0, at.y + 38.0),
                    vec2(230.0, 112.0),
                    Color::rgba(1.0, 0.36, 0.66, 0.13 + 0.04 * pulse),
                );
            }
            if let Some(wordmark) = wordmark {
                let height = 76.0;
                ui.image(wordmark, vec2(height * 1200.0 / 657.0, height), 0.0);
            } else {
                ui.heading("VICTORIA");
            }
            ui.space(10.0);
            ui.glass_panel(material, |ui| {
                ui.secondary("Victoria runs the Xbox Series build of Grand Theft Auto VI natively on Windows, on Direct3D 12, from a copy the player supplies. This launcher is its front door: it configures the runtime and starts the game.");
            });
            ui.space(GAP);

            ui.glass_panel(material, |ui| {
                section_header(
                    ui,
                    Icon::Info,
                    "WHAT VICTORIA IS",
                    "A compatibility layer for the console's system software, not an emulator and not a source of game files.",
                    Color::rgb(1.0, 0.38, 0.68),
                    glow,
                    None,
                );
                ui.secondary("The console's processor is x86-64 like a PC's, so the game's own code is loaded and run as it is. Victoria reimplements the console's system software and translates its graphics programs for the PC's graphics card. The command-line front end is victoria.exe; the Victoria Launcher configures and starts it.");
                ui.space(8.0);
                ui.secondary("The repository and the release contain no game files, code or assets, no keys and no game executable, and Victoria does not explain how to get them. Nothing here decrypts or works around any protection, and nothing connects to Xbox or Rockstar services. It works offline: no account and no telemetry, and everything Victoria builds from your copy stays on your PC.");
                ui.space(8.0);
                ui.secondary("Victoria is its own project, started from the Mandy base (Mandy v2.2.5 today). Its own work includes the Victoria glass launcher, tuning defaults, the Victoria release palette and performance HUD, and the Menyoo DX12 reskin as the default F4 menu. Upscaling and frame generation use DLSS, FSR, DittoSR, MVFG, XeFG, MFG Unlocker and NVIDIA Reflex.");
            });
            ui.space(GAP);

            ui.glass_panel(material, |ui| {
                section_header(
                    ui,
                    Icon::Layers,
                    "LINEAGE",
                    "Victoria is its own project, built on the Mandy base. The chain, oldest first:",
                    Color::rgb(1.0, 0.68, 0.48),
                    glow,
                    None,
                );
                for (name, detail) in [
                    ("Leonida (ItsNotRexed)", "The first public runtime, the Direct3D 12 layer and the research corpus. Private now."),
                    ("Mandy (ProjectLeonida)", "The organised base: runtime folders, lineage docs and history. Mandy v2.2.5 is Victoria's base."),
                    ("VIctory (Marvisak)", "Playability: a GameInput shim for keyboard, audio and media gaps, an in-game trainer menu."),
                    ("LARP (LarpCity)", "A rewrite of the host: console modules reimplemented, measured documentation, preview releases."),
                    ("Victoria (ponker)", "Packaging, safe defaults, crash recovery, the glass launcher, the Victoria palette and HUD, the Menyoo DX12 reskin, the native-engine ports and OptiScaler wiring."),
                ] {
                    ui.styled_text(name, TextStyle::new(11.5).weight(Weight::Semibold), Color::white(0.86));
                    ui.caption(detail);
                    ui.space(6.0);
                }
                ui.caption("Many forks run beside the chain: Turing, ReVIctory, Darner, Broadside-RT, Foxhound and more. Victoria adds VISE 0.9.5 beside victoria.exe and ViceHook 0.28.1 in the mods folder.");
            });
            ui.space(GAP);

            ui.glass_panel(material, |ui| {
                section_header(
                    ui,
                    Icon::Link,
                    "WHERE TO FIND IT",
                    "The public pages and the project's own notes.",
                    Color::rgb(0.64, 0.76, 1.0),
                    glow,
                    None,
                );
                for (name, detail) in [
                    ("GitHub: github.com/ponker/Victoria", "GPL-3.0 licence, default branch victoria-base. The main repository and its releases."),
                    ("GTA HUB: gtahub.st, mirror at git.gtahub.st/rewarded/Victoria", "GTA HUB mirrors the public GTA VI PC projects. Its description: runs an Xbox Series title natively on Windows via LARP. Mirror of github.com/ponker/Victoria. GPL-3.0-or-later. No game files."),
                    ("Discord: discord.gg/GrandTheftPC", "The community chat linked from the repository."),
                    ("Project notes: the Victoria Obsidian vault", "What is Victoria, Lineage (Leonida to Victoria), Credits, Licences, Bench Mission and Bench State hold the full story and the bench work log."),
                ] {
                    ui.styled_text(name, TextStyle::new(11.5).weight(Weight::Semibold), Color::white(0.86));
                    ui.caption(detail);
                    ui.space(6.0);
                }
            });
            ui.space(GAP);

            ui.glass_panel(material, |ui| {
                ui.caption("BUILD");
                ui.space(4.0);
                for (title, detail) in [
                    ("Build", "Victoria v2.2.5 (based on Mandy v2.2.5)".to_string()),
                    ("Runtime", runtime),
                    ("F4 trainer", "Menyoo DX12 v4.3.2 (Victoria reskin)".to_string()),
                    ("Running from", repo_at),
                    ("Settings in", config_at),
                ] {
                    ui.horizontal(|ui| {
                        ui.styled_text(title, TextStyle::new(11.0).weight(Weight::Semibold), Color::white(0.70));
                        ui.styled_text(&detail, TextStyle::new(11.0).mono(), Color::white(0.44));
                    });
                }
            });
            ui.space(GAP);

            ui.glass_panel(material, |ui| {
                ui.caption("CREDITS");
                ui.space(4.0);
                for (title, detail) in [
                    ("Victoria", "GPL-3.0-or-later, by ponker: the glass launcher, the Victoria palette, the Menyoo DX12 reskin and the runtime defaults."),
                    ("Mandy and its lineage", "Victoria's base is Mandy v2.2.5, built on the work of Leonida, VIctory and the LarpCity compatibility layer, with the projects LARP credits."),
                    ("Menyoo DX12", "Menyoo DX12 v4.3.2 by joeplenty, with Victoria's theme, banner, language file and F4 key. Its core needs the author's permission to redistribute. The DLL comes from the Victoria 0.2.0 release."),
                    ("Rust glass", "The liquid-glass material is rust-glass, MIT/Apache-2.0, kept as a local fork. The Home beach backdrop is drawn on the GPU from shapes, with no bitmap."),
                ] {
                    ui.styled_text(title, TextStyle::new(11.5).weight(Weight::Semibold), Color::white(0.86));
                    ui.caption(detail);
                    ui.space(6.0);
                }
                ui.caption("Victoria is not affiliated with or endorsed by the game's publisher or by Microsoft.");
            });
            ui.space(GAP);

            ui.glass_panel(material, |ui| {
                ui.caption("THIS MACHINE");
                ui.space(4.0);
                for card in entries.iter().take(2) {
                    ui.styled_text(
                        &format!("{} - {} GB", card.name, card.memory >> 30),
                        TextStyle::new(11.5),
                        Color::white(0.80),
                    );
                    ui.styled_text(card.vendor(), TextStyle::new(10.5), Color::white(0.42));
                    ui.space(4.0);
                }
            });
            ui.space(GAP);
        });
    });
}

/// Linearly blends the preload window between the small docked output rectangle and the large one.
fn morph_rect(dock: Rect, big: Rect, t: f32) -> Rect {
    let t = fx::clamp01(t);
    let mix = |a: f32, b: f32| a + (b - a) * t;
    Rect {
        min: vec2(mix(dock.min.x, big.min.x), mix(dock.min.y, big.min.y)),
        max: vec2(mix(dock.max.x, big.max.x), mix(dock.max.y, big.max.y)),
    }
}

/// The small output window's place at the foot of the rail. It keeps at least 196 points of height
/// when the rail allows, so the compact preload controls and log stay usable at small window sizes.
fn dock_rect(rail: Rect, natural_top: f32) -> Rect {
    let bottom = rail.max.y;
    let min_h = 196.0_f32.min(rail.height().max(48.0));
    let top = natural_top.min(bottom - min_h).max(rail.min.y);
    Rect::from_min_size(vec2(rail.min.x, top), vec2(rail.width(), (bottom - top).max(48.0)))
}

/// The compact dock rectangle, for frames where Home has not given its boxes a place yet: it sits
/// in the Home box column, from the first box down to the report pill.
fn fallback_dock(screen: Rect) -> Rect {
    let k = shell::scale(screen);
    let slot = Rect::from_min_size(
        vec2(
            screen.right() - (BOX_RIGHT + BOX_W - 12.0) * k,
            screen.top() + BOX_TOP * k,
        ),
        vec2((BOX_W - 24.0) * k, (screen.height() - (BOX_TOP + 70.0) * k).max(150.0)),
    );
    dock_rect(slot, slot.max.y)
}

/// The status line and fill fraction of the preload job.
fn preload_status(stage: commands::PreloadStage, made: u64, total: u64, percent: u32, programs: bool) -> (String, f32) {
    if total > 0 {
        let text = match stage {
            // The Classic preload counts kilobytes of shader files; the native engine counts its
            // shader programs (`@progress shaders <done> <all> <seconds left>`).
            commands::PreloadStage::Shaders if programs => format!("{made} of {total} shader programs ({percent}%)"),
            commands::PreloadStage::Shaders => format!("{made} of {total} KB of shader data ({percent}%)"),
            commands::PreloadStage::Pipelines => format!("{made} of {total} pipelines ({percent}%)"),
        };
        (text, (made as f32 / total as f32).clamp(0.0, 1.0))
    } else {
        ("Starting the runtime and reading the shader cache...".to_string(), 0.0)
    }
}

/// The preload inside the launcher: a small output window on the Home rail that morphs into the
/// large progress window. The large window can be minimized back to the rail, and its progress bar
/// carries a live bubble effect.
pub fn preload_overlay(app: &mut Launcher, ctx: &mut Context) {
    let Some(preload) = app.preload.as_mut() else { return };
    let target = if preload.minimized { 0.0 } else { 1.0 };
    let tuning = ctx.tuning(Tuning::new(0.52, 0.78));
    if preload.morph.step(target, tuning, ctx.dt) {
        ctx.request_repaint();
    }
    let k = preload.morph.value.clamp(0.0, 1.0);
    let (stage, made, total, percent) = (preload.stage, preload.made, preload.total, preload.percent);
    let native_engine = preload.native;
    let elapsed = preload.started.elapsed().as_secs();
    let minimized = preload.minimized;
    // The small docked output window belongs to Home: the preload keeps running unseen on any
    // other page, and is back in its dock when Home is shown again.
    if minimized && app.page != Page::Play {
        if let Some(preload) = app.preload.as_mut() {
            preload.morph = Spring::new(0.0);
        }
        return;
    }

    let screen = ctx.screen;
    let dock = app.output_dock.unwrap_or_else(|| fallback_dock(screen));
    let big_w = (screen.width() - 48.0).clamp(340.0, 820.0);
    let big_h = (screen.height() - 64.0).clamp(360.0, 548.0);
    let big = Rect::from_center_size(screen.center(), vec2(big_w, big_h));
    let rect = morph_rect(dock, big, k);
    let corner_radius = (14.0 + 16.0 * k).min(rect.width() * 0.5).min(rect.height() * 0.5).max(1.0);
    let corner = Corner::Radius(corner_radius);
    let id = Id::new("preload-progress");
    let layer = ctx.layer(id, Order::Modal);
    let accent = ctx.theme.accent;
    let time = ctx.time as f32;
    // The gap above the STOP row, the row's own gap before the button, the button and a small
    // inset from the bottom edge.
    let stop_room = ctx.theme.control_height + 34.0;

    let mut minimize = false;
    let mut expand = false;
    let mut stop = false;

    // A dim backdrop blocks the pages while the window is large. Once it has mostly shrunk into
    // the dock, only the window itself takes input, so the rest of the launcher stays usable.
    let modal_input = !minimized || k > 0.55;
    if modal_input {
        ctx.interact(id.with("dim"), screen, Rect::EVERYTHING, layer, Sense::Click);
    }
    ctx.interact(id.with("block"), rect, Rect::EVERYTHING, layer, Sense::Hover);
    let pad = 12.0 + 8.0 * k;
    let inner = rect.shrink(pad);
    if k <= 0.55 {
        let head = Rect::from_min_size(inner.min, vec2(inner.width(), 26.0));
        if ctx.interact(id.with("dock-head"), head, Rect::EVERYTHING, layer, Sense::Click).clicked {
            expand = true;
        }
    }

    let mut g = Glass::new(rect, corner, ctx.theme.thick);
    g.material.blur *= 1.0 + 0.35 * k;
    let a = ctx.prepare_glass(id.with("glass"), &mut g, false);
    {
        let area = screen.expand(64.0);
        let mut p = ctx.painter(layer, area);
        if k > 0.002 {
            // The rest of the launcher goes soft behind the large window: a full-screen blur that
            // fades in with the morph, under a thin dark veil.
            p.blur(area, 0.0, 16.0 * k);
            p.fill(area, 0.0, Color::black(0.26 * k));
        }
        // A soft shadow lifts the window off the page, strongest when it is large.
        p.shadow(rect, corner, 10.0 + 22.0 * k, Color::black(0.18 + 0.18 * k));
        p.glass(&g);
        // A dark veil keeps the text readable over whatever window sits behind it.
        p.fill(
            rect.shrink(1.0),
            Corner::Radius((corner_radius - 2.0).max(1.0)),
            Color::rgba(0.025, 0.018, 0.055, 0.14 + 0.10 * (1.0 - k)),
        );
        // A thin accent rim breathes slowly while the preload runs.
        let rim = 0.10 + 0.05 * fx::pulse(time, 1.6, 0.0);
        p.stroke(rect.shrink(0.5), corner, 1.0, accent.alpha(rim));
    }

    let mut ui = Ui::new(ctx, layer, id.with("content"), inner);
    ui.clip = rect.shrink(2.0);
    ui.surface = a.surface();
    // Crossfade: the large content fades out as the window shrinks and the compact content fades in.
    ui.opacity = if k > 0.55 {
        fx::clamp01((k - 0.55) / 0.35)
    } else {
        fx::clamp01((0.55 - k) / 0.35)
    };
    let (status, fraction) = preload_status(stage, made, total, percent, native_engine);
    let lines_start = app.log.len().saturating_sub(260);
    let small = TextStyle::new(10.5).weight(Weight::Semibold);

    if k > 0.55 {
        let head = ui.allocate(vec2(ui.available_width(), 28.0));
        ui.in_rect(
            "preload-title",
            Rect::from_min_size(head.min, vec2((head.width() - 116.0).max(80.0), head.height())),
            |ui| {
                ui.styled_text(
                    if native_engine {
                        "NATIVE ENGINE: PREPARING SHADERS AND PIPELINES"
                    } else {
                        "PRELOADING SHADERS AND PIPELINES"
                    },
                    TextStyle::new(13.0).weight(Weight::Semibold),
                    Color::white(0.92),
                );
            },
        );
        ui.in_rect(
            "preload-minimize",
            Rect::from_min_size(vec2(head.max.x - 108.0, head.min.y - 1.0), vec2(108.0, 28.0)),
            |ui| {
                if ui.add(Button::new("MINIMIZE").icon(Icon::Minus).small()).clicked() {
                    minimize = true;
                }
            },
        );
        ui.space(4.0);
        ui.styled_text(
            if native_engine {
                "The native engine is getting the game's shaders and pipelines ready for this card. The game window opens when this finishes."
            } else {
                "Shaders and pipelines are warming inside the launcher. The game window opens when this finishes."
            },
            TextStyle::new(11.5),
            Color::white(0.58),
        );
        ui.space(10.0);
        ui.styled_text(&status, TextStyle::new(13.0).weight(Weight::Semibold), Color::white(0.90));
        ui.space(4.0);
        ui.add(ProgressBar::new(fraction).height(14.0).bubbles(true));
        ui.space(6.0);
        ui.styled_text(
            &format!("Elapsed {}:{:02}", elapsed / 60, elapsed % 60),
            TextStyle::new(10.5),
            Color::white(0.46),
        );
        ui.space(10.0);
        ui.styled_text("OUTPUT", small.clone(), Color::white(0.62));
        ui.space(4.0);
        // Reserve room for the STOP button at the foot of the window, so it sits inside the
        // window's padding instead of hanging below the output area.
        let room = (ui.available_height() - stop_room).clamp(72.0, 300.0);
        ScrollArea::new().id("preload-output").height(room).fade(10.0, 10.0).stick_bottom().show(&mut ui, |ui| {
            if app.log.is_empty() {
                ui.caption("Waiting for output...");
            }
            for line in &app.log[lines_start..] {
                ui.styled_text(line, TextStyle::new(10.0).mono(), Color::white(0.70));
            }
        });
        ui.space(10.0);
        ui.horizontal(|ui| {
            let label = if native_engine { "STOP" } else { "STOP PRELOAD" };
            if ui.add(Button::new(label).icon(Icon::Pause).tinted(Color::RED)).clicked() {
                stop = true;
            }
        });
    } else {
        let head = ui.allocate(vec2(ui.available_width(), 26.0));
        ui.in_rect(
            "dock-title",
            Rect::from_min_size(head.min, vec2((head.width() - 92.0).max(60.0), head.height())),
            |ui| {
                ui.styled_text("OUTPUT", small, Color::white(0.66));
            },
        );
        ui.in_rect(
            "dock-expand",
            Rect::from_min_size(vec2(head.max.x - 86.0, head.min.y - 1.0), vec2(86.0, 26.0)),
            |ui| {
                if ui.add(Button::new("EXPAND").small()).clicked() {
                    expand = true;
                }
            },
        );
        ui.space(4.0);
        ui.styled_text(&status, TextStyle::new(10.5).weight(Weight::Semibold), Color::white(0.90));
        ui.space(5.0);
        ui.add(ProgressBar::new(fraction).height(11.0).bubbles(true));
        ui.space(3.0);
        ui.styled_text(
            &format!("{}:{:02} elapsed  -  EXPAND opens the full window", elapsed / 60, elapsed % 60),
            TextStyle::new(9.5),
            Color::white(0.48),
        );
        ui.space(6.0);
        let room = ui.available_height().max(24.0);
        ScrollArea::new().id("preload-dock-output").height(room).fade(8.0, 8.0).stick_bottom().show(&mut ui, |ui| {
            if app.log.is_empty() {
                ui.caption("Waiting for output...");
            }
            for line in &app.log[lines_start..] {
                ui.styled_text(line, TextStyle::new(10.0).mono(), Color::white(0.70));
            }
        });
    }
    drop(ui);

    if minimize {
        if let Some(preload) = app.preload.as_mut() {
            preload.minimized = true;
        }
        app.page = Page::Play;
        app.output_dock = None;
    } else if expand {
        if let Some(preload) = app.preload.as_mut() {
            preload.minimized = false;
        }
    }
    if stop {
        app.stop_game();
        app.state = "Preload stopped".to_string();
    }
}

/// Asks before doing something that cannot be undone.
pub fn ask(app: &mut Launcher, ctx: &mut Context) {
    let Some(pending) = &app.pending else { return };
    let mut open = app.asking;
    let buttons = ["Cancel", pending.confirm.as_str()];
    let id = Id::new(("ask", pending.title.as_str()));
    let picked = alert(ctx, id, &mut open, &pending.title, &pending.body, &buttons);
    app.asking = open;
    match picked {
        Some(1) => {
            let action = app.pending.take().map(|p| p.action);
            match action {
                Some(Action::Stop) => {
                    if let Some(job) = &mut app.job {
                        job.stop();
                    }
                }
                Some(Action::Diagnostic) => app.start_play(true),
                Some(Action::NativeEngine) => {
                    app.settings.engine = commands::NATIVE.to_string();
                    let _ = app.settings.save();
                    app.flash("Native engine on for PLAY.");
                }
                None => {}
            }
        }
        Some(0) | None => {}
        Some(_) => app.pending = None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn morph_rect_matches_both_ends_and_blends_the_middle() {
        let dock = Rect::from_min_size(vec2(1000.0, 500.0), vec2(264.0, 280.0));
        let big = Rect::from_center_size(vec2(720.0, 430.0), vec2(820.0, 548.0));
        let close = |a: f32, b: f32| (a - b).abs() < 0.01;
        let start = morph_rect(dock, big, 0.0);
        assert!(close(start.min.x, dock.min.x) && close(start.max.y, dock.max.y));
        let end = morph_rect(dock, big, 1.0);
        assert!(close(end.min.x, big.min.x) && close(end.max.y, big.max.y));
        let mid = morph_rect(dock, big, 0.5);
        assert!(close(mid.center().x, (dock.center().x + big.center().x) * 0.5));
        assert!(close(mid.center().y, (dock.center().y + big.center().y) * 0.5));
        assert!(close(mid.width(), (dock.width() + big.width()) * 0.5));
        assert!(close(mid.height(), (dock.height() + big.height()) * 0.5));
        // Values outside 0..1 stay at the dock or the large window.
        let under = morph_rect(dock, big, -0.5);
        let over = morph_rect(dock, big, 1.5);
        assert!(close(under.width(), dock.width()) && close(over.width(), big.width()));
    }

    #[test]
    fn dock_rect_keeps_a_compact_window_at_small_sizes() {
        let short_rail = Rect::from_min_size(vec2(556.0, 100.0), vec2(264.0, 268.0));
        let short = dock_rect(short_rail, 291.0);
        assert!((short.height() - 196.0).abs() < 0.01);
        assert!((short.max.y - short_rail.max.y).abs() < 0.01);
        assert!((short.min.x - short_rail.min.x).abs() < 0.01);
        let tall_rail = Rect::from_min_size(vec2(556.0, 100.0), vec2(264.0, 568.0));
        let natural = dock_rect(tall_rail, 277.0);
        assert!((natural.min.y - 277.0).abs() < 0.01);
        assert!((natural.max.y - tall_rail.max.y).abs() < 0.01);
    }

    #[test]
    fn preload_status_names_shader_kb_and_pipeline_counts() {
        let (text, fraction) = preload_status(commands::PreloadStage::Shaders, 402046, 402046, 100, false);
        assert_eq!(text, "402046 of 402046 KB of shader data (100%)");
        assert_eq!(fraction, 1.0);
        let (text, _) = preload_status(commands::PreloadStage::Shaders, 120, 400, 30, true);
        assert_eq!(text, "120 of 400 shader programs (30%)");
        let (text, fraction) = preload_status(commands::PreloadStage::Pipelines, 94947, 94947, 100, false);
        assert_eq!(text, "94947 of 94947 pipelines (100%)");
        assert_eq!(fraction, 1.0);
        let (text, fraction) = preload_status(commands::PreloadStage::Pipelines, 0, 0, 0, false);
        assert!(text.starts_with("Starting"));
        assert_eq!(fraction, 0.0);
    }

    #[test]
    fn the_engine_swap_halves_sit_inside_the_engine_box() {
        let k = 1.3115;
        let slot = home_slot(Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0)), 5);
        let (outer, segs) = engine_swap(slot, k);
        for seg in segs {
            assert!(seg.min.x >= outer.min.x && seg.max.x <= outer.max.x, "segment leaves the capsule sideways");
            assert!(seg.min.y >= outer.min.y && seg.max.y <= outer.max.y, "segment leaves the capsule vertically");
            assert!(seg.min.x >= slot.min.x && seg.max.x <= slot.max.x, "segment leaves the box");
        }
        assert!(segs[0].max.x <= segs[1].min.x + 0.01, "the two halves overlap");
        // The capsule sits at the top right of the box, clear of the title on the left.
        assert!(outer.min.x > slot.center().x, "the swap control covers the title");
        assert!(outer.max.x <= slot.max.x - 12.0 * k && outer.min.y >= slot.min.y + 10.0 * k);
        assert!((segs[0].width() - segs[1].width()).abs() < 12.0 * k);
    }

    #[test]
    fn the_report_pill_rests_off_the_left_edge_under_the_hero() {
        let screen = Rect::from_min_size(Vec2::ZERO, vec2(1360.0, 860.0));
        let k = shell::scale(screen);
        let slot = logs_slot(screen);
        let rest_x = slot.min.x - (slot.width() + slot.min.x - screen.left() + 24.0 * k);
        assert!(rest_x + slot.width() < screen.left(), "the pill peeks out while closed");
        assert!(slot.min.x >= screen.left() + HERO_X * k - 0.01);
        assert!(slot.max.y < screen.top() + 649.0 * k, "the pill leaves the design height");
        // The slot sits under the hero buttons and clear of the right-hand box column.
        assert!(slot.max.x < screen.left() + (HERO_X + 420.0) * k);
    }
}


