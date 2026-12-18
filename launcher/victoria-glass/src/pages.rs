// SPDX-License-Identifier: GPL-3.0-or-later

//! The seven pages, laid out as the reference: the hero column on the left, one tall rail down the
//! right, and the cards along the bottom.

use rust_glass::prelude::*;

use crate::app::{Action, CatalogState, Launcher, Page, Pending};
use crate::catalog::{self, Support};
use crate::settings::{self, EXPECTED_EXE};
use crate::{cards, mods, saves};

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
    const DROP: f32 = 148.0;
    let hero_rect = Rect::from_min_size(vec2(hero.min.x, hero.min.y + DROP), vec2(left, (top_h - DROP).max(0.0)));

    region(ctx, "hero", hero_rect, |ui| {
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
        let line = if settings::game_exe_present(&app.settings.game_dir) {
            if app.game_up() { app.state.clone() } else { "Ready".to_string() }
        } else {
            format!("Choose the game folder: {EXPECTED_EXE} is not there")
        };
        ui.caption(&line);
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
        ScrollArea::new().id("rail-output").height(room).fade(10.0, 10.0).show(ui, |ui| {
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
    let mut x = body.left();
    // Laid out by hand instead of stacked in the panel: a card has a fixed height, and its content
    // has to end inside it rather than push past the edge.
    for (title, icon, text, page) in cards {
        let rect = Rect::from_min_size(vec2(x, cards_top), vec2(card_w, CARD));
        let inner = rect.shrink(18.0);
        Panel::new(("card", title), rect).padding(0.0).show(ctx, |ui| {
            let tile = Rect::from_min_size(inner.min, vec2(40.0, 40.0));
            ui.in_rect("tile", tile, |ui| {
                ui.painter().fill(tile, 12.0, Color::white(0.10));
                ui.painter().icon(tile.center(), 19.0, icon, Color::white(0.80));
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

fn profile_rows(app: &Launcher) -> [(&'static str, String); 5] {
    let s = &app.settings;
    [
        ("Console", if s.series_s { "Series S".into() } else { "Series X".into() }),
        ("Resolution", if s.resolution.is_empty() { "Native".into() } else { s.resolution.clone() }),
        ("Upscaling", if s.dlss { "DLSS".into() } else { "Off".into() }),
        ("Frame generation", format!("x{}", s.frame_gen.max(0))),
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
    format!("{} installed in the mods folder", rows.len())
}

/// Settings: every preference the launcher keeps, in the cards our own launcher groups them by.
pub fn settings(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // Read the panel glass before the region borrows `ctx`: `glass_panel` needs the material but
    // `ctx.theme` cannot be read while `ctx` is mutably borrowed by the region closure.
    let material = ctx.theme.thick;
    region(ctx, "settings", body, |ui| {
        ScrollArea::new().id("settings-scroll").show(ui, |ui| {
        ui.heading("Settings");
        ui.secondary("Choose your game folder and console profile. Use F10 in game for graphics and controls.");
        ui.space(GAP);

        let s = &mut app.settings;
        ui.glass_panel(material, |ui| {
            ui.caption("GAME FOLDER");
            ui.secondary("Point at the folder holding the game's executable.");
            ui.horizontal(|ui| {
                ui.label(if s.game_dir.is_empty() { "Not chosen" } else { &s.game_dir });
                if ui.add(Button::new("Choose").small()).clicked() {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        s.game_dir = dir.to_string_lossy().into_owned();
                    }
                }
            });
            let problem = if settings::game_exe_present(&s.game_dir) {
                format!("{EXPECTED_EXE} is there.")
            } else {
                format!("{EXPECTED_EXE} is not in that folder.")
            };
            ui.caption(&problem);
        });

        ui.space(GAP);
        ui.glass_panel(material, |ui| {
            ui.caption("CONSOLE PROFILE");
            ui.secondary("Series S uses less memory. Both run the same game.");
            // A plain ButtonGroup shows a fill on hover only, so once the pointer moved away there was no
            // sign of which profile was picked - and no text either, since both buttons share a logo.
            // Two buttons that stay visibly lit when chosen, named in words.
            ui.horizontal(|ui| {
                for (wants_s, label) in [(true, "SERIES S"), (false, "SERIES X")] {
                    let chosen = s.series_s == wants_s;
                    let button = Button::new(label)
                        .icon(Icon::Layers)
                        .selected(chosen)
                        .tinted(if chosen { Color::from_hsv(330.0, 0.62, 0.98) } else { Color::white(0.0) });
                    if ui.add(button).clicked() && !chosen {
                        s.series_s = wants_s;
                    }
                }
            });
        });

        ui.space(GAP);
        ui.glass_panel(material, |ui| {
            ui.caption("PIPELINE PRELOAD");
            ui.checkbox(&mut s.precompile, "Warm pipelines before play");
            ui.checkbox(&mut s.use_eight_pipeline_workers, "Use 8 pipeline workers (32 GB RAM)");
            ui.checkbox(&mut s.skip_intro, "Skip the intro video");
        });

        ui.space(GAP);
        // The glass, live: the material is rebuilt from this every frame, so a slider changes it now.
        ui.glass_panel(material, |ui| {
            ui.caption("LIQUID GLASS");
            ui.secondary("Changes preview immediately. Select Save to keep them.");
            let width = 320.0;
            let g = &mut s.glass;
            // Every slider says what it changes. The paired ones name their two halves, since a bare
            // slider under "Light position" tells you nothing about which axis you are moving.
            // The label sits on its own line: side by side, the slider's knob is drawn over it.
            let mut slider = |ui: &mut Ui, label: &str, detail: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>| {
                ui.styled_text(label, TextStyle::new(11.5).weight(Weight::Semibold), Color::white(0.86));
                ui.space(1.0);
                ui.add(Slider::new(value, range).width(width));
                if !detail.is_empty() {
                    ui.styled_text(detail, TextStyle::new(10.5), Color::white(0.42));
                }
                ui.space(6.0);
            };
            slider(ui, "Frost", "How much the glass blurs what is behind it.", &mut g.frost, 0.0..=1.0);
            slider(ui, "Refraction", "How hard the pane bends the backdrop at its edges.", &mut g.refraction, 0.0..=1.0);
            slider(ui, "Highlight", "Strength of the hairline rim stroke.", &mut g.highlight, 0.0..=1.0);
            slider(ui, "Tint", "How dark the pane tints the picture behind it.", &mut g.tint, 0.0..=0.8);
            slider(ui, "Rim bevel", "How much the whole edge catches the light.", &mut g.rim, 0.0..=1.0);
            slider(ui, "Colour fringe", "Warm on the outside, cool within, across the bevel.", &mut g.fringe, 0.0..=0.6);
            slider(ui, "Light position - across", "Where the light stands, left to right.", &mut g.light.0, 0.0..=1.0);
            slider(ui, "Light position - down", "Where the light stands, top to bottom.", &mut g.light.1, 0.0..=1.0);
            slider(ui, "Specular - position", "Puts the highlight at the middle (0) or on the lit rim (1).", &mut g.specular.0, 0.0..=1.0);
            slider(ui, "Specular - brightness", "How bright that highlight reads.", &mut g.specular.1, 0.0..=1.0);
            if ui.add(Button::new("Reset glass").small()).clicked() {
                *g = settings::GlassSettings::default();
            }
        });

        ui.space(GAP);
        ui.horizontal(|ui| {
            if ui.add(Button::new("Save").prominent()).clicked() {
                app.save();
            }
            if let Some(note) = app.note() {
                ui.caption(note);
            }
        });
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

pub fn mods(app: &mut Launcher, ctx: &mut Context, body: Rect) {
    // Read before the region borrows ctx; see the note in `settings`.
    let material = ctx.theme.thick;
    region(ctx, "mods", body, |ui| {
        ScrollArea::new().id("mods-scroll").show(ui, |ui| {
        ui.heading("Mods");
        ui.secondary("LARP can load compatible DLL and ASI mods from its mods folder. Changes take effect the next time you launch.");
        ui.space(GAP);
        let dir = settings::mods_dir_of(&app.settings, &app.repo);
        let (rows, errors) = mods::list(&dir);
        for error in &errors {
            ui.caption(error);
        }
        if rows.is_empty() {
            ui.caption("Nothing in the mods folder yet.");
        }

        // Each line below comes from that mod's own `mod.json` (or its Lua header), not from its file
        // name. The earlier wording was inferred from folder names and was wrong in places: "Gate
        // driver" reads like a driver-level loader but is a Lua autopilot, and the three archetype
        // swaps compose, so "Mandy as Mona Lisa" renames the model the prison-intro swap introduced.
        // Matching is on `mod.json`'s `name`, the same field the rows are built from.
        const BLOCKS: [(&str, &[(&str, &str)]); 3] = [
            ("MODELS", &[
                ("Mandy in the prison intro", "Swaps the player's story model (player_story000_00) for the cutscene Mandy. Applies everywhere, not only the intro."),
                ("Mandy as Mona Lisa", "Swaps cutscene Mandy for Mona Lisa. Stacks on the prison-intro swap: enable both and the player is shown as Mona Lisa."),
                ("Mona Lisa instead of Lucia", "Swaps the same player story model straight to the cutscene Mona Lisa, without going through Mandy."),
                ("Lucia cutscene model", "Swaps the player's story model for Lucia's cutscene-grade one. Enable it alone; it competes with the three swaps above."),
            ]),
            ("CAMERA", &[
                ("First-person view on foot", "Sets the camera to first person, level 4, for on-foot context 0. One entry only: it does not cover every camera context."),
            ]),
            ("SCRIPTS", &[
                ("Example Lua mod", "The sample mod that ships with the runtime. Shows an overlay of frames a second and run time, a page in the F4 menu, and F9 to show or hide the line."),
                ("Gate driver", "A Lua autopilot, not a driver-level loader: it presses through the menus, proves control by walking, then stands still or walks a course. It is a test harness, and left disabled it does nothing."),
            ]),
        ];
        let by_name = |title: &str| rows.iter().find(|r| r.name.eq_ignore_ascii_case(title));

        for (heading, entries) in BLOCKS {
            let present: Vec<_> = entries.iter().filter_map(|(title, _)| by_name(title)).collect();
            if present.is_empty() { continue }
            ui.glass_panel(material, |ui| {
                ui.caption(heading);
                ui.space(4.0);
                for (title, description) in entries.iter() {
                    let Some(row) = by_name(title) else { continue };
                    ui.horizontal(|ui| {
                        let mut on = row.enabled;
                        if ui.toggle(&mut on, title).changed() {
                            if let Err(why) = mods::set_enabled(&row.path, on) {
                                app.flash(why);
                            }
                        }
                        ui.styled_text(
                            if row.enabled { "enabled" } else { "disabled" },
                            TextStyle::new(10.5).weight(Weight::Semibold),
                            if row.enabled { Color::white(0.80) } else { Color::white(0.34) },
                        );
                    });
                    ui.styled_text(description, TextStyle::new(11.0), Color::white(0.46));
                    ui.space(8.0);
                }
            });
            ui.space(GAP);
        }
        // Anything the blocks above do not name still has to be reachable.
        let unlisted: Vec<_> = rows
            .iter()
            .filter(|r| !BLOCKS.iter().any(|(_, e)| e.iter().any(|(t, _)| t.eq_ignore_ascii_case(&r.name))))
            .collect();
        if !unlisted.is_empty() {
            ui.glass_panel(material, |ui| {
                ui.caption("OTHER");
                ui.space(4.0);
                for row in unlisted {
                    ui.horizontal(|ui| {
                        let mut on = row.enabled;
                        if ui.toggle(&mut on, &row.name).changed() {
                            if let Err(why) = mods::set_enabled(&row.path, on) {
                                app.flash(why);
                            }
                        }
                        ui.caption(if row.enabled { "enabled" } else { "disabled" });
                    });
                }
            });
            ui.space(GAP);
        }
        if ui.add(Button::new("Open mods folder")).clicked() {
            app.open_folder(dir);
        }
        ui.space(GAP);
        browse(ui, app);
        });
    });
}

/// What each mod needs, as one short line.
fn support_note(entry: &catalog::Entry) -> (String, bool) {
    match entry.support() {
        Support::Larp => ("LARP: runs under Victoria".to_string(), true),
        Support::Elsewhere(what) => (format!("Needs {what}, which Victoria does not run"), false),
        Support::Unknown => ("The listing names no runtime".to_string(), false),
    }
}

/// The catalogue from allgta6mods: its mods, searched and filtered by what Victoria can run.
///
/// This page stays on the glass-panel path, like Settings and Tools, because it scrolls and a
/// `Panel` needs the context to itself.
fn browse(ui: &mut Ui, app: &mut Launcher) {
    ui.caption("FROM ALLGTA6MODS");
    ui.secondary(
        "Read from the live listing. allgta6mods hosts no files: each mod opens its own page, where its \
         author's download is linked. Victoria loads Lua mods and archetype swaps; anything that names \
         another loader needs that loader installed first.",
    );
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
        let mut larp_only = app.catalog_larp_only;
        if ui.checkbox(&mut larp_only, "Only mods that name LARP").changed() {
            app.catalog_larp_only = larp_only;
        }
    });

    let query = app.catalog_query.trim().to_lowercase();
    let rows: Vec<&catalog::Entry> = catalog
        .entries
        .iter()
        .filter(|e| !app.catalog_larp_only || e.support() == Support::Larp)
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
            let (note, runs) = support_note(entry);
            ui.horizontal(|ui| {
                ui.styled_text(&entry.name, TextStyle::new(12.0).weight(Weight::Semibold), Color::white(0.92));
                if runs {
                    ui.styled_text(
                        "RUNS HERE",
                        TextStyle::new(9.5).weight(Weight::Semibold),
                        Color::from_hsv(145.0, 0.55, 0.95),
                    );
                }
                let meta = if entry.author.is_empty() {
                    entry.category_label()
                } else {
                    format!("{} - {}", entry.author, entry.category_label())
                };
                ui.caption(&meta);
                // Install is only offered for a mod that says it runs here. It takes a press on
                // release, which is what a widget inside a scroll area can rely on: the area itself
                // owns the press, so `clicked()` never follows.
                let busy = app.install_of(&entry.slug).is_some();
                let button = ui.add_enabled(runs && !busy, |ui| ui.add(Button::new("Install").small()));
                if runs && !busy && (button.clicked() || (button.released && button.hovered)) {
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
            ("Backdrop", "The sunset is drawn by this launcher (sunset.rs), after the Miami Sunset photograph by Joe deSousa (CC0, Wikimedia Commons). The photo itself is no longer loaded at runtime."),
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


