// SPDX-License-Identifier: GPL-3.0-or-later

//! The seven pages, laid out as the reference: the hero column on the left, one tall rail down the
//! right, and the cards along the bottom.

use rust_glass::accessibility::Role;
use rust_glass::prelude::*;

use crate::app::{Action, CatalogState, Launcher, Page, Pending};
use crate::catalog::{self, Support};
use crate::fx;
use crate::settings::{self, Settings as LauncherSettings, EXPECTED_EXE};
use crate::{cards, mods, saves, theme};

/// The gap between everything on a page.
const GAP: f32 = 16.0;
/// The rail's width, as the reference has it.
const RAIL: f32 = 300.0;
/// How tall the cards along the bottom are.
const CARD: f32 = 152.0;

/// A glass block of known height, laid out by hand inside an explicit rect.
///
/// `ui.glass_panel` tries to size itself to its content, but it paints the glass from the height it
/// remembered on the *previous* frame: the box is drawn short on the first frame and the content
/// spills past its edge. A `Panel` takes the rect up front and draws in the same frame, so the
/// content can never outgrow the box. Callers come back through `ui.space(GAP)`.
fn block(ui: &mut Ui, title: &str, note: &str, height: f32, f: impl FnOnce(&mut Ui)) {
    let at = Rect::from_min_size(ui.next_pos(), vec2(ui.available_width(), height));
    Panel::new(("block", title), at).padding(18.0).show(ui.ctx, |ui| {
        ui.styled_text(title, TextStyle::new(11.0).weight(Weight::Semibold), Color::white(0.62));
        if !note.is_empty() {
            ui.styled_text(note, TextStyle::new(11.0), Color::white(0.42));
        }
        ui.space(6.0);
        f(ui);
        // The panel clips to its rect, so anything past the reserved height is silently lost rather
        // than spilling. Keep these heights honest when editing the rows inside a block.
        debug_assert!(
            ui.max_rect.height() >= height - 36.0,
            "block `{title}` reserved {height} but lay out more than that",
        );
    });
    ui.space(height);
}

/// Home: the wordmark, what this start will be, the buttons, and the rail of launch settings.
pub fn play(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    let left = body.width() - RAIL - GAP;
    let (hero, rail) = split(body, left);

    // The hero and the rail share the top of the page; the cards run under both.
    let cards_top = body.bottom() - CARD;
    let top_h = (cards_top - GAP - body.top()).max(0.0);
    let rail_rect = Rect::from_min_size(rail.min, vec2(RAIL, top_h));

    // The hero group starts well below the bar, as the old launcher drops it (`ui.add_space(150.0)`). It rides
    // its own region, so the space genuinely reserves height instead of being skipped by the clip.
    const DROP: f32 = 196.0;
    let hero_rect = Rect::from_min_size(vec2(hero.min.x, hero.min.y + DROP), vec2(left, (top_h - DROP).max(0.0)));

    region(ctx, "hero", hero_rect, |ui| {
        // A slow ambient bloom behind the wordmark so the hero feels lit from within.
        if let Some(glow) = app.glow() {
            let time = ui.ctx.time as f32;
            let pulse = fx::pulse(time, 0.75, 0.0);
            let mut p = ui.painter();
            fx::glow(
                &mut p,
                glow,
                vec2(hero_rect.min.x + 220.0, hero_rect.min.y + 178.0),
                vec2(560.0, 300.0),
                Color::rgba(1.0, 0.32, 0.62, 0.11 + 0.05 * pulse),
            );
            fx::glow(
                &mut p,
                glow,
                vec2(hero_rect.min.x + 330.0, hero_rect.min.y + 262.0),
                vec2(380.0, 190.0),
                Color::rgba(1.0, 0.60, 0.44, 0.06 + 0.03 * pulse),
            );
        }
        if let Some(wordmark) = app.wordmark() {
            let height = 160.0;
            let width = height * 1200.0 / 657.0;
            ui.image(wordmark, vec2(width, height), 0.0);
        } else {
            ui.heading("VICTORIA");
        }
        // The old launcher rules the wordmark off from the text under it. It also keeps the fine print
        // legible over the bright building tops behind it.
        ui.space(12.0);
        ui.separator();
        ui.space(6.0);

        // The quiet line of facts, then the eyebrow, stacked under the logo.
        let seconds = app.activity.seconds();
        let last = app.activity.last_started().map_or("never".to_string(), |at| {
            chrono::DateTime::from_timestamp(at as i64, 0)
                .map(|t| t.with_timezone(&chrono::Local).format("%b %e, %H:%M").to_string())
                .unwrap_or_default()
        });
        let saved = app
            .saves
            .as_deref()
            .and_then(|rows| rows.iter().max_by_key(|c| c.modified))
            .map_or("none".to_string(), |c| saves::time_text(c.modified));
        ui.styled_text(
            &format!(
                "Last played {last}  -  Launcher playtime {}h {:02}m  -  Saved {saved}",
                seconds / 3600,
                (seconds % 3600) / 60,
            ),
            TextStyle::new(11.5),
            Color::white(0.46),
        );
        ui.space(6.0);
        ui.styled_text(
            &format!(
                "{} - SINGLE-PLAYER CAMPAIGN",
                if app.settings.series_s { "LEONIDA STATE - XBOX SERIES S" } else { "LEONIDA STATE - XBOX SERIES X" },
            ),
            TextStyle::new(11.0).weight(Weight::Semibold),
            Color::white(0.66),
        );
        ui.space(18.0);

        // Three pills: launch, resume the newest save, or open the settings.
        ui.horizontal(|ui| {
            // STOP is for the game: the launch's script can end while the title it started runs on. It goes up as
            // soon as this launcher has a launch of its own, so a cold pipeline cache is a STOP with "Preparing
            // pipelines" under it rather than a LAUNCH STORY that looks like it did nothing.
            if app.game_up() {
                if ui.add(Button::new("STOP").icon(Icon::Pause).tinted(Color::RED)).clicked() {
                    app.pending = Some(Pending::stop());
                    app.asking = true;
                }
            } else if ui.add(Button::new("LAUNCH STORY").icon(Icon::Play).prominent()).clicked() {
                app.start_play(false);
            }
            let has_save = app.saves.as_deref().is_some_and(|rows| !rows.is_empty());
            if ui.add_enabled(has_save, |ui| ui.add(Button::new("RESUME LAST SAVE"))).clicked() {
                app.page = Page::Saves;
            }
            if ui.add(Button::new("OPTIONS").icon(Icon::Gear)).clicked() {
                app.page = Page::Settings;
            }
        });

        ui.space(12.0);
        // What the launcher is doing, in one line: the state of the job, or what it is waiting for.
        let has_exe = settings::game_exe_present(&app.settings.game_dir);
        let running = app.game_up();
        let (line, tone) = if !has_exe {
            (
                format!("Choose the game folder: {EXPECTED_EXE} is not there"),
                theme::WARN,
            )
        } else if running {
            (app.state.clone(), theme::PINK)
        } else {
            ("Ready to play".to_string(), Color::from_hsv(145.0, 0.55, 0.95))
        };
        let time = ui.ctx.time as f32;
        status_pill(ui, &line, tone, app.glow(), time);
        if let Some(note) = app.note() {
            ui.caption(note);
        }
    });

    // The right rail is one rounded glass box, the same panel as the cards along the bottom, holding the
    // story progression, the save slots and, at its foot, the output window.
    Panel::new("rail panel", rail_rect).padding(18.0).show(ctx, |ui| {
        // Story progression. The save format keeps no readable chapter or completion count, so the
        // steps list what this launcher can actually see: the profile, and which containers exist.
        // Wiring in real chapter names is a data question, not a layout one.
        if app.saves.is_none() {
            app.saves = Some(saves::scan(&saves::saves_root(&app.settings.data_root())));
        }
        let rows = app.saves.as_deref().unwrap_or(&[]);
        let has = |prefix: &str| rows.iter().any(|c| c.folder.starts_with(prefix));

        let small = TextStyle::new(11.0).weight(Weight::Semibold);
        ui.styled_text("STORY PROGRESSION", small.clone(), Color::white(0.66));
        ui.space(6.0);

        let steps = [
            ("Profile created", has("Player~")),
            ("Progress saved", has("SARC0001~") || has("SARC0015~")),
            ("Settings profile saved", has("SettingsProfileSettings~")),
        ];
        for (i, (label, done)) in steps.iter().enumerate() {
            let row = ui.allocate(vec2(ui.available_width(), 18.0));
            ui.in_rect(("step", i), row, |ui| {
                // The dot; the line below it ties this step to the next, as the reference does.
                // Labels are placed at a fixed offset so they share one baseline column.
                let dot = ui.allocate(vec2(18.0, 18.0));
                let fill = if *done { Color::white(0.92) } else { Color::white(0.18) };
                ui.painter().fill(Rect::from_center_size(dot.center(), vec2(8.0, 8.0)), 4.0, fill);
                if i + 1 < steps.len() {
                    let line = Rect::from_min_size(vec2(dot.center().x - 0.5, dot.center().y + 5.0), vec2(1.0, 18.0));
                    ui.painter().fill(line, 0.0, Color::white(0.14));
                }
                let colour = if *done { Color::white(0.86) } else { Color::white(0.42) };
                let text = Rect::from_min_size(
                    vec2(row.min.x + 29.0, row.center().y - 9.0),
                    vec2((row.width() - 29.0).max(0.0), 18.0),
                );
                ui.in_rect(("label", i), text, |ui| {
                    ui.styled_text(label, TextStyle::new(12.0), colour);
                });
            });
        }

        ui.space(10.0);
        ui.separator();
        ui.space(6.0);
        ui.styled_text("SAVE SLOTS", small.clone(), Color::white(0.66));
        ui.space(2.0);
        if rows.is_empty() {
            ui.caption("No saves found");
        }
        for container in rows.iter().take(2) {
            ui.caption(&container.display);
            ui.caption(&saves::size_text(container.size));
        }
        ui.space(4.0);
        if ui.add(Button::new("Open saves").small()).clicked() {
            app.page = Page::Saves;
        }

        // The output window: what the scripts and the runtime have said, newest kept in view. It takes
        // whatever height the panel has left, so the box reaches the same bottom as the cards.
        ui.space(12.0);
        ui.separator();
        ui.space(6.0);
        ui.styled_text("OUTPUT", small, Color::white(0.66));
        ui.space(4.0);
        let room = ui.available_height().max(48.0);
        ScrollArea::new().id("rail-output").height(room).fade(10.0, 10.0).stick_bottom().show(ui, |ui| {
            if app.log.is_empty() {
                ui.caption("Nothing yet. Press LAUNCH STORY.");
            }
            for line in &app.log {
                let st = TextStyle::new(10.5).mono();
                ui.styled_text(line, st, Color::white(0.70));
            }
        });
    });

    // The three cards along the bottom, sharing the width between them. Each carries an emblem tile
    // on the left, as the reference's cards do, then a small heading and its one line of substance.
    let card_w = (body.width() - GAP * 2.0) / 3.0;
    let small = TextStyle::new(10.5).weight(Weight::Semibold);
    let cards: [(&str, Icon, String, Page); 3] = [
        ("RESUME STORY", Icon::Play, resume_text(app), Page::Saves),
        ("MODS", Icon::Layers, mods_text(app), Page::Mods),
        ("TOOLS", Icon::Gear, "Diagnostics, OptiScaler and the logs folder.".to_string(), Page::Tools),
    ];
    let glow = app.glow();
    let mut x = body.left();
    // Laid out by hand instead of stacked in the panel: a card has a fixed height, and its content
    // has to end inside it rather than push past the edge.
    for (title, icon, text, page) in cards {
        let rect = Rect::from_min_size(vec2(x, cards_top), vec2(card_w, CARD));
        let inner = rect.shrink(18.0);
        Panel::new(("card", title), rect).padding(0.0).show(ctx, |ui| {
            let hovered = ui.ctx.input.pointer.is_some_and(|p| rect.contains(p));
            let hover = ui.ctx.animate_bool(ui.make_id("card-hover"), hovered, Tuning::SNAP);
            let accent = ui.ctx.theme.accent;
            let time = ui.ctx.time as f32;
            let pulse = fx::pulse(time, 1.7, 0.0);
            if let Some(g) = glow {
                let mut p = ui.painter();
                fx::glow(
                    &mut p,
                    g,
                    vec2(inner.min.x + 20.0, inner.min.y + 20.0),
                    vec2(84.0 + 20.0 * hover, 84.0 + 20.0 * hover),
                    accent.alpha(0.07 + 0.05 * pulse + 0.22 * hover),
                );
            }
            let tile = Rect::from_min_size(inner.min, vec2(40.0, 40.0));
            ui.in_rect("tile", tile, |ui| {
                let base = Color::white(0.10).lerp(Color::rgba(1.0, 0.32, 0.62, 0.26), hover);
                ui.painter().fill(tile, 12.0, base);
                if hover > 0.01 {
                    ui.painter().stroke(tile, 12.0, 1.0, accent.alpha(0.42 * hover));
                }
                ui.painter().icon(tile.center(), 19.0, icon, Color::white(0.82 + 0.14 * hover));
            });

            // The title sits level with the tile's middle, the line of substance under it.
            let head = Rect::from_min_size(vec2(inner.min.x + 52.0, tile.center().y - 8.0), vec2(inner.width() - 52.0, 16.0));
            ui.in_rect("head", head, |ui| {
                ui.styled_text(title, small.clone(), Color::white(0.62));
            });
            let body = Rect::from_min_size(vec2(inner.min.x, tile.max.y + 12.0), vec2(inner.width(), 20.0));
            ui.in_rect("body", body, |ui| {
                ui.styled_text(&text, TextStyle::new(12.5), Color::white(0.90));
            });

            let action = Rect::from_min_size(
                vec2(inner.min.x, inner.max.y - 26.0),
                vec2(96.0, 26.0),
            );
            ui.in_rect("open", action, |ui| {
                if ui.add(Button::new("Open").small()).clicked() {
                    app.page = page;
                }
            });
        });
        x += card_w + GAP;
    }
}

fn profile_rows(app: &Launcher) -> [(&'static str, String); 6] {
    let s = &app.settings;
    [
        ("Console", if s.series_s { "Series S".into() } else { "Series X".into() }),
        ("Resolution", if s.resolution.is_empty() { "Native".into() } else { s.resolution.clone() }),
        ("Upscaling", s.runtime_value_for("upscaler").filter(|v| !v.is_empty()).unwrap_or_else(|| if s.dlss { "DLSS".into() } else { "Off".into() })),
        ("Frame generation", s.runtime_value_for("frame_generation").filter(|v| !v.is_empty()).unwrap_or_else(|| format!("x{}", s.frame_gen.max(0)))),
        ("Frame rate", if s.runtime_value_for("frame_rate").is_some() { s.runtime_value_for("frame_rate").unwrap() } else { "Game default".into() }),
        ("Pipeline preload", if s.precompile { "On".into() } else { "Off".into() }),
    ]
}

fn resume_text(app: &Launcher) -> String {
    match app.saves.as_deref().and_then(|rows| rows.first()) {
        Some(c) => format!("{}  -  {}", c.display, saves::time_text(c.modified)),
        None => "No local profile found".to_string(),
    }
}

fn mods_text(app: &Launcher) -> String {
    let dir = settings::mods_dir_of(&app.settings, &app.repo);
    let (rows, _) = mods::list(&dir);
    let custom = if app.settings.mods_dir.trim().is_empty() { None } else { Some(dir.as_path()) };
    let native = mods::scan_native(&app.repo, custom);
    let native_on = native.mods.iter().filter(|m| m.enabled && !m.shadowed).count();
    let vise_on = mods::scan_vise(&app.repo)
        .filter(|v| v.enabled())
        .map(|v| {
            v.plugins.iter().filter(|i| i.enabled).count()
                + v.scripts.iter().filter(|i| i.enabled).count()
        })
        .unwrap_or(0);
    if vise_on > 0 {
        format!("{native_on} native, {vise_on} VISE, {} Lua mods", rows.len())
    } else {
        format!("{native_on} native, {} Lua mods", rows.len())
    }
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
    let console = if s.series_s { "SERIES S" } else { "SERIES X" };
    let upscaler = s
        .runtime_value_for("upscaler")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| if s.dlss { "DLSS".into() } else { "AUTO".into() });
    let frame_gen = s
        .runtime_value_for("frame_generation")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| format!("X{}", s.frame_gen.max(0)));
    let reflex = s
        .runtime_value_for("reflex")
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "AUTO".into());
    ui.horizontal_with_gap(8.0, |ui| {
        summary_chip(ui, console, glow, Color::from_hsv(330.0, 0.55, 0.98), time);
        summary_chip(ui, &format!("UPSCALER {upscaler}"), glow, Color::rgb(0.62, 0.78, 1.0), time);
        summary_chip(ui, &format!("FRAME GEN {frame_gen}"), glow, Color::rgb(1.0, 0.72, 0.52), time);
        summary_chip(ui, &format!("REFLEX {reflex}"), glow, Color::from_hsv(145.0, 0.55, 0.95), time);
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
        p.icon(icon_c, 14.0, Icon::Layers, if selected { Color::WHITE } else { Color::white(0.62) });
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

fn console_profile_block(ui: &mut Ui, series_s: &mut bool, glow: Option<ImageId>) {
    ui.styled_text(
        "CONSOLE PROFILE",
        TextStyle::new(10.0).weight(Weight::Semibold),
        Color::white(0.52),
    );
    ui.styled_text(
        "Series S uses less memory. Both run the same game.",
        TextStyle::new(10.5),
        Color::white(0.42),
    );
    ui.space(8.0);
    let gap = 10.0;
    let row_w = ui.available_width();
    let tile_w = ((row_w - gap) * 0.5).max(120.0);
    let row = ui.allocate(vec2(row_w, 74.0));
    let left = Rect::from_min_size(row.min, vec2(tile_w, 74.0));
    let right = Rect::from_min_size(vec2(row.min.x + tile_w + gap, row.min.y), vec2(tile_w, 74.0));
    let mut chosen_s = *series_s;
    if console_tile(ui, left, "SERIES S", "Less memory", chosen_s, glow) {
        chosen_s = true;
    }
    if console_tile(ui, right, "SERIES X", "Full fidelity", !chosen_s, glow) {
        chosen_s = false;
    }
    *series_s = chosen_s;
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

/// Settings: every preference the launcher keeps, grouped into cards with a sticky save bar.
pub fn settings(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    let material = ctx.theme.thick;
    let glow = app.glow();
    let note = app.note().map(str::to_string);
    let bottom_note = note.clone();
    region(ctx, "settings", body, |ui| {
        let time = ui.ctx.time as f32;
        let mut save_hero = false;

        // Sticky summary hero: always visible no matter how far down the runtime options you are.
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
                ui.heading("Settings");
                ui.secondary("Tune the launcher, your profile and the runtime's in-game options. F10 changes the same options while playing.");
                ui.space(4.0);
                if left_w > 520.0 {
                    settings_summary_chips(ui, &app.settings, glow, time);
                } else {
                    let s = &app.settings;
                    let text = format!(
                        "{}  ·  {}  ·  FG {}  ·  Reflex {}",
                        if s.series_s { "Series S" } else { "Series X" },
                        s.runtime_value_for("upscaler").unwrap_or_else(|| if s.dlss { "DLSS".into() } else { "Auto".into() }),
                        s.runtime_value_for("frame_generation").unwrap_or_else(|| format!("x{}", s.frame_gen.max(0))),
                        s.runtime_value_for("reflex").unwrap_or_else(|| "Auto".into()),
                    );
                    ui.styled_text(&text, TextStyle::new(10.5).weight(Weight::Semibold), Color::white(0.66));
                }
            });
            ui.in_rect("settings-hero-right", right_rect, |ui| {
                ui.horizontal_right(|ui| {
                    if ui.add(Button::new("Save settings").icon(Icon::Check).prominent().width(168.0)).clicked() {
                        save_hero = true;
                    }
                });
                ui.space(6.0);
                ui.horizontal_right(|ui| {
                    let (line, tone) = match &note {
                        Some(n) => (n.clone(), Color::from_hsv(145.0, 0.50, 0.95)),
                        None => ("Changes preview live".to_string(), Color::rgba(1.0, 0.62, 0.78, 0.92)),
                    };
                    status_pill(ui, &line, tone, glow, time);
                });
            });
        });
        if save_hero {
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
                            "GAME & CONSOLE",
                            "Where the game lives and which console profile it loads.",
                            Color::rgb(1.0, 0.38, 0.68),
                            glow,
                            None,
                        );
                        let width = ui.available_width();
                        let gap = 28.0;
                        if width >= 660.0 {
                            let col_w = (width - gap) * 0.5;
                            let game_dir = &mut s.game_dir;
                            let series_s = &mut s.series_s;
                            let row = ui.allocate(vec2(width, 178.0));
                            let left_rect = Rect::from_min_size(row.min, vec2(col_w, 178.0));
                            let right_rect = Rect::from_min_size(vec2(row.min.x + col_w + gap, row.min.y), vec2(col_w, 178.0));
                            ui.in_rect("game-console-left", left_rect, |ui| game_folder_block(ui, game_dir, glow));
                            ui.in_rect("game-console-right", right_rect, |ui| console_profile_block(ui, series_s, glow));
                        } else {
                            game_folder_block(ui, &mut s.game_dir, glow);
                            ui.space(14.0);
                            console_profile_block(ui, &mut s.series_s, glow);
                        }
                    });

                    ui.space(GAP);
                    ui.glass_panel(material, |ui| {
                        section_header(
                            ui,
                            Icon::Flash,
                            "STARTUP & PIPELINES",
                            "How Victoria prepares the runtime before the story starts.",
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
                            let workers = &mut s.use_eight_pipeline_workers;
                            let skip_intro = &mut s.skip_intro;
                            ui.in_rect("startup-left", left_rect, |ui| {
                                ui.checkbox(precompile, "Warm pipelines before play");
                                ui.caption("Compiles graphics pipelines up front so the opening minutes do not hitch.");
                                ui.space(8.0);
                                ui.checkbox(workers, "Use 8 pipeline workers (32 GB RAM)");
                                ui.caption("Splits pipeline compilation across more threads. Needs 32 GB of memory.");
                            });
                            ui.in_rect("startup-right", right_rect, |ui| {
                                ui.checkbox(skip_intro, "Skip the intro video");
                                ui.caption("Starts straight into the story and skips the game's opening sequence.");
                                ui.space(12.0);
                                status_pill(
                                    ui,
                                    if *precompile { "PIPELINES PREWARMED" } else { "COLD PIPELINE START" },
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
                            ui.caption("Compiles graphics pipelines up front so the opening minutes do not hitch.");
                            ui.checkbox(&mut s.use_eight_pipeline_workers, "Use 8 pipeline workers (32 GB RAM)");
                            ui.caption("Splits pipeline compilation across more threads. Needs 32 GB of memory.");
                            ui.checkbox(&mut s.skip_intro, "Skip the intro video");
                            ui.caption("Starts straight into the story and skips the game's opening sequence.");
                        }
                    });

                    ui.space(GAP);
                    ui.glass_panel(material, |ui| {
                        let reset = section_header(
                            ui,
                            Icon::Sliders,
                            "RUNTIME A/B (TEMPORARY)",
                            "Temporary A/B switches. Each one sets a runtime environment variable for the next launch only, so in-game settings and F10 stay untouched. Press F9 in game for raw FPS; turn a switch off, save and relaunch to compare.",
                            Color::rgb(0.64, 0.92, 0.72),
                            glow,
                            Some("Turn all on"),
                        );
                        if reset {
                            s.ab_alias_share = true;
                            s.ab_pack_copies = true;
                            s.ab_kept_mips = true;
                            s.ab_driver_cache_trim = true;
                            s.ab_record_priority = true;
                        }
                        let width = ui.available_width();
                        let gap = 28.0;
                        if width >= 620.0 {
                            let col_w = (width - gap) * 0.5;
                            let row = ui.allocate(vec2(width, 206.0));
                            let left_rect = Rect::from_min_size(row.min, vec2(col_w, 206.0));
                            let right_rect = Rect::from_min_size(vec2(row.min.x + col_w + gap, row.min.y), vec2(col_w, 206.0));
                            ui.in_rect("runtime-ab-left", left_rect, |ui| {
                                ui.checkbox(&mut s.ab_alias_share, "Alias share (saves VRAM)");
                                ui.caption("LARP_ALIAS_SHARE=1. Shares one image copy between views.");
                                ui.space(8.0);
                                ui.checkbox(&mut s.ab_pack_copies, "Drop pack copies (saves RAM)");
                                ui.caption("LARP_PACK_COPIES=1. Keeps one copy of packed shaders.");
                                ui.space(8.0);
                                ui.checkbox(&mut s.ab_kept_mips, "Mip cache 256 MB (saves VRAM)");
                                ui.caption("LARP_KEPT_MIPS_MB=256. Lower than the default cache.");
                            });
                            ui.in_rect("runtime-ab-right", right_rect, |ui| {
                                ui.checkbox(&mut s.ab_driver_cache_trim, "Trim driver cache (saves RAM)");
                                ui.caption("LARP_DRIVER_CACHE_TRIM=1. Trims mapped NVIDIA DXCache pages out of RAM.");
                                ui.space(8.0);
                                ui.checkbox(&mut s.ab_record_priority, "Recording thread priority A/B (CPU)");
                                ui.caption("LARP_OPT_RECORD_PRIORITY=ab. Raises recording thread priority on alternating log lines.");
                            });
                        } else {
                            ui.checkbox(&mut s.ab_alias_share, "Alias share (saves VRAM)");
                            ui.caption("LARP_ALIAS_SHARE=1. Shares one image copy between views.");
                            ui.checkbox(&mut s.ab_pack_copies, "Drop pack copies (saves RAM)");
                            ui.caption("LARP_PACK_COPIES=1. Keeps one copy of packed shaders.");
                            ui.checkbox(&mut s.ab_kept_mips, "Mip cache 256 MB (saves VRAM)");
                            ui.caption("LARP_KEPT_MIPS_MB=256. Lower than the default cache.");
                            ui.checkbox(&mut s.ab_driver_cache_trim, "Trim driver cache (saves RAM)");
                            ui.caption("LARP_DRIVER_CACHE_TRIM=1. Trims mapped NVIDIA DXCache pages out of RAM.");
                            ui.checkbox(&mut s.ab_record_priority, "Recording thread priority A/B (CPU)");
                            ui.caption("LARP_OPT_RECORD_PRIORITY=ab. Raises recording thread priority on alternating log lines.");
                        }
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

                    ui.space(GAP);
                    runtime_settings_panel(ui, material, &mut app.settings, glow);
                }
                ui.space(GAP);
                ui.horizontal(|ui| {
                    if ui.add(Button::new("Save settings").icon(Icon::Check).prominent().width(174.0)).clicked() {
                        save_bottom = true;
                    }
                    if let Some(n) = &bottom_note {
                        ui.caption(n);
                    } else {
                        ui.caption("Changes preview live. Save writes the launcher and runtime settings.");
                    }
                });
                if save_bottom {
                    app.save();
                }
            });
    });
}

/// The same options the game's F10 menu offers, written to the runtime's settings files when
/// Save is pressed. Every row defaults to "Default" (the value the game itself has stored).
fn runtime_settings_panel(
    ui: &mut Ui,
    material: Material,
    s: &mut LauncherSettings,
    glow: Option<ImageId>,
) {
    let time = ui.ctx.time as f32;
    ui.glass_panel(material, |ui| {
        let reset = section_header(
            ui,
            Icon::Sliders,
            "IN-GAME SETTINGS (F10)",
            "The same options as the F10 menu in game. Leave a row on Default to keep the game's saved value; Save writes settings.ini and menu_style.ini for the next launch.",
            Color::rgb(0.64, 0.72, 1.0),
            glow,
            Some("Reset F10 settings"),
        );
        if reset {
            s.runtime = settings::RuntimeSettings::default();
        }
        let sections: &[(&str, &[&str])] = &[
            ("PICTURE", &[
                "frame_rate", "upscaler", "upscaler_mode", "upscaler_sharpening", "ray_reconstruction",
                "frame_generation", "frame_generator", "fg_backend", "mfg_unlocker", "reflex", "antilag2",
                "texture_detail", "draw_scale", "nvapi_cvv", "exposure", "hdr", "hdr_paper_white",
                "hdr_peak_nits", "hud_placement", "hud_scale", "first_person_on_foot",
                "first_person_vehicle", "fov_third_on_foot", "fov_third_vehicle", "fov_first_on_foot",
                "fov_first_vehicle", "vignette", "film_grain", "lens_flares", "weather_fix",
                "scaling_mode", "taa", "motion_blur", "motion_blur_limit", "motion_blur_scale",
                "gamma", "sync_interval",
            ]),
            ("DISPLAY AND HUD", &[
                "display_mode", "stretch", "runtime_resolution", "runtime_language", "stream_budget",
                "card_budget", "perf_overlay", "advisor", "panel_scale", "panel_corner",
                "panel_opacity", "panel_color", "panel_small_detail",
            ]),
            ("CONTROLS", &[
                "controls", "prompts", "ds_triggers", "ds_trigger_strength", "ds_lightbar",
                "ds_haptics", "haptics_gain", "sensitivity", "invert_y", "wheel_invert",
                "vehicle_auto_center",
            ]),
            ("QUALITY", &[
                "graphics_quality_preset", "directional_shadow_quality", "global_illumination_quality",
                "lighting_quality", "local_shadow_quality", "mirror_quality", "particle_quality",
                "reflection_quality", "subsurface_scatter_quality", "tessellation", "texture_quality",
                "volumetrics_quality", "water_quality", "async_compute_enabled", "alpha_transmission",
                "bvh_quality", "damage_models_enabled", "decal_quality", "decoration_texture_shift",
                "deepsurface_quality", "directional_screen_space_shadow_quality", "fur_display_quality",
                "hair_gpu_memory_budget", "hair_simulation_quality", "grass_lod", "object_detail_distance",
                "texture_distance_all", "texture_distance_high_mat", "texture_distance_medium_mat",
                "texture_distance_low_mat", "texture_distance_buildings", "texture_distance_objects",
                "texture_distance_hd_models", "texture_distance_lone_hd", "texture_distance_distant",
                "texture_distance_far_1", "texture_distance_far_2", "texture_distance_far_3",
                "texture_distance_far_4", "small_cull_threshold", "texture_upgrades_a_frame",
                "texture_streaming_quality", "lens_flares_screen_res_div_exponent", "people_texture_limit",
                "people_props_texture_limit", "pom_quality", "rt_directional_shadows", "rt_local_shadows",
                "rt_lod_light_shadows", "rt_dynamic_shadows", "shadow_alpha_shadow_quality",
                "shadow_alpha_tinted_shadows", "shadow_grass_shadows", "shadow_long_shadows",
                "shadow_particle_shadows", "shadow_soft_shadows", "sharpen_intensity",
                "ssro_sample_count", "transfer_queues_enabled", "tree_quality",
                "tree_tessellation_enabled", "imposter_quality", "vehicle_lod_bias",
                "vehicle_texture_limit", "vehicle_hd_count", "volumetrics_lighting_quality",
                "volumetrics_raymarch_resolution_unclamped", "water_lighting_quality",
                "water_reflection_res_x", "water_reflection_res_y", "water_reflection_ssr",
                "water_simulation_quality", "water_surface_wave_sim_quality",
                "water_tessellation_quality", "weapon_texture_limit", "world_height_shadow_quality",
                "map_msaa", "vrs_enabled", "timecycle_quality", "texture_level_bias",
            ]),
        ];
        for (title, keys) in sections {
            let overrides = keys
                .iter()
                .filter(|k| s.runtime.value(k).is_some_and(|v| !v.trim().is_empty()))
                .count();
            section_strip(ui, title, overrides, glow, time);
            runtime_grid(ui, keys, s, glow, time);
            ui.space(8.0);
        }
    });
}

fn section_strip(ui: &mut Ui, title: &str, overrides: usize, glow: Option<ImageId>, time: f32) {
    let width = ui.available_width();
    let rect = ui.allocate(vec2(width, 26.0));
    let title_layout = ui.layout_text(title, &TextStyle::new(10.0).weight(Weight::Semibold));
    let count_text = if overrides == 0 {
        "ALL DEFAULT".to_string()
    } else {
        format!("{overrides} CUSTOM")
    };
    let count_layout = ui.layout_text(&count_text, &TextStyle::new(9.5).weight(Weight::Semibold));
    let custom = overrides > 0;
    let tone = if custom { Color::rgb(1.0, 0.68, 0.82) } else { Color::white(0.44) };
    let pulse = fx::pulse(time, 1.8, 0.0);
    let mut p = ui.painter();
    p.fill(rect, Corner::Radius(8.0), Color::white(0.045));
    p.fill(
        Rect::from_min_size(rect.min, vec2(3.0, rect.height())),
        Corner::Radius(1.5),
        if custom { Color::rgba(1.0, 0.38, 0.68, 0.88) } else { Color::white(0.20) },
    );
    if custom {
        if let Some(g) = glow {
            fx::glow(
                &mut p,
                g,
                vec2(rect.max.x - 24.0, rect.center().y),
                Vec2::splat(38.0),
                Color::rgba(1.0, 0.38, 0.68, 0.18 + 0.06 * pulse),
            );
        }
    }
    p.text(
        vec2(rect.min.x + 12.0, rect.center().y - title_layout.size.y * 0.5),
        &title_layout,
        Color::white(0.82),
    );
    p.text(
        vec2(rect.max.x - 12.0 - count_layout.size.x, rect.center().y - count_layout.size.y * 0.5),
        &count_layout,
        tone,
    );
    ui.space(4.0);
}

fn runtime_grid(
    ui: &mut Ui,
    keys: &[&str],
    s: &mut LauncherSettings,
    glow: Option<ImageId>,
    time: f32,
) {
    let avail = ui.available_width();
    let cols: usize = if avail >= 1120.0 {
        4
    } else if avail >= 840.0 {
        3
    } else if avail >= 560.0 {
        2
    } else {
        1
    };
    let gap = 16.0;
    let col_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).max(130.0);
    let keys: Vec<&str> = keys
        .iter()
        .copied()
        .filter(|k| settings::runtime_choices(k).len() > 1)
        .collect();
    if keys.is_empty() {
        return;
    }
    let row_h = 82.0;
    let rows = keys.len().div_ceil(cols);
    let grid = ui.allocate(vec2(avail, rows as f32 * row_h));
    for (r, chunk) in keys.chunks(cols).enumerate() {
        for (c, key) in chunk.iter().enumerate() {
            let rect = Rect::from_min_size(
                vec2(grid.min.x + c as f32 * (col_w + gap), grid.min.y + r as f32 * row_h),
                vec2(col_w, row_h),
            );
            let cell_id = Id::new(("rt-cell", *key));
            ui.interact(cell_id, rect, Sense::Hover);
            let hovered = ui.ctx.input.pointer.is_some_and(|p| rect.contains(p));
            let hover = ui.ctx.animate_bool(ui.make_id(cell_id), hovered, Tuning::SNAP);
            let custom = s.runtime.value(key).is_some_and(|v| !v.trim().is_empty());
            if let Some(g) = glow {
                let mut p = ui.painter();
                fx::glow(
                    &mut p,
                    g,
                    vec2(rect.min.x + 24.0, rect.min.y + 8.0),
                    vec2(col_w * 0.7, 52.0),
                    if custom {
                        Color::rgba(1.0, 0.38, 0.68, 0.08 + 0.05 * fx::pulse(time, 1.6, 0.0))
                    } else {
                        Color::rgba(0.65, 0.55, 1.0, 0.03 + 0.05 * hover)
                    },
                );
            }
            ui.in_rect(("rt", *key), rect, |ui| {
                ui.space(8.0);
                let label_layout = ui.layout_text(
                    runtime_label(key),
                    &TextStyle::new(10.5).weight(Weight::Semibold).wrap(col_w - 12.0),
                );
                let label_rect = ui.allocate(vec2(col_w, 18.0));
                let mut p = ui.painter();
                if custom {
                    p.fill(
                        Rect::from_center_size(vec2(label_rect.min.x + 4.0, label_rect.center().y), Vec2::splat(5.0)),
                        Corner::Radius(2.5),
                        Color::rgba(1.0, 0.42, 0.72, 0.72 + 0.28 * fx::pulse(time, 1.9, 0.0)),
                    );
                }
                p.text(
                    vec2(label_rect.min.x + 12.0, label_rect.center().y - label_layout.size.y * 0.5),
                    &label_layout,
                    if custom { Color::rgb(1.0, 0.76, 0.88) } else { Color::white(0.80) },
                );
                ui.space(8.0);
                runtime_row(ui, key, s, col_w);
            });
        }
    }
}

fn runtime_row(ui: &mut Ui, key: &str, s: &mut LauncherSettings, width: f32) {
    let choices = settings::runtime_choices(key);
    if choices.len() <= 1 {
        return;
    }
    let current = s.runtime.value(key).unwrap_or("").to_string();
    let custom = !current.is_empty();
    let mut selected = choices.iter().position(|c| *c == current).unwrap_or(0);
    let shown: Vec<&str> = choices.iter().map(|c| if c.is_empty() { "Default" } else { c }).collect();
    if ComboBox::new(&mut selected, &shown).width(width).show(ui) {
        let value = choices.get(selected).copied().unwrap_or("");
        if let Some(slot) = s.runtime.value_mut(key) {
            *slot = value.to_string();
        }
    }
}

fn runtime_label(key: &str) -> &'static str {
    match key {
        "frame_rate" => "Frame rate limit",
        "upscaler" => "Upscaler",
        "upscaler_mode" => "Upscaler quality",
        "upscaler_sharpening" => "Upscaler sharpening",
        "ray_reconstruction" => "Ray reconstruction",
        "frame_generation" => "Frame generation",
        "frame_generator" => "Frame generator",
        "fg_backend" => "Frame generation backend",
        "mfg_unlocker" => "MFG unlocker",
        "reflex" => "NVIDIA Reflex",
        "antilag2" => "AMD Anti-Lag 2",
        "texture_detail" => "Texture detail",
        "draw_scale" => "Render scale",
        "nvapi_cvv" => "NVIDIA CVV",
        "exposure" => "Exposure",
        "hdr" => "HDR",
        "hdr_paper_white" => "HDR paper white",
        "hdr_peak_nits" => "HDR peak brightness",
        "hud_placement" => "HUD placement",
        "hud_scale" => "HUD scale",
        "first_person_on_foot" => "First person on foot",
        "first_person_vehicle" => "First person in vehicle",
        "fov_third_on_foot" => "Third person FOV on foot",
        "fov_third_vehicle" => "Third person FOV in vehicle",
        "fov_first_on_foot" => "First person FOV on foot",
        "fov_first_vehicle" => "First person FOV in vehicle",
        "vignette" => "Vignette",
        "film_grain" => "Film grain",
        "lens_flares" => "Lens flares",
        "weather_fix" => "Weather fix",
        "scaling_mode" => "Scaling mode",
        "taa" => "TAA",
        "motion_blur" => "Motion blur",
        "motion_blur_limit" => "Motion blur limit",
        "motion_blur_scale" => "Motion blur strength",
        "gamma" => "Gamma",
        "sync_interval" => "Sync interval",
        "display_mode" => "Display mode",
        "stretch" => "Stretch",
        "runtime_resolution" => "Resolution",
        "runtime_language" => "Language",
        "stream_budget" => "Streaming budget (MB)",
        "card_budget" => "VRAM budget (MB)",
        "perf_overlay" => "Performance overlay",
        "advisor" => "Advisor",
        "panel_scale" => "Panel scale",
        "panel_corner" => "Panel corner",
        "panel_opacity" => "Panel opacity",
        "panel_color" => "Panel colour",
        "panel_small_detail" => "Panel small detail",
        "controls" => "Controls",
        "prompts" => "Button prompts",
        "ds_triggers" => "DualSense triggers",
        "ds_trigger_strength" => "Trigger strength",
        "ds_lightbar" => "Lightbar",
        "ds_haptics" => "DualSense haptics",
        "haptics_gain" => "Haptics gain",
        "sensitivity" => "Look sensitivity",
        "invert_y" => "Invert Y",
        "wheel_invert" => "Invert steering",
        "vehicle_auto_center" => "Vehicle auto centre",
        "graphics_quality_preset" => "Graphics preset",
        "directional_shadow_quality" => "Directional shadow quality",
        "global_illumination_quality" => "Global illumination",
        "lighting_quality" => "Lighting quality",
        "local_shadow_quality" => "Local shadow quality",
        "mirror_quality" => "Mirror quality",
        "particle_quality" => "Particle quality",
        "reflection_quality" => "Reflection quality",
        "subsurface_scatter_quality" => "Subsurface scattering",
        "tessellation" => "Tessellation",
        "texture_quality" => "Texture quality",
        "volumetrics_quality" => "Volumetrics quality",
        "water_quality" => "Water quality",
        "async_compute_enabled" => "Async compute",
        "alpha_transmission" => "Alpha transmission",
        "bvh_quality" => "BVH quality",
        "damage_models_enabled" => "Damage models",
        "decal_quality" => "Decal quality",
        "decoration_texture_shift" => "Decoration texture shift",
        "deepsurface_quality" => "Deep surface quality",
        "directional_screen_space_shadow_quality" => "Directional screen-space shadows",
        "fur_display_quality" => "Fur display quality",
        "hair_gpu_memory_budget" => "Hair GPU memory budget",
        "hair_simulation_quality" => "Hair simulation quality",
        "grass_lod" => "Grass LOD",
        "object_detail_distance" => "Object detail distance",
        "texture_distance_all" => "Texture distance (all)",
        "texture_distance_high_mat" => "Texture distance (high)",
        "texture_distance_medium_mat" => "Texture distance (medium)",
        "texture_distance_low_mat" => "Texture distance (low)",
        "texture_distance_buildings" => "Texture distance (buildings)",
        "texture_distance_objects" => "Texture distance (objects)",
        "texture_distance_hd_models" => "Texture distance (HD models)",
        "texture_distance_lone_hd" => "Texture distance (lone HD)",
        "texture_distance_distant" => "Texture distance (distant)",
        "texture_distance_far_1" => "Texture distance far 1",
        "texture_distance_far_2" => "Texture distance far 2",
        "texture_distance_far_3" => "Texture distance far 3",
        "texture_distance_far_4" => "Texture distance far 4",
        "small_cull_threshold" => "Small cull threshold",
        "texture_upgrades_a_frame" => "Texture upgrades per frame",
        "texture_streaming_quality" => "Texture streaming quality",
        "lens_flares_screen_res_div_exponent" => "Lens flare resolution",
        "people_texture_limit" => "People texture limit",
        "people_props_texture_limit" => "People props texture limit",
        "pom_quality" => "POM quality",
        "rt_directional_shadows" => "RT directional shadows",
        "rt_local_shadows" => "RT local shadows",
        "rt_lod_light_shadows" => "RT LOD light shadows",
        "rt_dynamic_shadows" => "RT dynamic shadows",
        "shadow_alpha_shadow_quality" => "Alpha shadow quality",
        "shadow_alpha_tinted_shadows" => "Tinted alpha shadows",
        "shadow_grass_shadows" => "Grass shadows",
        "shadow_long_shadows" => "Long shadows",
        "shadow_particle_shadows" => "Particle shadows",
        "shadow_soft_shadows" => "Soft shadows",
        "sharpen_intensity" => "Sharpen intensity",
        "ssro_sample_count" => "SSR sample count",
        "transfer_queues_enabled" => "Transfer queues",
        "tree_quality" => "Tree quality",
        "tree_tessellation_enabled" => "Tree tessellation",
        "imposter_quality" => "Imposter quality",
        "vehicle_lod_bias" => "Vehicle LOD bias",
        "vehicle_texture_limit" => "Vehicle texture limit",
        "vehicle_hd_count" => "Vehicle HD count",
        "volumetrics_lighting_quality" => "Volumetrics lighting quality",
        "volumetrics_raymarch_resolution_unclamped" => "Volumetrics raymarch unclamped",
        "water_lighting_quality" => "Water lighting quality",
        "water_reflection_res_x" => "Water reflection X",
        "water_reflection_res_y" => "Water reflection Y",
        "water_reflection_ssr" => "Water reflection SSR",
        "water_simulation_quality" => "Water simulation quality",
        "water_surface_wave_sim_quality" => "Water wave simulation",
        "water_tessellation_quality" => "Water tessellation",
        "weapon_texture_limit" => "Weapon texture limit",
        "world_height_shadow_quality" => "World height shadow quality",
        "map_msaa" => "Map MSAA",
        "vrs_enabled" => "Variable rate shading",
        "timecycle_quality" => "Timecycle quality",
        "texture_level_bias" => "Texture level bias",
        "desired_fps" => "Desired FPS",
        _ => "Setting",
    }
}

pub fn controls(_app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // `Panel::show` needs the context to itself, so this page is placed straight from `body`: a
    // region round the page would hold a borrow of `ctx` that the panels below cannot share.
    let layer = ctx.layer(Id::new("controls-layer"), Order::Content);
    let scroll = ctx.scroll_area(Id::new("controls-scroll"), body, layer);
    let mut ui = Ui::new(ctx, layer, Id::new("controls"), body);
    ui.cursor.y -= scroll.y;

    ui.heading("Controls");
    ui.secondary("Open F10, then Controls in game to edit your bindings. These are the defaults this launcher ships with.");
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
    let vise_dirs = mods::vise_install_dirs(&repo);
    let vise_ready = matches!(vise_dirs, Ok(Some(_)));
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
                    "Native DLL and ASI mods, VISE plugins and scripts, and Lua mods. \
                     Changes take effect the next time you launch.",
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
            let tabs = ["Overview", "Native", "VISE", "Lua", "Browse"];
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
                                } else if ui.add(Button::new("Open bin folder").small()).clicked() {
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
                                    &format!("Install VISE in {}. See the VISE tab for details.", repo.join("bin").display()),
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
                        ui.horizontal(|ui| {
                            if ui.add(Button::new("Browse mods").small()).clicked() {
                                app.mods_tab = 4;
                            }
                            if let Some(catalog) = &app.catalog {
                                ui.caption(&format!("{} catalogued mods", catalog.entries.len()));
                            }
                        });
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
                            "Native: enabled .dll and .asi files load from the custom mods folder (if set), then mods, bin/mods, and %LOCALAPPDATA%\\larp\\mods. A later duplicate of an enabled name is shadowed.",
                            "ViceHook: bundled as bin/mods/ViceHook.dll; enabled .asi files beside it load through ViceHook itself.",
                            "VISE: bundled in bin; plugins (.asi) and scripts (.luau) toggle in place, and VISE attaches through xinput1_4.dll in bin.",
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
                                "Runs from the runner's bin folder. VISE loads plugins (.asi) and scripts (.luau) when attached through xinput1_4.dll.",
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
                                "VISE-native .asi plugins and .luau scripts live here. ViceHook-API .asi plugins belong in bin/mods beside ViceHook.dll, which hosts them itself.",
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
                                    if ui.add(Button::new("Open bin folder").small()).clicked() {
                                        app.open_folder(v.dir.clone());
                                    }
                                });
                            } else if ui.add(Button::new("Open bin folder").small()).clicked() {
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
                                "VISE is not required for native DLL/ASI mods or Lua mods. To run VISE mods, install VISE beside the runner executable.",
                                Color::rgb(0.62, 0.78, 1.0),
                                glow,
                                None,
                            );
                            ui.styled_text(
                                &format!("Expected location: {}", repo.join("bin").join(mods::VISE_CORE).display()),
                                TextStyle::new(11.0).wrap(ui.available_width()),
                                Color::white(0.62),
                            );
                            ui.styled_text(
                                "VISE ships vise_core.dll, xinput1_4.dll, vise.ini, plugins/ and scripts/ in bin.",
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
                                if ui.add(Button::new("Open bin folder").small()).clicked() {
                                    app.open_folder(repo.join("bin"));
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
                                    "No Lua mods found. Add a folder with mod.json, or install one from Browse."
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
                ("VISE: install VISE in bin first; VISE manages its own plugins and scripts".to_string(), false)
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
    let root = saves::saves_root(&app.settings.data_root());
    let legacy = app.settings.data_root().join("data").join("7952987A");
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
        ui.secondary("The launcher reads the live LARP profile. The legacy tree is what Victoria used before, kept in case you still want to migrate from it.");
        ui.space(10.0);
        for (title, path) in [("LARP profile", &root), ("Legacy Victoria", &legacy)] {
            ui.styled_text(title, TextStyle::new(11.0).weight(Weight::Semibold), Color::white(0.70));
            ui.styled_text(&path.display().to_string(), TextStyle::new(10.5).mono(), Color::white(0.42));
            ui.space(10.0);
        }
    });

    // The buttons are not on glass, so they get their own small layout under the last panel.
    let layer = ctx.layer(Id::new("saves-buttons"), Order::Content);
    let mut ui = Ui::new(ctx, layer, Id::new("saves-buttons-row"), buttons_at);
    ui.horizontal(|ui| {
        if ui.add(Button::new("Open LARP profile")).clicked() {
            app.open_folder(settings::larp_data_root().join("7952987A"));
        }
        if ui.add(Button::new("Open legacy Victoria profile")).clicked() {
            app.open_folder(legacy.clone());
        }
    });
}

pub fn tools(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // Read before the region borrows ctx; see the note in `settings`.
    let material = ctx.theme.thick;
    region(ctx, "tools", body, |ui| {
        ScrollArea::new().id("tools-scroll").show(ui, |ui| {
        ui.heading("Tools");
        ui.secondary("Diagnostics and optional frame generation. Nothing here changes your game files.");
        ui.space(GAP);
        // Each action states what it does before you press it, rather than only inside its confirmation.
        ui.glass_panel(material, |ui| {
            ui.caption("OPTISCALER");
            ui.secondary("Restores or removes the bundled OptiScaler for the next launch. Your settings are kept either way.");
            ui.space(4.0);
            ui.horizontal(|ui| {
                for (tool, title, details) in [
                    (
                        "optiscaler_on",
                        "Enable OptiScaler",
                        "Restore the bundled OptiScaler for the next launch.",
                    ),
                    (
                        "optiscaler_off",
                        "Disable OptiScaler",
                        "Turn off Victoria's OptiScaler for the next launch and keep your settings.",
                    ),
                ] {
                    // Drawing inside the guard is what makes it grey out while a job runs.
                    if ui.add_enabled(!app.game_up(), |ui| ui.add(Button::new(title)).clicked()) {
                        app.pending = Some(Pending::new(title, details, "Continue", Action::Tool(tool)));
                        app.asking = true;
                    }
                }
            });
        });
        ui.space(GAP);
        ui.glass_panel(material, |ui| {
            ui.caption("DIAGNOSTICS");
            ui.secondary("Runs Victoria in diagnostic mode: it stays up, reports what the runtime says, and writes a log instead of launching into the game.");
            ui.space(4.0);
            if ui.add(Button::new("Run in diagnostic mode")).clicked() {
                app.pending = Some(Pending::diagnostic());
                app.asking = true;
            }
            ui.space(2.0);
            if ui.add(Button::new("Open logs folder")).clicked() {
                app.open_folder(settings::logs_dir());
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

pub fn about(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // As on Controls and Saves, the panels take the context to themselves, so the heading is
    // placed from `body` and the page `Ui` is given up before the boxes draw.
    let layer = ctx.layer(Id::new("about-layer"), Order::Content);
    let scroll = ctx.scroll_area(Id::new("about-scroll"), body, layer);
    let mut ui = Ui::new(ctx, layer, Id::new("about"), body);
    ui.cursor.y -= scroll.y;

    // The mark, as everywhere else it is drawn: an image on the page, not in a box.
    if let Some(glow) = app.glow() {
        let at = ui.next_pos();
        let pulse = fx::pulse(ui.ctx.time as f32, 0.9, 0.0);
        let mut p = ui.painter();
        fx::glow(
            &mut p,
            glow,
            vec2(at.x + 66.0, at.y + 38.0),
            vec2(230.0, 112.0),
            Color::rgba(1.0, 0.36, 0.66, 0.13 + 0.04 * pulse),
        );
    }
    if let Some(wordmark) = app.wordmark() {
        let height = 76.0;
        ui.image(wordmark, vec2(height * 1200.0 / 657.0, height), 0.0);
    } else {
        ui.heading("VICTORIA");
    }
    ui.space(12.0);
    ui.secondary("A Windows layer for the Xbox Series build of the game: it starts the title with LARP, keeps your settings between runs, and takes care of what the console did for you.");
    ui.space(GAP);

    // Everything here is read from the installed tree rather than asserted, so it cannot go stale.
    // BUILD.txt is written by the packaging step and only exists in an installed copy; this
    // launcher's own tree has none, so say that rather than print an invented version.
    let build = std::fs::read_to_string(app.repo.join("BUILD.txt")).unwrap_or_default();
    let line = |prefix: &str| build.lines().find(|l| l.starts_with(prefix)).map(|l| l[prefix.len()..].trim().to_string());
    let unattributed = || "no BUILD.txt in this folder".to_string();
    let rows: Vec<(&str, String)> = vec![
        ("Victoria source", line("Victoria source:").unwrap_or_else(unattributed)),
        ("LARP runtime", line("LARP runtime:").unwrap_or_else(unattributed)),
        ("Runtime source", line("LARP runtime source:").unwrap_or_else(unattributed)),
        ("Running from", app.repo.display().to_string()),
        ("Settings in", settings::config_path().display().to_string()),
    ];
    // Each build row is a single line, so the height is 36 px of padding, a 22 px caption, then
    // 22 px per row. Measured against the rendered page rather than guessed.
    let build_at = Rect::from_min_size(ui.next_pos(), vec2(body.width(), 36.0 + 22.0 + rows.len() as f32 * 22.0));
    // Credits wrap onto extra lines, so the box is measured generously: a 22 px caption, then room
    // for four entries of up to three wrapped lines each.
    let credits_at = Rect::from_min_size(
        build_at.min + vec2(0.0, build_at.height() + GAP),
        vec2(body.width(), 36.0 + 22.0 + 4.0 * 56.0),
    );
    let entries = cards::read_entries();
    let machine_at = Rect::from_min_size(
        credits_at.min + vec2(0.0, credits_at.height() + GAP),
        vec2(body.width(), 36.0 + 22.0 + entries.iter().take(2).count() as f32 * 48.0),
    );
    drop(ui);

    Panel::new("about build", build_at).padding(18.0).show(ctx, |ui| {
        ui.caption("BUILD");
        ui.space(4.0);
        for (title, detail) in rows {
            ui.horizontal(|ui| {
                ui.styled_text(title, TextStyle::new(11.0).weight(Weight::Semibold), Color::white(0.70));
                ui.styled_text(&detail, TextStyle::new(11.0).mono(), Color::white(0.44));
            });
        }
    });

    Panel::new("about credits", credits_at).padding(18.0).show(ctx, |ui| {
        ui.caption("CREDITS");
        ui.space(4.0);
        for (title, detail) in [
            ("Victoria", "GPL-3.0-or-later. The launcher and the runtime wrapper."),
            ("LARP", "Preview 8, used byte for byte. Not modified for this launcher."),
            ("Backdrop", "The sunset is drawn live by this launcher's vector scene (scene.rs), after the Miami Sunset photograph by Joe deSousa (CC0, Wikimedia Commons). The photo itself is no longer loaded at runtime."),
            ("Rust glass", "The liquid-glass material is rust-glass, MIT/Apache-2.0, kept as a local fork so the window can be driven from here."),
        ] {
            ui.styled_text(title, TextStyle::new(11.5).weight(Weight::Semibold), Color::white(0.86));
            ui.styled_text(detail, TextStyle::new(11.0), Color::white(0.44));
            ui.space(6.0);
        }
    });

    Panel::new("about machine", machine_at).padding(18.0).show(ctx, |ui| {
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
}

/// The preload inside the launcher: a live progress bar, an output window and a stop button.
pub fn preload_overlay(app: &mut Launcher, ctx: &mut Context) {
    let Some(preload) = app.preload.as_ref() else { return };
    let (made, total, percent, elapsed) = (
        preload.made,
        preload.total,
        preload.percent,
        preload.started.elapsed().as_secs(),
    );
    let lines_start = app.log.len().saturating_sub(260);
    let mut open = true;
    let mut stop = false;
    modal(ctx, Id::new("preload-progress"), &mut open, 820.0, |ui| {
        let small = TextStyle::new(10.5).weight(Weight::Semibold);
        ui.styled_text(
            "PRELOADING SHADERS AND PIPELINES",
            TextStyle::new(13.0).weight(Weight::Semibold),
            Color::white(0.92),
        );
        ui.space(4.0);
        ui.styled_text(
            "Shaders and pipelines are warming inside the launcher. The game window opens when this finishes.",
            TextStyle::new(11.5),
            Color::white(0.58),
        );
        ui.space(12.0);
        let (status, fraction) = if total > 0 {
            (
                format!("{made} of {total} pipelines ({percent}%)"),
                (made as f32 / total as f32).clamp(0.0, 1.0),
            )
        } else {
            ("Starting the runtime and reading the shader cache...".to_string(), 0.0)
        };
        ui.styled_text(&status, TextStyle::new(13.0).weight(Weight::Semibold), Color::white(0.90));
        ui.space(4.0);
        ui.add(ProgressBar::new(fraction).height(8.0));
        ui.space(6.0);
        ui.styled_text(
            &format!("Elapsed {}:{:02}", elapsed / 60, elapsed % 60),
            TextStyle::new(10.5),
            Color::white(0.46),
        );
        ui.space(12.0);
        ui.styled_text("OUTPUT", small, Color::white(0.62));
        ui.space(4.0);
        ScrollArea::new().id("preload-output").height(300.0).fade(10.0, 10.0).stick_bottom().show(ui, |ui| {
            if app.log.is_empty() {
                ui.caption("Waiting for output...");
            }
            for line in &app.log[lines_start..] {
                ui.styled_text(line, TextStyle::new(10.0).mono(), Color::white(0.70));
            }
        });
        ui.space(10.0);
        ui.horizontal(|ui| {
            if ui.add(Button::new("STOP PRELOAD").icon(Icon::Pause).tinted(Color::RED)).clicked() {
                stop = true;
            }
        });
    });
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
                Some(Action::Tool(name)) => {
                    if let Err(why) = app.run_tool(name) {
                        app.flash(why);
                    }
                }
                None => {}
            }
        }
        Some(0) | None => {}
        Some(_) => app.pending = None,
    }
}

/// Two columns, the left one `left` wide.
fn split(body: Rect, left: f32) -> (Rect, Rect) {
    (
        Rect::from_min_size(body.min, vec2(left, body.height())),
        Rect::from_min_size(vec2(body.left() + left + GAP, body.top()), vec2(RAIL, body.height())),
    )
}


