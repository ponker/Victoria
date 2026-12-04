// SPDX-License-Identifier: GPL-3.0-or-later

//! Victoria's palette and type, the same colours `tools/leonida_launcher.py` draws with.

use eframe::egui::{self, Color32, Stroke};
use std::path::Path;
use std::sync::Arc;

pub const BG: Color32 = Color32::from_rgb(0x17, 0x0b, 0x2d);
pub const PANEL: Color32 = Color32::from_rgb(0x20, 0x0f, 0x39);
pub const PANEL2: Color32 = Color32::from_rgb(0x27, 0x14, 0x43);
pub const RAISED: Color32 = Color32::from_rgb(0x34, 0x1f, 0x51);
pub const LINE: Color32 = Color32::from_rgb(0x35, 0x1f, 0x51);
pub const EDGE: Color32 = Color32::from_rgb(0x53, 0x38, 0x75);
pub const TEXT: Color32 = Color32::from_rgb(0xf7, 0xf0, 0xff);
pub const MUTED: Color32 = Color32::from_rgb(0xb4, 0xa6, 0xc9);
pub const FAINT: Color32 = Color32::from_rgb(0x87, 0x78, 0xa1);
pub const VIOLET: Color32 = Color32::from_rgb(0x9b, 0x7b, 0xff);
pub const VIOLET_DEEP: Color32 = Color32::from_rgb(0x7c, 0x3a, 0xed);
pub const PINK: Color32 = Color32::from_rgb(0xff, 0x57, 0xb8);
pub const OK: Color32 = Color32::from_rgb(0x4c, 0xc3, 0x8a);
pub const WARN: Color32 = Color32::from_rgb(0xd9, 0xa4, 0x41);
pub const DANGER: Color32 = Color32::from_rgb(0xec, 0x5a, 0x5f);
pub const FIELD: Color32 = Color32::from_rgb(0x11, 0x07, 0x22);

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = FIELD;
    v.faint_bg_color = PANEL2;
    v.override_text_color = Some(TEXT);
    v.hyperlink_color = PINK;
    v.window_stroke = Stroke::new(1.0, LINE);
    v.window_corner_radius = 12.into();
    v.menu_corner_radius = 8.into();
    v.selection.bg_fill = VIOLET_DEEP;
    v.selection.stroke = Stroke::new(1.0, PINK);

    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MUTED);
    v.widgets.noninteractive.corner_radius = 10.into();

    v.widgets.inactive.bg_fill = PANEL2;
    v.widgets.inactive.weak_bg_fill = PANEL2;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.corner_radius = 10.into();

    v.widgets.hovered.bg_fill = RAISED;
    v.widgets.hovered.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, EDGE);
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.corner_radius = 10.into();

    v.widgets.active.bg_fill = VIOLET_DEEP;
    v.widgets.active.weak_bg_fill = VIOLET_DEEP;
    v.widgets.active.bg_stroke = Stroke::new(1.0, PINK);
    v.widgets.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
    v.widgets.active.corner_radius = 10.into();

    v.widgets.open.bg_fill = RAISED;
    v.widgets.open.weak_bg_fill = RAISED;
    v.widgets.open.bg_stroke = Stroke::new(1.0, EDGE);

    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.interact_size.y = 26.0;
    ctx.set_style_of(egui::Theme::Dark, style.clone());
    ctx.set_style_of(egui::Theme::Light, style);
    ctx.set_theme(egui::Theme::Dark);
}

/// Inter Tight, Inter and JetBrains Mono from `launcher/fonts`, when the repository is beside us.
pub fn install_fonts(ctx: &egui::Context, repo: &Path) {
    let mut fonts = egui::FontDefinitions::default();
    let wanted = [
        ("inter_tight", "InterTight.ttf", egui::FontFamily::Proportional),
        ("inter", "Inter.ttf", egui::FontFamily::Proportional),
        ("jetbrains", "JetBrainsMono.ttf", egui::FontFamily::Monospace),
    ];
    let mut loaded = false;
    for (name, file, family) in wanted {
        let path = repo.join("launcher").join("fonts").join(file);
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        fonts
            .font_data
            .insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
        let list = fonts.families.entry(family).or_default();
        if !list.iter().any(|f| f == name) {
            list.insert(0, name.to_owned());
        }
        loaded = true;
    }
    if loaded {
        ctx.set_fonts(fonts);
    }
}

pub fn load_texture(ctx: &egui::Context, path: &Path, name: &str) -> Option<egui::TextureHandle> {
    let image = image::open(path).ok()?.to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR))
}

/// A texture with its transparent border cut off (the Victoria wordmark is mostly padding).
pub fn load_trimmed_texture(
    ctx: &egui::Context,
    path: &Path,
    name: &str,
) -> Option<egui::TextureHandle> {
    let mut image = image::open(path).ok()?.to_rgba8();
    let (w, h) = image.dimensions();
    let (mut left, mut top, mut right, mut bottom) = (w, h, 0, 0);
    for y in 0..h {
        for x in 0..w {
            if image.get_pixel(x, y)[3] > 8 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
        }
    }
    if right <= left || bottom <= top {
        return load_texture(ctx, path, name);
    }
    let cropped = image::imageops::crop(&mut image, left, top, right - left, bottom - top).to_image();
    let size = [cropped.width() as usize, cropped.height() as usize];
    let pixels = egui::ColorImage::from_rgba_unmultiplied(size, cropped.as_raw());
    Some(ctx.load_texture(name, pixels, egui::TextureOptions::LINEAR))
}

pub fn window_icon(path: &Path) -> Option<egui::IconData> {
    let image = image::open(path).ok()?.to_rgba8();
    let image = image::imageops::resize(&image, 256, 256, image::imageops::FilterType::Lanczos3);
    Some(egui::IconData {
        rgba: image.into_raw(),
        width: 256,
        height: 256,
    })
}
